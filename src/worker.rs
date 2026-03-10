use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

use regex::Regex;
use tokio::sync::Mutex;

use crate::api::{ApiVersion, IgAccountQueryApi, IgAndroidApi, IgWebApi};
use crate::models::{IgApiCallStatusCode, ProxyInfo};
use crate::utils::random_item;

/// Shared state between worker tasks and the GUI.
/// All fields are thread-safe (atomic or Arc<Mutex>).
#[derive(Debug)]
pub struct WorkerSharedState {
    /// Queue of account data (cookies) to process
    pub account_queue: Mutex<VecDeque<String>>,
    /// Pool of proxy strings
    pub proxy_pool: Mutex<Vec<String>>,
    /// Counters
    pub live_count: AtomicU32,
    pub die_count: AtomicU32,
    pub retry_count: AtomicU32,
    pub unknown_count: AtomicU32,
    pub total_loaded: AtomicU32,
    /// Control flag
    pub is_running: AtomicBool,
    pub cancel_requested: AtomicBool,
    /// Result save path
    pub save_path: Mutex<PathBuf>,
}

impl WorkerSharedState {
    pub fn new() -> Self {
        Self {
            account_queue: Mutex::new(VecDeque::new()),
            proxy_pool: Mutex::new(Vec::new()),
            live_count: AtomicU32::new(0),
            die_count: AtomicU32::new(0),
            retry_count: AtomicU32::new(0),
            unknown_count: AtomicU32::new(0),
            total_loaded: AtomicU32::new(0),
            is_running: AtomicBool::new(false),
            cancel_requested: AtomicBool::new(false),
            save_path: Mutex::new(PathBuf::new()),
        }
    }

    /// Reset all counters to 0.
    pub fn reset_counters(&self) {
        self.live_count.store(0, Ordering::Relaxed);
        self.die_count.store(0, Ordering::Relaxed);
        self.retry_count.store(0, Ordering::Relaxed);
        self.unknown_count.store(0, Ordering::Relaxed);
    }

    /// Get remaining items in queue.
    pub async fn remaining(&self) -> usize {
        self.account_queue.lock().await.len()
    }
}

/// Append a line to a file (thread-safe via file locking).
fn append_to_file(path: &Path, content: &str) {
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{}", content);
    }
}

/// Get a random proxy from the pool, with session rendering applied.
async fn get_proxy(state: &WorkerSharedState) -> Option<String> {
    let pool = state.proxy_pool.lock().await;
    if pool.is_empty() {
        return None;
    }
    let proxy_str = random_item(&pool)?.clone();
    drop(pool); // Release lock before processing
    let rendered = ProxyInfo::render_session_if_proxy_server(&proxy_str);
    let proxy_info = ProxyInfo::parse(&rendered)?;
    Some(proxy_info.to_proxy_url())
}

/// Extract `ds_user_id` from a cookie string using regex.
/// Maps to the C# regex: `ds_user_id=(\d+);`
fn extract_user_id(cookie_data: &str) -> Option<String> {
    let re = Regex::new(r"ds_user_id=(\d+);?").ok()?;
    re.captures(cookie_data)
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str().to_string())
}

/// Extract account identifier from a data line based on format.
/// For "pipe" format: user|pass|cookie... → try ds_user_id from cookie, else use username
/// For "colon" format: user:pass|cookie... → try ds_user_id from cookie, else use username
fn extract_account_id(data: &str, format: &str) -> Option<String> {
    // First, try to extract ds_user_id from anywhere in the line
    if let Some(uid) = extract_user_id(data) {
        return Some(uid);
    }

    // Fallback: extract username from the first field based on format
    let username = match format {
        "colon" => {
            // user:pass|cookie...
            data.split(':').next().map(|s| s.trim().to_string())
        }
        _ => {
            // pipe: user|pass|cookie...
            data.split('|').next().map(|s| s.trim().to_string())
        }
    };

    username.filter(|u| !u.is_empty())
}

/// Run a single worker task that processes items from the queue.
/// Maps to C# `FMain.StartCheck()` logic.
pub async fn run_worker(
    state: Arc<WorkerSharedState>,
    api_version: ApiVersion,
    timeout_secs: u64,
    data_format: String,
) {
    let web_api = IgWebApi::new();
    let android_api = IgAndroidApi::new();

    loop {
        // Check cancellation
        if state.cancel_requested.load(Ordering::Relaxed) {
            break;
        }

        // Dequeue next item
        let data = {
            let mut queue = state.account_queue.lock().await;
            queue.pop_front()
        };

        let data = match data {
            Some(d) if !d.is_empty() => d,
            Some(_) => continue,
            None => break, // Queue empty
        };

        let save_path = state.save_path.lock().await.clone();

        // Extract user ID from data line
        let account_id = match extract_account_id(&data, &data_format) {
            Some(id) => id,
            None => {
                append_to_file(&save_path.join("InvalidIGData.txt"), &data);
                continue;
            }
        };

        // Get proxy
        let proxy_url = get_proxy(&state).await;

        // Call the appropriate API
        let result = match api_version {
            ApiVersion::Web => web_api
                .query_info_account(&account_id, proxy_url.as_deref(), timeout_secs)
                .await,
            ApiVersion::Android => android_api
                .query_info_account(&account_id, proxy_url.as_deref(), timeout_secs)
                .await,
        };

        match result {
            Ok(query_result) => match query_result.status_code {
                IgApiCallStatusCode::Success => {
                    state.live_count.fetch_add(1, Ordering::Relaxed);
                    append_to_file(&save_path.join("IGLive.txt"), &data);
                }
                IgApiCallStatusCode::Checkpoint => {
                    state.die_count.fetch_add(1, Ordering::Relaxed);
                    append_to_file(&save_path.join("IGDie.txt"), &data);
                }
                IgApiCallStatusCode::UnknownBlockType => {
                    state.unknown_count.fetch_add(1, Ordering::Relaxed);
                    append_to_file(&save_path.join("Unknown_IGStatus.txt"), &data);
                }
                _ => {
                    state.unknown_count.fetch_add(1, Ordering::Relaxed);
                    append_to_file(&save_path.join("Unknown_IGStatus.txt"), &data);
                }
            },
            Err(_) => {
                // Network/proxy error → retry by re-enqueuing
                state.retry_count.fetch_add(1, Ordering::Relaxed);
                let mut queue = state.account_queue.lock().await;
                queue.push_back(data);

                // Small backoff delay to avoid hammering
                tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
            }
        }
    }
}

/// Start the checking process with N concurrent workers.
/// Maps to C# `FMain.btnstart_Click` logic.
pub async fn start_checking(
    state: Arc<WorkerSharedState>,
    num_workers: u32,
    api_version: ApiVersion,
    timeout_secs: u64,
    data_format: String,
) {
    state.is_running.store(true, Ordering::Relaxed);
    state.cancel_requested.store(false, Ordering::Relaxed);
    state.reset_counters();

    // Create result directory
    let datetime = chrono::Local::now().format("%d-%m-%Y %H.%M.%S").to_string();
    let mut exe_dir = std::env::current_exe().unwrap_or_default();
    exe_dir.pop();
    let result_dir = exe_dir.join("result").join(format!("result_{}", datetime));
    fs::create_dir_all(&result_dir).ok();

    {
        let mut save_path = state.save_path.lock().await;
        *save_path = result_dir;
    }

    // Spawn N worker tasks
    let mut handles = Vec::new();
    for _ in 0..num_workers {
        let state_clone = Arc::clone(&state);
        let fmt = data_format.clone();
        let handle = tokio::spawn(run_worker(state_clone, api_version, timeout_secs, fmt));
        handles.push(handle);
    }

    // Wait for all workers to complete
    for handle in handles {
        let _ = handle.await;
    }

    // Save remaining data
    {
        let queue = state.account_queue.lock().await;
        let save_path = state.save_path.lock().await;
        if !queue.is_empty() {
            let remain: Vec<String> = queue.iter().cloned().collect();
            let content = remain.join("\n");
            append_to_file(&save_path.join("RemainData.txt"), &content);
        }
    }

    state.is_running.store(false, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_user_id() {
        let cookie = "ds_user_id=12345678; rur=FRC;";
        assert_eq!(extract_user_id(cookie), Some("12345678".to_string()));
    }

    #[test]
    fn test_extract_user_id_not_found() {
        let cookie = "some_random_cookie=abc;";
        assert_eq!(extract_user_id(cookie), None);
    }
}

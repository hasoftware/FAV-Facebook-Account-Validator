use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, LazyLock, Mutex as StdMutex};

use regex::Regex;
use tokio::sync::Mutex;

use crate::api::{FbAccountQueryApi, FbGraphApi};
use crate::http::HttpClientPool;
use crate::models::{FbApiCallStatusCode, ProxyInfo};
use crate::utils::random_item;

/// Compiled once and shared across all workers. Recompiling this per account was
/// a needless CPU cost that scaled with the thread count.
static USER_ID_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"ds_user_id=(\d+);?").expect("valid ds_user_id regex"));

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

/// Global lock serializing all file appends across concurrent workers.
///
/// Without this, multiple worker threads appending to the same file race:
/// `writeln!` issues separate write syscalls for the content and the newline,
/// which interleave and corrupt lines (merged lines + spurious blank lines).
static FILE_WRITE_LOCK: StdMutex<()> = StdMutex::new(());

/// Append a line to a file atomically across concurrent workers.
fn append_to_file(path: &Path, content: &str) {
    let _guard = FILE_WRITE_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        // Build the whole line (including the newline) and write it in a
        // single `write_all` call so the append cannot be split/interleaved.
        let mut line = String::with_capacity(content.len() + 1);
        line.push_str(content);
        line.push('\n');
        let _ = file.write_all(line.as_bytes());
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
fn extract_user_id(cookie_data: &str) -> Option<String> {
    USER_ID_RE
        .captures(cookie_data)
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
pub async fn run_worker(
    state: Arc<WorkerSharedState>,
    timeout_secs: u64,
    data_format: String,
    pool: Arc<HttpClientPool>,
) {
    let fb_api = FbGraphApi::new(pool);

    // The save path is fixed for the whole run; read it once instead of
    // locking and cloning a PathBuf on every account.
    let save_path = state.save_path.lock().await.clone();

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

        // Extract user ID from data line
        let account_id = match extract_account_id(&data, &data_format) {
            Some(id) => id,
            None => {
                append_to_file(&save_path.join("InvalidFBData.txt"), &data);
                continue;
            }
        };

        // Get proxy
        let proxy_url = get_proxy(&state).await;

        // Call the Facebook Graph API
        let result = fb_api
            .query_info_account(&account_id, proxy_url.as_deref(), timeout_secs)
            .await;

        match result {
            Ok(query_result) => match query_result.status_code {
                FbApiCallStatusCode::Success => {
                    state.live_count.fetch_add(1, Ordering::Relaxed);
                    append_to_file(&save_path.join("FBLive.txt"), &data);
                }
                FbApiCallStatusCode::Checkpoint => {
                    state.die_count.fetch_add(1, Ordering::Relaxed);
                    append_to_file(&save_path.join("FBDie.txt"), &data);
                }
                FbApiCallStatusCode::UnknownBlockType => {
                    state.unknown_count.fetch_add(1, Ordering::Relaxed);
                    append_to_file(&save_path.join("Unknown_FBStatus.txt"), &data);
                }
                _ => {
                    state.unknown_count.fetch_add(1, Ordering::Relaxed);
                    append_to_file(&save_path.join("Unknown_FBStatus.txt"), &data);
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
pub async fn start_checking(
    state: Arc<WorkerSharedState>,
    num_workers: u32,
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

    // Build one shared HTTP client pool for all workers so clients/connections
    // are reused instead of rebuilt per request.
    let pool = match HttpClientPool::new(timeout_secs) {
        Ok(p) => Arc::new(p),
        Err(_) => {
            state.is_running.store(false, Ordering::Relaxed);
            return;
        }
    };

    // Spawn N worker tasks
    let mut handles = Vec::new();
    for _ in 0..num_workers {
        let state_clone = Arc::clone(&state);
        let fmt = data_format.clone();
        let pool_clone = Arc::clone(&pool);
        let handle = tokio::spawn(run_worker(state_clone, timeout_secs, fmt, pool_clone));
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

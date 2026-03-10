use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::api::ApiVersion;

/// Application configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub threads: u32,
    #[serde(default = "default_api_version")]
    pub api_version: String,
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
    pub proxy_file: Option<String>,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_data_format")]
    pub data_format: String,
}

fn default_api_version() -> String { "web".to_string() }
fn default_timeout() -> u64 { 30 }
fn default_theme() -> String { "dark".to_string() }
fn default_language() -> String { "vi".to_string() }
fn default_data_format() -> String { "pipe".to_string() }

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            threads: 10,
            api_version: "web".to_string(),
            timeout_secs: 30,
            proxy_file: None,
            theme: "dark".to_string(),
            language: "vi".to_string(),
            data_format: "pipe".to_string(),
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        let mut path = std::env::current_exe().unwrap_or_default();
        path.pop();
        path.push("config");
        std::fs::create_dir_all(&path).ok();
        path.push("config.toml");
        path
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Ok(config) = toml::from_str::<AppConfig>(&content) {
                    return config;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Ok(content) = toml::to_string_pretty(self) {
            std::fs::write(path, content).ok();
        }
    }

    pub fn get_api_version(&self) -> ApiVersion {
        match self.api_version.as_str() {
            "android" => ApiVersion::Android,
            _ => ApiVersion::Web,
        }
    }

    pub fn set_api_version(&mut self, version: ApiVersion) {
        self.api_version = match version {
            ApiVersion::Web => "web".to_string(),
            ApiVersion::Android => "android".to_string(),
        };
    }

    pub fn proxy_list_path() -> PathBuf {
        let mut path = std::env::current_exe().unwrap_or_default();
        path.pop();
        path.push("config");
        std::fs::create_dir_all(&path).ok();
        path.push("proxylist.txt");
        path
    }
}

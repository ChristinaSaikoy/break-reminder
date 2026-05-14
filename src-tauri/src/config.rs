use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AppConfig {
    pub timer_interval_minutes: u32,
    pub rest_duration_seconds: u32,
    pub password: String,
    pub media_folder: Option<String>,
    pub slideshow_interval: u32,
    pub autostart: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum RestMode {
    PasswordOnly,
    FixedDuration,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum MediaType {
    Video,
    Image,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            timer_interval_minutes: 45,
            rest_duration_seconds: 300,
            password: "011014".to_string(),
            media_folder: Some(default_media_folder()),
            slideshow_interval: 15,
            autostart: false,
        }
    }
}

pub fn config_dir() -> std::path::PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("break-reminder")
}

pub fn config_path() -> std::path::PathBuf {
    config_dir().join("config.json")
}

pub fn media_dir() -> std::path::PathBuf {
    config_dir().join("media")
}

pub fn default_media_folder() -> String {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_default();
    exe_dir.join("media").to_string_lossy().to_string()
}

pub fn load_config() -> AppConfig {
    let path = config_path();
    if path.exists() {
        fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    } else {
        let config = AppConfig::default();
        save_config(&config);
        config
    }
}

pub fn save_config(config: &AppConfig) {
    let dir = config_dir();
    fs::create_dir_all(&dir).ok();
    serde_json::to_string_pretty(config)
        .ok()
        .and_then(|s| fs::write(config_path(), s).ok());
}

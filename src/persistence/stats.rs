use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize)]
pub struct DailyStats {
    pub date: String,
    pub completed: u32,
}

impl Default for DailyStats {
    fn default() -> Self {
        Self {
            date: today(),
            completed: 0,
        }
    }
}

fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

fn stats_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("vantomic_stats.json")
}

pub fn load_stats() -> DailyStats {
    let mut stats: DailyStats = std::fs::read_to_string(stats_path())
        .ok()
        .and_then(|data| serde_json::from_str(&data).ok())
        .unwrap_or_default();

    if stats.date != today() {
        stats.date = today();
        stats.completed = 0;
    }
    stats
}

pub fn save_stats(stats: &DailyStats) {
    if let Ok(json) = serde_json::to_string_pretty(stats) {
        let _ = std::fs::write(stats_path(), json);
    }
}

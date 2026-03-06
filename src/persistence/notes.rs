use crate::models::note::NotesData;
use std::path::PathBuf;

fn notes_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("vantomic_notes.json")
}

pub fn load_notes() -> NotesData {
    std::fs::read_to_string(notes_path())
        .ok()
        .and_then(|data| serde_json::from_str(&data).ok())
        .unwrap_or_default()
}

pub fn save_notes(data: &NotesData) {
    if let Ok(json) = serde_json::to_string_pretty(data) {
        let _ = std::fs::write(notes_path(), json);
    }
}

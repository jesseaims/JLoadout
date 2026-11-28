//! Interface language: a per-device preference (`lang` in config.json). The
//! frontend translates its own text (src/i18n.ts); the backend only stores it.
use crate::config;
use serde_json::json;
use tauri::{AppHandle, Emitter};

pub const LANGS: [&str; 2] = ["it", "en"];

#[tauri::command]
pub fn language_get() -> Option<String> {
    config::get("lang")
        .as_str()
        .filter(|l| LANGS.contains(l))
        .map(str::to_string)
}

#[tauri::command]
pub fn language_set(app: AppHandle, lang: String) -> Result<(), String> {
    if !LANGS.contains(&lang.as_str()) {
        return Err("Lingua non supportata".into());
    }
    config::set("lang", json!(lang))?;
    let _ = app.emit("language-changed", &lang);
    Ok(())
}

//! Per-device preferences in `<data>/config.json`, where `<data>` is
//! `%LOCALAPPDATA%\JesseLoadout` or the folder in `JESSE_LOADOUT_DATA` (tests, demos).
//! Writes are atomic: a temporary file next to the config, then a rename.
use serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

const FILE: &str = "config.json";

/// Folder of the app data (config now, snapshots later).
pub fn data_dir() -> Result<PathBuf, String> {
    if let Some(dir) = std::env::var_os("JESSE_LOADOUT_DATA").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    std::env::var_os("LOCALAPPDATA")
        .filter(|v| !v.is_empty())
        .map(|base| PathBuf::from(base).join("JesseLoadout"))
        .ok_or_else(|| "Cartella dei dati non trovata (LOCALAPPDATA)".to_string())
}

/// A preference, or `Null` when missing or unreadable.
pub fn get(key: &str) -> Value {
    data_dir()
        .map(|dir| get_in(&dir, key))
        .unwrap_or(Value::Null)
}

pub fn set(key: &str, value: Value) -> Result<(), String> {
    set_in(&data_dir()?, key, value)
}

fn read(dir: &Path) -> Map<String, Value> {
    fs::read(dir.join(FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|value| match value {
            Value::Object(map) => Some(map),
            _ => None,
        })
        .unwrap_or_default()
}

fn get_in(dir: &Path, key: &str) -> Value {
    read(dir).remove(key).unwrap_or(Value::Null)
}

fn set_in(dir: &Path, key: &str, value: Value) -> Result<(), String> {
    // An unreadable config only holds preferences: start again from defaults.
    let mut map = read(dir);
    map.insert(key.to_string(), value);
    let text = serde_json::to_vec_pretty(&Value::Object(map))
        .map_err(|e| format!("Impostazioni non salvate: {e}"))?;
    fs::create_dir_all(dir).map_err(|e| format!("Impostazioni non salvate: {e}"))?;
    let tmp = dir.join(format!("{FILE}.tmp"));
    fs::write(&tmp, text).map_err(|e| format!("Impostazioni non salvate: {e}"))?;
    fs::rename(&tmp, dir.join(FILE)).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Impostazioni non salvate: {e}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("jesse-loadout-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn missing_config_reads_as_null_and_is_created_on_write() {
        let dir = temp_dir("create");
        assert_eq!(get_in(&dir, "lang"), Value::Null);
        set_in(&dir, "lang", json!("en")).expect("write");
        assert_eq!(get_in(&dir, "lang"), json!("en"));
        assert!(!dir.join("config.json.tmp").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_keeps_other_keys() {
        let dir = temp_dir("keep");
        set_in(&dir, "lang", json!("it")).expect("write");
        set_in(&dir, "other", json!(3)).expect("write");
        assert_eq!(get_in(&dir, "lang"), json!("it"));
        assert_eq!(get_in(&dir, "other"), json!(3));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_config_is_replaced() {
        let dir = temp_dir("corrupt");
        fs::create_dir_all(&dir).expect("dir");
        fs::write(dir.join(FILE), b"{not json").expect("write");
        assert_eq!(get_in(&dir, "lang"), Value::Null);
        set_in(&dir, "lang", json!("en")).expect("write");
        assert_eq!(get_in(&dir, "lang"), json!("en"));
        let _ = fs::remove_dir_all(&dir);
    }
}

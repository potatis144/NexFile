use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

const DATA_DIR: &str = "NexFileData";
const LEGACY_DIR: &str = "NexFile";

pub(crate) fn state_dir() -> Result<PathBuf, String> {
    let base = dirs::data_local_dir().ok_or_else(|| "Could not resolve local app data".to_string())?;
    let dir = base.join(DATA_DIR);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    migrate_legacy(&base, &dir);
    Ok(dir)
}

fn migrate_legacy(base: &Path, dir: &Path) {
    let legacy = base.join(LEGACY_DIR);
    if legacy == dir || !legacy.is_dir() {
        return;
    }
    for name in ["settings.json", "session.json", "integration-backup.json"] {
        let source = legacy.join(name);
        let target = dir.join(name);
        if source.is_file() && !target.exists() {
            let _ = fs::copy(&source, &target);
        }
    }
}

fn state_file(name: &str) -> Result<PathBuf, String> {
    if name != "settings" && name != "session" {
        return Err("Unknown state file".into());
    }
    Ok(state_dir()?.join(format!("{name}.json")))
}

#[tauri::command]
pub fn load_state(name: String) -> Result<Option<Value>, String> {
    let path = state_file(&name)?;
    match fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text)
            .map(Some)
            .map_err(|e| format!("Could not read {name}: {e}")),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err.to_string()),
    }
}

#[tauri::command]
pub fn save_state(name: String, value: Value) -> Result<(), String> {
    let path = state_file(&name)?;
    let text = serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?;
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, text).map_err(|e| e.to_string())?;
    if path.exists() {
        let _ = fs::remove_file(&path);
    }
    fs::rename(&temp, &path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn config_dir() -> Result<String, String> {
    state_dir().map(|path| path.to_string_lossy().to_string())
}

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use notify::{RecursiveMode, Watcher};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct FsChanged {
    watch_id: u64,
}

#[tauri::command]
pub fn watch_path(
    app: AppHandle,
    state: State<'_, crate::AppState>,
    watch_id: u64,
    path: String,
) -> Result<(), String> {
    let mut watchers = state
        .watchers
        .lock()
        .map_err(|_| "watcher state unavailable".to_string())?;
    watchers.remove(&watch_id);

    let last = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(5)));
    let handle = app.clone();
    let mut watcher = notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
        if result.is_err() {
            return;
        }
        let Ok(mut last) = last.lock() else {
            return;
        };
        if last.elapsed() < Duration::from_millis(350) {
            return;
        }
        *last = Instant::now();
        let _ = handle.emit("fs:changed", FsChanged { watch_id });
    })
    .map_err(|e| e.to_string())?;

    watcher
        .watch(Path::new(&path), RecursiveMode::NonRecursive)
        .map_err(|e| e.to_string())?;
    watchers.insert(watch_id, watcher);
    Ok(())
}

#[tauri::command]
pub fn unwatch_path(state: State<'_, crate::AppState>, watch_id: u64) -> Result<(), String> {
    let mut watchers = state
        .watchers
        .lock()
        .map_err(|_| "watcher state unavailable".to_string())?;
    watchers.remove(&watch_id);
    Ok(())
}

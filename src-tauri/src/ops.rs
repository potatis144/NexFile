use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::system::fs_path;

pub struct TransferRegistry {
    pub map: Mutex<HashMap<u64, Arc<TransferHandle>>>,
    pub next_id: AtomicU64,
}

impl Default for TransferRegistry {
    fn default() -> Self {
        Self {
            map: Mutex::new(HashMap::new()),
            next_id: AtomicU64::new(1),
        }
    }
}

#[derive(Default)]
pub struct TransferHandle {
    pub cancel: AtomicBool,
    pub pause: AtomicBool,
}

fn join_display(base: &str, name: &str) -> String {
    if base.ends_with('\\') {
        format!("{base}{name}")
    } else if base.is_empty() {
        name.to_string()
    } else {
        format!("{base}\\{name}")
    }
}

fn validate_name(input: &str) -> Result<String, String> {
    let name = input.trim();
    if name.is_empty() {
        return Err("Name cannot be empty".into());
    }
    if name == "." || name == ".." {
        return Err("That name is reserved".into());
    }
    if name
        .chars()
        .any(|c| matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
    {
        return Err("Names cannot contain \\ / : * ? \" < > |".into());
    }
    if name.ends_with(' ') || name.ends_with('.') {
        return Err("Names cannot end with a space or a dot".into());
    }

    let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
    let reserved = matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6"
            | "COM7" | "COM8" | "COM9" | "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6"
            | "LPT7" | "LPT8" | "LPT9"
    );
    if reserved {
        return Err("That name is reserved by Windows".into());
    }

    Ok(name.to_string())
}

#[tauri::command]
pub fn create_folder(parent: String, name: String) -> Result<String, String> {
    let name = validate_name(&name)?;
    let base = fs_path(&parent);
    let target = base.join(&name);
    if target.exists() {
        return Err(format!("{name} already exists in this folder"));
    }
    fs::create_dir(&target).map_err(|e| format!("Could not create {name}: {e}"))?;
    Ok(join_display(&parent, &name))
}

#[tauri::command]
pub fn create_file(parent: String, name: String) -> Result<String, String> {
    let name = validate_name(&name)?;
    let base = fs_path(&parent);
    let target = base.join(&name);
    if target.exists() {
        return Err(format!("{name} already exists in this folder"));
    }
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&target)
        .map_err(|e| format!("Could not create {name}: {e}"))?;
    Ok(join_display(&parent, &name))
}

#[tauri::command]
pub fn rename_path(path: String, new_name: String) -> Result<String, String> {
    let name = validate_name(&new_name)?;
    let source = fs_path(&path);
    let parent = source
        .parent()
        .ok_or_else(|| "A drive root cannot be renamed".to_string())?
        .to_path_buf();
    let target = parent.join(&name);

    if source == target {
        return Ok(path);
    }

    let same_ignore_case =
        source.to_string_lossy().to_lowercase() == target.to_string_lossy().to_lowercase();

    if !same_ignore_case && target.exists() {
        return Err(format!("{name} already exists in this folder"));
    }

    if same_ignore_case {
        let mut temp = parent.join(format!(".nexfile-rename-{}", std::process::id()));
        let mut attempt = 0;
        while temp.exists() && attempt < 100 {
            attempt += 1;
            temp = parent.join(format!(".nexfile-rename-{}-{attempt}", std::process::id()));
        }
        fs::rename(&source, &temp).map_err(|e| format!("Could not rename: {e}"))?;
        if let Err(error) = fs::rename(&temp, &target) {
            let _ = fs::rename(&temp, &source);
            return Err(format!("Could not rename: {error}"));
        }
    } else {
        fs::rename(&source, &target).map_err(|e| format!("Could not rename: {e}"))?;
    }

    let parent_display = match path.rfind('\\') {
        Some(index) => &path[..index],
        None => "",
    };
    Ok(join_display(parent_display, &name))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteFailure {
    pub path: String,
    pub error: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteReport {
    pub deleted: Vec<String>,
    pub failed: Vec<DeleteFailure>,
}

#[tauri::command]
pub fn delete_paths(paths: Vec<String>, permanent: bool) -> DeleteReport {
    let mut report = DeleteReport {
        deleted: Vec::new(),
        failed: Vec::new(),
    };

    for raw in paths {
        let target = fs_path(&raw);
        if !target.exists() && fs::symlink_metadata(&target).is_err() {
            report.failed.push(DeleteFailure {
                path: raw,
                error: "Item no longer exists".into(),
            });
            continue;
        }

        let result = if permanent {
            remove_path(&target)
        } else {
            trash::delete(Path::new(&raw)).map_err(|e| e.to_string())
        };

        match result {
            Ok(_) => report.deleted.push(raw),
            Err(error) => report.failed.push(DeleteFailure { path: raw, error }),
        }
    }

    report
}

fn remove_path(path: &Path) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if metadata.is_dir() {
        fs::remove_dir_all(path).map_err(|e| e.to_string())
    } else {
        fs::remove_file(path).map_err(|e| e.to_string())
    }
}

#[tauri::command]
pub fn check_conflicts(paths: Vec<String>, dest: String) -> Vec<String> {
    let destination = fs_path(&dest);
    let mut conflicts = Vec::new();
    for raw in paths {
        let source = fs_path(&raw);
        if let Some(name) = source.file_name() {
            let target = destination.join(name);
            if target.exists() {
                conflicts.push(target.to_string_lossy().to_string());
            }
        }
    }
    conflicts
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferRequest {
    pub paths: Vec<String>,
    pub dest: String,
    pub move_items: bool,
    pub policy: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TransferProgress {
    pub id: u64,
    pub phase: String,
    pub files_done: u64,
    pub files_total: u64,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub current: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TransferDone {
    pub id: u64,
    pub dest: String,
    pub canceled: bool,
    pub errors: Vec<String>,
    pub files_done: u64,
    pub bytes_done: u64,
}

#[tauri::command]
pub fn start_transfer(
    app: AppHandle,
    state: State<'_, crate::AppState>,
    request: TransferRequest,
) -> Result<u64, String> {
    if request.paths.is_empty() {
        return Err("Nothing to copy".into());
    }

    let destination = fs_path(&request.dest);
    let metadata = fs::metadata(&destination)
        .map_err(|_| format!("{} is not available", request.dest))?;
    if !metadata.is_dir() {
        return Err("The destination is not a folder".into());
    }

    let handle = Arc::new(TransferHandle::default());
    let id = state.transfers.next_id.fetch_add(1, Ordering::SeqCst);
    state
        .transfers
        .map
        .lock()
        .map_err(|_| "Transfer state unavailable".to_string())?
        .insert(id, handle.clone());

    let app_handle = app.clone();
    thread::spawn(move || {
        run_transfer(&app_handle, id, handle, request);
        if let Ok(mut map) = app_handle.state::<crate::AppState>().transfers.map.lock() {
            map.remove(&id);
        }
    });

    Ok(id)
}

#[tauri::command]
pub fn cancel_transfer(state: State<'_, crate::AppState>, id: u64) {
    if let Ok(map) = state.transfers.map.lock() {
        if let Some(handle) = map.get(&id) {
            handle.cancel.store(true, Ordering::SeqCst);
        }
    }
}

#[tauri::command]
pub fn pause_transfer(state: State<'_, crate::AppState>, id: u64, paused: bool) {
    if let Ok(map) = state.transfers.map.lock() {
        if let Some(handle) = map.get(&id) {
            handle.pause.store(paused, Ordering::SeqCst);
        }
    }
}

#[derive(Default)]
struct Totals {
    files: u64,
    bytes: u64,
}

fn scan(path: &Path, totals: &mut Totals, errors: &mut Vec<String>, cancel: &AtomicBool) {
    if cancel.load(Ordering::SeqCst) {
        return;
    }
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => {
            errors.push(format!("{}: {error}", path.display()));
            return;
        }
    };
    if metadata.file_type().is_symlink() {
        return;
    }
    totals.files += 1;
    if metadata.is_dir() {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                scan(&entry.path(), totals, errors, cancel);
            }
        }
    } else {
        totals.bytes += metadata.len();
    }
}

fn emit_progress(
    app: &AppHandle,
    id: u64,
    phase: &str,
    files_done: u64,
    files_total: u64,
    bytes_done: u64,
    bytes_total: u64,
    current: &str,
) {
    let _ = app.emit(
        "transfer:progress",
        TransferProgress {
            id,
            phase: phase.to_string(),
            files_done,
            files_total,
            bytes_done,
            bytes_total,
            current: current.to_string(),
        },
    );
}

struct Progress<'a> {
    app: &'a AppHandle,
    id: u64,
    handle: Arc<TransferHandle>,
    files_total: u64,
    bytes_total: u64,
    files_done: u64,
    bytes_done: u64,
    last_emit: Instant,
}

impl Progress<'_> {
    fn canceled(&self) -> bool {
        self.handle.cancel.load(Ordering::SeqCst)
    }

    fn checkpoint(&self) -> Result<(), String> {
        if self.canceled() {
            return Err("Canceled".into());
        }
        while self.handle.pause.load(Ordering::SeqCst) {
            if self.canceled() {
                return Err("Canceled".into());
            }
            thread::sleep(Duration::from_millis(60));
        }
        Ok(())
    }

    fn add_bytes(&mut self, count: u64, current: &str) {
        self.bytes_done += count;
        self.emit("copying", current);
    }

    fn file_done(&mut self, current: &str) {
        self.files_done += 1;
        self.emit("copying", current);
    }

    fn emit(&mut self, phase: &str, current: &str) {
        if self.last_emit.elapsed() < Duration::from_millis(100) {
            return;
        }
        self.last_emit = Instant::now();
        self.flush(phase, current);
    }

    fn flush(&self, phase: &str, current: &str) {
        emit_progress(
            self.app,
            self.id,
            phase,
            self.files_done,
            self.files_total,
            self.bytes_done,
            self.bytes_total,
            current,
        );
    }

    fn skip_source(&mut self, source: &Path) {
        let mut totals = Totals::default();
        let mut ignored = Vec::new();
        scan(source, &mut totals, &mut ignored, &self.handle.cancel);
        self.files_done += totals.files;
        self.bytes_done += totals.bytes;
        self.flush("copying", &source.to_string_lossy());
    }
}

fn unique_target(target: &Path) -> PathBuf {
    if !target.exists() {
        return target.to_path_buf();
    }
    let stem = target
        .file_stem()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| "item".to_string());
    let extension = target
        .extension()
        .map(|value| format!(".{}", value.to_string_lossy()))
        .unwrap_or_default();
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    for index in 1..10_000 {
        let candidate = parent.join(format!("{stem} ({index}){extension}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    target.to_path_buf()
}

fn is_inside(target: &Path, source: &Path) -> bool {
    let target = target.to_string_lossy().to_lowercase();
    let source = source.to_string_lossy().to_lowercase();
    target != source && target.starts_with(&format!("{source}\\"))
}

fn copy_file(source: &Path, target: &Path, progress: &mut Progress) -> Result<(), String> {
    let mut input = fs::File::open(source).map_err(|e| e.to_string())?;
    let mut output = fs::File::create(target).map_err(|e| e.to_string())?;
    let mut buffer = vec![0u8; 256 * 1024];
    let label = source.to_string_lossy().to_string();

    loop {
        progress.checkpoint()?;
        let read = input.read(&mut buffer).map_err(|e| e.to_string())?;
        if read == 0 {
            break;
        }
        output.write_all(&buffer[..read]).map_err(|e| e.to_string())?;
        progress.add_bytes(read as u64, &label);
    }
    let _ = output.flush();
    Ok(())
}

fn copy_item(source: &Path, target: &Path, progress: &mut Progress) -> Result<(), String> {
    progress.checkpoint()?;
    let metadata = fs::symlink_metadata(source).map_err(|e| e.to_string())?;

    if metadata.file_type().is_symlink() {
        return Err("Symbolic links are skipped".into());
    }

    if metadata.is_dir() {
        fs::create_dir_all(target).map_err(|e| e.to_string())?;
        progress.file_done(&source.to_string_lossy());
        let entries = fs::read_dir(source).map_err(|e| e.to_string())?;
        for entry in entries {
            let entry = entry.map_err(|e| e.to_string())?;
            copy_item(&entry.path(), &target.join(entry.file_name()), progress)?;
        }
    } else {
        copy_file(source, target, progress)?;
        progress.file_done(&source.to_string_lossy());
    }

    Ok(())
}

fn move_item(source: &Path, target: &Path, progress: &mut Progress) -> Result<(), String> {
    progress.checkpoint()?;
    let mut totals = Totals::default();
    let mut ignored = Vec::new();
    scan(source, &mut totals, &mut ignored, &progress.handle.cancel);

    match fs::rename(source, target) {
        Ok(_) => {
            progress.files_done += totals.files;
            progress.bytes_done += totals.bytes;
            progress.flush("copying", &source.to_string_lossy());
            Ok(())
        }
        Err(_) => {
            copy_item(source, target, progress)?;
            remove_path(source)
        }
    }
}

fn run_transfer(app: &AppHandle, id: u64, handle: Arc<TransferHandle>, request: TransferRequest) {
    let destination = fs_path(&request.dest);
    let mut errors: Vec<String> = Vec::new();

    emit_progress(app, id, "scanning", 0, 0, 0, 0, "");

    let mut totals = Totals::default();
    for raw in &request.paths {
        scan(&fs_path(raw), &mut totals, &mut errors, &handle.cancel);
    }
    if handle.cancel.load(Ordering::SeqCst) {
        let _ = app.emit(
            "transfer:done",
            TransferDone {
                id,
                dest: request.dest,
                canceled: true,
                errors: Vec::new(),
                files_done: 0,
                bytes_done: 0,
            },
        );
        return;
    }

    let mut progress = Progress {
        app,
        id,
        handle: handle.clone(),
        files_total: totals.files,
        bytes_total: totals.bytes,
        files_done: 0,
        bytes_done: 0,
        last_emit: Instant::now() - Duration::from_secs(1),
    };
    progress.flush("copying", "");

    for raw in &request.paths {
        if progress.canceled() {
            break;
        }
        let source = fs_path(raw);
        let Some(name) = source.file_name().map(|value| value.to_os_string()) else {
            continue;
        };
        let mut target = destination.join(&name);

        if target.exists() {
            match request.policy.as_str() {
                "skip" => {
                    progress.skip_source(&source);
                    continue;
                }
                "keep" => {
                    target = unique_target(&target);
                }
                _ => {
                    if let Err(error) = remove_path(&target) {
                        errors.push(format!("{raw}: {error}"));
                        continue;
                    }
                }
            }
        }

        if is_inside(&target, &source) {
            errors.push(format!("{raw}: cannot copy a folder into itself"));
            continue;
        }
        if target == source {
            errors.push(format!("{raw}: source and destination are the same"));
            continue;
        }

        let result = if request.move_items {
            move_item(&source, &target, &mut progress)
        } else {
            copy_item(&source, &target, &mut progress)
        };
        if let Err(error) = result {
            errors.push(format!("{raw}: {error}"));
        }
    }

    let canceled = handle.cancel.load(Ordering::SeqCst);
    progress.flush("done", "");
    let _ = app.emit(
        "transfer:done",
        TransferDone {
            id,
            dest: request.dest,
            canceled,
            errors: errors.into_iter().take(50).collect(),
            files_done: progress.files_done,
            bytes_done: progress.bytes_done,
        },
    );
}

#[tauri::command]
pub fn write_clipboard_files(paths: Vec<String>) -> Result<(), String> {
    use clipboard_win::{formats, Clipboard, Setter};

    let _clipboard = Clipboard::new().map_err(|error| error.to_string())?;
    formats::FileList
        .write_clipboard(&paths)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn read_clipboard_files() -> Result<Vec<String>, String> {
    use clipboard_win::{formats, Clipboard, Getter};

    let _clipboard = Clipboard::new().map_err(|error| error.to_string())?;
    let mut files: Vec<String> = Vec::new();
    formats::FileList
        .read_clipboard(&mut files)
        .map_err(|error| error.to_string())?;
    Ok(files)
}

#[tauri::command]
pub fn read_clipboard_text() -> Result<String, String> {
    use clipboard_win::{formats, Clipboard, Getter};

    let _clipboard = Clipboard::new().map_err(|error| error.to_string())?;
    let mut text = String::new();
    formats::Unicode
        .read_clipboard(&mut text)
        .map_err(|error| error.to_string())?;
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_plain_names() {
        assert_eq!(validate_name("Report.txt").unwrap(), "Report.txt");
        assert!(validate_name("  ").is_err());
        assert!(validate_name("bad/name").is_err());
        assert!(validate_name("CON").is_err());
        assert!(validate_name("ends.").is_err());
    }

    #[test]
    fn keeps_unique_names_apart() {
        assert!(validate_name("photo (1).png").is_ok());
        assert!(validate_name("a:b").is_err());
    }

    #[test]
    fn detects_nested_destinations() {
        assert!(is_inside(
            Path::new("C:\\Data\\Backup\\copy"),
            Path::new("C:\\Data\\Backup")
        ));
        assert!(!is_inside(
            Path::new("C:\\Data\\Other\\copy"),
            Path::new("C:\\Data\\Backup")
        ));
        assert!(!is_inside(
            Path::new("C:\\Data\\Backup"),
            Path::new("C:\\Data\\Backup")
        ));
    }

    #[test]
    fn creates_renames_and_deletes_folders() {
        let base = std::env::temp_dir().join(format!("nexfile-ops-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        let created = create_folder(base.to_string_lossy().to_string(), "alpha".into()).unwrap();
        assert!(Path::new(&created).is_dir());

        let renamed = rename_path(created.clone(), "beta".into()).unwrap();
        assert!(!Path::new(&created).exists());
        assert!(Path::new(&renamed).is_dir());

        let report = delete_paths(vec![renamed.clone()], true);
        assert_eq!(report.deleted.len(), 1);
        assert!(report.failed.is_empty());
        assert!(!Path::new(&renamed).exists());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn creates_files_and_rejects_duplicates() {
        let base =
            std::env::temp_dir().join(format!("nexfile-create-file-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        let created = create_file(base.to_string_lossy().to_string(), "notes.txt".into()).unwrap();
        assert!(Path::new(&created).is_file());
        assert_eq!(fs::metadata(&created).unwrap().len(), 0);
        assert!(create_file(base.to_string_lossy().to_string(), "notes.txt".into()).is_err());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn detects_existing_destination_names() {
        let base = std::env::temp_dir().join(format!("nexfile-conflict-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let source = base.join("source");
        let dest = base.join("dest");
        fs::create_dir_all(&source).unwrap();
        fs::create_dir_all(&dest).unwrap();
        fs::write(source.join("note.txt"), b"a").unwrap();
        fs::write(dest.join("note.txt"), b"b").unwrap();

        let conflicts = check_conflicts(
            vec![source.join("note.txt").to_string_lossy().to_string()],
            dest.to_string_lossy().to_string(),
        );
        assert_eq!(conflicts.len(), 1);

        let _ = fs::remove_dir_all(&base);
    }
}

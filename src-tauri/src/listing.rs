use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use serde::Serialize;

use crate::system::fs_path;

const FIRST_CHUNK: usize = 400;
const MAX_LISTINGS: usize = 12;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: i64,
    pub created: i64,
    pub ext: String,
    pub hidden: bool,
}

pub struct Listing {
    pub entries: Arc<Vec<Entry>>,
    pub total: usize,
}

#[derive(Default)]
pub struct ListingCache {
    pub map: HashMap<u64, Arc<Listing>>,
    pub order: VecDeque<u64>,
    pub next_id: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListingInfo {
    pub id: u64,
    pub path: String,
    pub total: usize,
    pub entries: Vec<Entry>,
}

fn timestamp(time: std::io::Result<std::time::SystemTime>) -> i64 {
    time.ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(windows)]
fn hidden_attr(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & 0x2 != 0
}

#[cfg(not(windows))]
fn hidden_attr(_meta: &fs::Metadata) -> bool {
    false
}

#[cfg(not(windows))]
fn dot_hidden(name: &str) -> bool {
    name.starts_with('.')
}

#[cfg(windows)]
fn dot_hidden(_name: &str) -> bool {
    false
}

fn join_display(base: &str, name: &str) -> String {
    if base.ends_with('\\') {
        format!("{base}{name}")
    } else {
        format!("{base}\\{name}")
    }
}

fn extension_of(name: &str) -> String {
    Path::new(name)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

pub fn read_dir_entries(
    base: &str,
    show_hidden: bool,
    filter: &str,
) -> Result<Vec<Entry>, String> {
    let target = fs_path(base);
    let read = fs::read_dir(&target).map_err(|e| friendly_error(e, base))?;
    let needle = filter.to_lowercase();
    let mut out = Vec::new();

    for item in read.flatten() {
        let name = item.file_name().to_string_lossy().to_string();
        let is_dir = item.file_type().map(|t| t.is_dir()).unwrap_or(false);
        let meta = item.metadata().ok();
        let hidden = meta.as_ref().map(hidden_attr).unwrap_or(false) || dot_hidden(&name);
        if hidden && !show_hidden {
            continue;
        }
        if !needle.is_empty() && !name.to_lowercase().contains(&needle) {
            continue;
        }
        let size = if is_dir {
            0
        } else {
            meta.as_ref().map(|m| m.len()).unwrap_or(0)
        };
        out.push(Entry {
            path: join_display(base, &name),
            ext: if is_dir {
                String::new()
            } else {
                extension_of(&name)
            },
            modified: meta
                .as_ref()
                .map(|m| timestamp(m.modified()))
                .unwrap_or(0),
            created: meta
                .as_ref()
                .map(|m| timestamp(m.created()))
                .unwrap_or(0),
            hidden,
            size,
            is_dir,
            name,
        });
    }

    Ok(out)
}

fn friendly_error(err: std::io::Error, path: &str) -> String {
    use std::io::ErrorKind;
    match err.kind() {
        ErrorKind::NotFound => format!("{path} no longer exists"),
        ErrorKind::PermissionDenied => format!("Access is denied: {path}"),
        _ => err.to_string(),
    }
}

fn sort_entries(entries: &mut [Entry], key: &str, desc: bool) {
    entries.sort_by(|a, b| {
        let folders = b.is_dir.cmp(&a.is_dir);
        if folders != std::cmp::Ordering::Equal {
            return folders;
        }
        let ord = match key {
            "size" => a.size.cmp(&b.size),
            "modified" => a.modified.cmp(&b.modified),
            "type" => a
                .ext
                .cmp(&b.ext)
                .then_with(|| natord::compare_ignore_case(&a.name, &b.name)),
            _ => natord::compare_ignore_case(&a.name, &b.name),
        };
        if desc {
            ord.reverse()
        } else {
            ord
        }
    });
}

#[tauri::command(async)]
pub fn open_listing(
    state: tauri::State<'_, crate::AppState>,
    path: String,
    sort_key: String,
    sort_desc: bool,
    show_hidden: bool,
    filter: String,
) -> Result<ListingInfo, String> {
    if path.trim().is_empty() {
        return Err("No folder selected".into());
    }

    let mut entries = read_dir_entries(&path, show_hidden, &filter)?;
    sort_entries(&mut entries, &sort_key, sort_desc);
    let total = entries.len();
    let first = entries.iter().take(FIRST_CHUNK).cloned().collect();
    let entries = Arc::new(entries);

    let mut cache = state
        .listings
        .lock()
        .map_err(|_| "listing state unavailable".to_string())?;
    let id = cache.next_id;
    cache.next_id += 1;
    if cache.order.len() >= MAX_LISTINGS {
        if let Some(old) = cache.order.pop_front() {
            cache.map.remove(&old);
        }
    }
    cache.map.insert(
        id,
        Arc::new(Listing {
            entries,
            total,
        }),
    );
    cache.order.push_back(id);

    Ok(ListingInfo {
        id,
        path,
        total,
        entries: first,
    })
}

#[tauri::command]
pub fn close_listing(state: tauri::State<'_, crate::AppState>, id: u64) {
    if let Ok(mut cache) = state.listings.lock() {
        cache.map.remove(&id);
        cache.order.retain(|entry| *entry != id);
    }
}

#[tauri::command]
pub fn read_listing(
    state: tauri::State<'_, crate::AppState>,
    id: u64,
    offset: usize,
    count: usize,
) -> Result<Vec<Entry>, String> {
    let cache = state
        .listings
        .lock()
        .map_err(|_| "listing state unavailable".to_string())?;
    let listing = cache
        .map
        .get(&id)
        .ok_or_else(|| "Folder listing expired, refresh and try again".to_string())?;
    let start = offset.min(listing.total);
    let end = (offset + count.clamp(1, 2000)).min(listing.total);
    Ok(listing.entries[start..end].to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(name: &str, is_dir: bool, size: u64, modified: i64) -> Entry {
        Entry {
            name: name.to_string(),
            path: join_display("C:\\Test", name),
            is_dir,
            size,
            modified,
            created: 0,
            ext: extension_of(name),
            hidden: false,
        }
    }

    #[test]
    fn folders_sort_before_files() {
        let mut entries = vec![
            make("zeta.txt", false, 10, 0),
            make("alpha", true, 0, 0),
            make("beta.txt", false, 5, 0),
        ];
        sort_entries(&mut entries, "name", false);
        let names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(names, ["alpha", "beta.txt", "zeta.txt"]);
    }

    #[test]
    fn names_sort_naturally() {
        let mut entries = vec![
            make("file10.txt", false, 0, 0),
            make("file2.txt", false, 0, 0),
            make("file1.txt", false, 0, 0),
        ];
        sort_entries(&mut entries, "name", false);
        let names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(names, ["file1.txt", "file2.txt", "file10.txt"]);
    }

    #[test]
    fn sorting_descending_reverses_within_groups() {
        let mut entries = vec![
            make("small.txt", false, 5, 0),
            make("large.txt", false, 500, 0),
            make("folder", true, 0, 0),
        ];
        sort_entries(&mut entries, "size", true);
        assert!(entries[0].is_dir);
        assert_eq!(entries[1].name, "large.txt");
        assert_eq!(entries[2].name, "small.txt");
    }

    #[test]
    fn joins_display_paths_without_doubling_separators() {
        assert_eq!(join_display("C:\\", "Users"), "C:\\Users");
        assert_eq!(join_display("C:\\Users", "Ada"), "C:\\Users\\Ada");
        assert_eq!(join_display("\\\\server\\share", "docs"), "\\\\server\\share\\docs");
    }
}

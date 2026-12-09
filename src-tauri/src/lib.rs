mod icons;
mod listing;
mod ops;
mod store;
mod system;
mod watch;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use tauri::Manager;

pub struct AppState {
    pub listings: Mutex<listing::ListingCache>,
    pub icons: Mutex<HashMap<String, Option<String>>>,
    pub watchers: Mutex<HashMap<u64, notify::RecommendedWatcher>>,
    pub transfers: ops::TransferRegistry,
    pub mica: AtomicBool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            listings: Mutex::new(listing::ListingCache::default()),
            icons: Mutex::new(HashMap::new()),
            watchers: Mutex::new(HashMap::new()),
            transfers: ops::TransferRegistry::default(),
            mica: AtomicBool::new(false),
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .setup(|app| {
            #[cfg(windows)]
            {
                if let Some(window) = app.get_webview_window("main") {
                    let dark = system::read_appearance().dark;
                    let mica = window_vibrancy::apply_mica(window, Some(dark)).is_ok();
                    app.state::<AppState>().mica.store(mica, Ordering::SeqCst);
                }
            }
            let _ = app;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            system::list_drives,
            system::get_known_folders,
            system::open_path,
            system::reveal_path,
            system::open_terminal,
            system::open_properties,
            system::open_with,
            system::system_appearance,
            system::window_effects,
            listing::open_listing,
            listing::read_listing,
            listing::close_listing,
            icons::get_icon,
            ops::create_folder,
            ops::rename_path,
            ops::delete_paths,
            ops::check_conflicts,
            ops::start_transfer,
            ops::cancel_transfer,
            ops::pause_transfer,
            ops::write_clipboard_files,
            ops::read_clipboard_files,
            ops::read_clipboard_text,
            store::load_state,
            store::save_state,
            store::config_dir,
            watch::watch_path,
            watch::unwatch_path,
        ])
        .run(tauri::generate_context!())
        .expect("error while running NexFile");
}

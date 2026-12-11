mod archivers;
mod dragout;
mod icons;
mod integration;
mod listing;
mod ops;
mod store;
mod system;
mod watch;

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use tauri::{Emitter, Manager};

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

pub fn handle_cli() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|arg| arg == "--install-integration") {
        let result = integration::apply_integration(integration::IntegrationOptions {
            context_menu: true,
            folder_handler: true,
            startup: false,
        });
        return Some(if result.is_ok() { 0 } else { 1 });
    }

    if args.iter().any(|arg| arg == "--uninstall-cleanup") {
        let result = integration::restore_integration();
        return Some(if result.is_ok() { 0 } else { 1 });
    }

    if let Some(path) = integration::shell_open_path(&args) {
        let is_dir = !path.is_empty() && Path::new(&path).is_dir();
        if !is_dir {
            integration::delegate_to_explorer(&path);
            return Some(0);
        }
    }

    None
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if let Some(path) = integration::shell_open_path(&argv) {
                if !path.is_empty() && Path::new(&path).is_dir() {
                    let _ = app.emit("integration:open-path", path);
                } else {
                    integration::delegate_to_explorer(&path);
                }
            } else if let Some(path) = integration::path_from_args(&argv) {
                let _ = app.emit("integration:open-path", path);
            }

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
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
            system::file_properties,
            system::system_info,
            system::system_appearance,
            system::window_effects,
            archivers::list_archivers,
            archivers::extract_archive,
            archivers::create_archive,
            listing::open_listing,
            listing::read_listing,
            listing::close_listing,
            icons::get_icon,
            ops::create_folder,
            ops::create_file,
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
            integration::integration_status,
            integration::apply_integration,
            integration::restore_integration,
            integration::integration_test,
            integration::initial_path,
            watch::watch_path,
            watch::unwatch_path,
            dragout::start_drag_out,
        ])
        .run(tauri::generate_context!())
        .expect("error while running NexFile");
}

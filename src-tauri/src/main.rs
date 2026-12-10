#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Some(code) = nexfile_lib::handle_cli() {
        std::process::exit(code);
    }
    nexfile_lib::run()
}

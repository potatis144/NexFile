use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
use winreg::RegKey;

const CLASSES: [&str; 3] = ["Folder", "Directory", "Drive"];
const CONTEXT_VERB: &str = "NexFile";
const BACKUP_FILE: &str = "integration-backup.json";
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrationStatus {
    pub exe_path: String,
    pub context_menu: bool,
    pub folder_handler: bool,
    pub startup: bool,
    pub backup_present: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrationOptions {
    pub context_menu: bool,
    pub folder_handler: bool,
    pub startup: bool,
}

#[derive(Serialize, Deserialize, Clone)]
struct ClassBackup {
    class: String,
    shell_existed: bool,
    shell_default: Option<String>,
    open_existed: bool,
    command: Option<String>,
    delegate: Option<String>,
}

#[derive(Serialize, Deserialize, Default)]
struct Backup {
    classes: Vec<ClassBackup>,
}

fn hkcu() -> RegKey {
    RegKey::predef(HKEY_CURRENT_USER)
}

fn open_write(path: &str) -> Option<RegKey> {
    hkcu().open_subkey_with_flags(path, KEY_READ | KEY_WRITE).ok()
}

fn exe_path() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|error| format!("Could not locate NexFile: {error}"))
}

fn backup_path() -> Result<PathBuf, String> {
    Ok(crate::store::state_dir()?.join(BACKUP_FILE))
}

fn load_backup() -> Option<Backup> {
    let path = backup_path().ok()?;
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn save_backup(backup: &Backup) -> Result<(), String> {
    let text = serde_json::to_string_pretty(backup).map_err(|error| error.to_string())?;
    fs::write(backup_path()?, text).map_err(|error| error.to_string())
}

fn set_context_verb(base: &str, placeholder: &str, exe: &str) -> Result<(), String> {
    let root = hkcu();
    let verb_path = format!("Software\\Classes\\{base}\\shell\\{CONTEXT_VERB}");
    let (verb, _) = root
        .create_subkey(&verb_path)
        .map_err(|error| error.to_string())?;
    verb.set_value("", &"Open in NexFile".to_string())
        .map_err(|error| error.to_string())?;
    verb.set_value("Icon", &exe.to_string())
        .map_err(|error| error.to_string())?;
    let (command, _) = root
        .create_subkey(format!("{verb_path}\\command"))
        .map_err(|error| error.to_string())?;
    command
        .set_value("", &format!("\"{exe}\" \"{placeholder}\""))
        .map_err(|error| error.to_string())?;
    Ok(())
}

fn context_verb_paths() -> [(&'static str, &'static str); 3] {
    [
        ("Directory", "%1"),
        ("Directory\\Background", "%V"),
        ("Drive", "%1"),
    ]
}

fn enable_context_menu(exe: &str) -> Result<(), String> {
    for (base, placeholder) in context_verb_paths() {
        set_context_verb(base, placeholder, exe)?;
    }
    Ok(())
}

fn disable_context_menu() {
    for (base, _) in context_verb_paths() {
        let path = format!("Software\\Classes\\{base}\\shell");
        if let Some(key) = open_write(&path) {
            let _ = key.delete_subkey_all(CONTEXT_VERB);
        }
    }
}

fn context_menu_enabled() -> bool {
    hkcu()
        .open_subkey("Software\\Classes\\Directory\\shell\\NexFile")
        .is_ok()
}

fn enable_folder_handler(exe: &str) -> Result<(), String> {
    if load_backup().is_none() {
        let mut collected = Backup::default();
        for class in CLASSES {
            let shell_path = format!("Software\\Classes\\{class}\\shell");
            match hkcu().open_subkey(&shell_path) {
                Ok(shell) => {
                    let shell_default = shell.get_value::<String, _>("").ok();
                    let open = shell.open_subkey("open");
                    let (open_existed, command, delegate) = match open {
                        Ok(open) => (
                            true,
                            open.open_subkey("command")
                                .ok()
                                .and_then(|command| command.get_value::<String, _>("").ok()),
                            open.get_value::<String, _>("DelegateExecute").ok(),
                        ),
                        Err(_) => (false, None, None),
                    };
                    collected.classes.push(ClassBackup {
                        class: class.to_string(),
                        shell_existed: true,
                        shell_default,
                        open_existed,
                        command,
                        delegate,
                    });
                }
                Err(_) => {
                    collected.classes.push(ClassBackup {
                        class: class.to_string(),
                        shell_existed: false,
                        shell_default: None,
                        open_existed: false,
                        command: None,
                        delegate: None,
                    });
                }
            }
        }
        save_backup(&collected)?;
    }

    for class in CLASSES {
        let shell_path = format!("Software\\Classes\\{class}\\shell");
        let root = hkcu();
        let (shell, _) = root
            .create_subkey(&shell_path)
            .map_err(|error| error.to_string())?;

        shell
            .set_value("", &"NexFileOpen".to_string())
            .map_err(|error| error.to_string())?;

        let (verb, _) = root
            .create_subkey(format!("{shell_path}\\NexFileOpen"))
            .map_err(|error| error.to_string())?;
        verb.set_value("", &"Open in NexFile".to_string())
            .map_err(|error| error.to_string())?;
        verb.set_value("Icon", &exe.to_string())
            .map_err(|error| error.to_string())?;
        let (verb_command, _) = root
            .create_subkey(format!("{shell_path}\\NexFileOpen\\command"))
            .map_err(|error| error.to_string())?;
        verb_command
            .set_value("", &format!("\"{exe}\" --shell-open \"%1\""))
            .map_err(|error| error.to_string())?;

        let (open, _) = root
            .create_subkey(format!("{shell_path}\\open"))
            .map_err(|error| error.to_string())?;
        open.set_value("DelegateExecute", &"".to_string())
            .map_err(|error| error.to_string())?;
        let (command, _) = root
            .create_subkey(format!("{shell_path}\\open\\command"))
            .map_err(|error| error.to_string())?;
        command
            .set_value("", &format!("\"{exe}\" --shell-open \"%1\""))
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn disable_folder_handler() -> Result<(), String> {
    if let Some(backup) = load_backup() {
        for entry in backup.classes {
            let shell_path = format!("Software\\Classes\\{}\\shell", entry.class);
            if let Some(shell) = open_write(&shell_path) {
                match entry.shell_default {
                    Some(value) => {
                        let _ = shell.set_value("", &value);
                    }
                    None => {
                        let _ = shell.delete_value("");
                    }
                }
                let _ = shell.delete_subkey_all("NexFileOpen");

                match entry.open_existed {
                    true => {
                        if let Ok((open, _)) = shell.create_subkey("open") {
                            match entry.command {
                                Some(value) => {
                                    if let Ok((command, _)) = open.create_subkey("command") {
                                        let _ = command.set_value("", &value);
                                    }
                                }
                                None => {
                                    let _ = open.delete_subkey_all("command");
                                }
                            }
                            match entry.delegate {
                                Some(value) => {
                                    let _ = open.set_value("DelegateExecute", &value);
                                }
                                None => {
                                    let _ = open.delete_value("DelegateExecute");
                                }
                            }
                        }
                    }
                    false => {
                        let _ = shell.delete_subkey_all("open");
                    }
                }

                let empty = shell.enum_keys().next().is_none()
                    && shell.enum_values().next().is_none();
                if empty || !entry.shell_existed {
                    if let Some(class_key) =
                        open_write(&format!("Software\\Classes\\{}", entry.class))
                    {
                        let _ = class_key.delete_subkey("shell");
                    }
                }
            }
        }
        let _ = fs::remove_file(backup_path()?);
        return Ok(());
    }

    for class in CLASSES {
        let shell_path = format!("Software\\Classes\\{class}\\shell");
        if let Some(shell) = open_write(&shell_path) {
            if shell.get_value::<String, _>("").ok().as_deref() == Some("NexFileOpen") {
                let _ = shell.delete_value("");
            }
            let ours = shell
                .open_subkey("open\\command")
                .ok()
                .and_then(|command| command.get_value::<String, _>("").ok())
                .map(|value| value.contains("--shell-open"))
                .unwrap_or(false);
            if ours {
                let _ = shell.delete_subkey_all("open");
            }
            let _ = shell.delete_subkey_all("NexFileOpen");
        }
    }
    Ok(())
}

fn folder_handler_enabled() -> bool {
    if load_backup().is_some() {
        return true;
    }

    let default_is_ours = hkcu()
        .open_subkey("Software\\Classes\\Folder\\shell")
        .ok()
        .and_then(|key| key.get_value::<String, _>("").ok())
        .as_deref()
        == Some("NexFileOpen");
    let open_is_ours = hkcu()
        .open_subkey("Software\\Classes\\Folder\\shell\\open\\command")
        .ok()
        .and_then(|command| command.get_value::<String, _>("").ok())
        .map(|value| value.contains("--shell-open"))
        .unwrap_or(false);

    default_is_ours || open_is_ours
}

fn set_startup(enabled: bool, exe: &str) -> Result<(), String> {
    let root = hkcu();
    if enabled {
        let (run, _) = root
            .create_subkey(RUN_KEY)
            .map_err(|error| error.to_string())?;
        run.set_value("NexFile", &format!("\"{exe}\" --startup"))
            .map_err(|error| error.to_string())?;
    } else if let Ok((run, _)) = root.create_subkey(RUN_KEY) {
        let _ = run.delete_value("NexFile");
    }
    Ok(())
}

fn startup_enabled() -> bool {
    hkcu()
        .open_subkey(RUN_KEY)
        .ok()
        .and_then(|key| key.get_value::<String, _>("NexFile").ok())
        .is_some()
}

#[cfg(windows)]
fn notify_shell() {
    use windows::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
}

#[cfg(not(windows))]
fn notify_shell() {}

pub fn status() -> Result<IntegrationStatus, String> {
    Ok(IntegrationStatus {
        exe_path: exe_path()?.to_string_lossy().to_string(),
        context_menu: context_menu_enabled(),
        folder_handler: folder_handler_enabled(),
        startup: startup_enabled(),
        backup_present: backup_path().map(|path| path.exists()).unwrap_or(false),
    })
}

#[tauri::command]
pub fn integration_status() -> Result<IntegrationStatus, String> {
    status()
}

#[tauri::command]
pub fn apply_integration(options: IntegrationOptions) -> Result<IntegrationStatus, String> {
    let exe = exe_path()?;
    let exe = exe.to_string_lossy().to_string();

    if options.context_menu {
        enable_context_menu(&exe)?;
    } else {
        disable_context_menu();
    }

    if options.folder_handler {
        enable_folder_handler(&exe)?;
    } else {
        disable_folder_handler()?;
    }

    set_startup(options.startup, &exe)?;
    notify_shell();
    status()
}

#[tauri::command]
pub fn restore_integration() -> Result<IntegrationStatus, String> {
    disable_context_menu();
    disable_folder_handler()?;
    set_startup(false, "")?;
    notify_shell();
    status()
}

#[tauri::command]
pub fn integration_test() -> Result<String, String> {
    let directory = std::env::temp_dir().join("NexFile Integration Test");
    fs::create_dir_all(&directory).map_err(|error| error.to_string())?;

    #[cfg(windows)]
    {
        use windows::core::PCWSTR;
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let mut wide = directory.to_string_lossy().encode_utf16().collect::<Vec<u16>>();
        wide.push(0);
        let result = unsafe {
            ShellExecuteW(
                None,
                windows::core::w!("open"),
                PCWSTR(wide.as_ptr()),
                None,
                None,
                SW_SHOWNORMAL,
            )
        };
        if result.0 as isize <= 32 {
            return Err("Windows could not open the test folder".into());
        }
    }

    Ok(directory.to_string_lossy().to_string())
}

pub fn shell_open_path(args: &[String]) -> Option<String> {
    let index = args.iter().position(|arg| arg == "--shell-open")?;
    let value = args.get(index + 1)?;
    Some(value.trim_matches('"').to_string())
}

pub fn path_from_args(args: &[String]) -> Option<String> {
    for arg in args.iter().skip(1) {
        if arg.starts_with('-') {
            continue;
        }
        let value = arg.trim_matches('"');
        if !value.is_empty() && Path::new(value).is_dir() {
            return Some(value.to_string());
        }
    }
    None
}

pub fn delegate_to_explorer(path: &str) {
    let mut command = Command::new("explorer.exe");
    if path.starts_with("::") {
        command.arg(format!("shell:{path}"));
    } else if !path.is_empty() {
        command.arg(path);
    }
    let _ = command.spawn();
}

#[tauri::command]
pub fn initial_path() -> Option<String> {
    path_from_args(&std::env::args().collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deletes_a_default_registry_value() {
        let path = format!("Software\\NexFileTest-{}", std::process::id());
        let root = hkcu();
        let (key, _) = root.create_subkey(&path).unwrap();
        key.set_value("", &"value".to_string()).unwrap();
        assert_eq!(key.get_value::<String, _>("").unwrap(), "value");
        key.delete_value("").unwrap();
        assert!(key.get_value::<String, _>("").is_err());
        let _ = root.delete_subkey_all(&path);
    }
}

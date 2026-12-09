use std::path::PathBuf;

use serde::Serialize;

pub fn fs_path(path: &str) -> PathBuf {
    let normalized = path.replace('/', "\\");
    let trimmed = if normalized.len() > 3 {
        normalized.trim_end_matches('\\').to_string()
    } else {
        normalized.clone()
    };
    let value = if trimmed.is_empty() { &normalized } else { &trimmed };

    if value.starts_with("\\\\?\\") {
        return PathBuf::from(value);
    }
    if value.len() > 240 {
        if value.starts_with("\\\\") {
            return PathBuf::from(format!("\\\\?\\UNC\\{}", &value[2..]));
        }
        if value.as_bytes().get(1) == Some(&b':') {
            return PathBuf::from(format!("\\\\?\\{value}"));
        }
    }
    PathBuf::from(value)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Drive {
    pub path: String,
    pub label: String,
    pub total: u64,
    pub free: u64,
    pub kind: String,
}

fn kind_name(kind: &str) -> &'static str {
    match kind {
        "fixed" => "Local Disk",
        "removable" => "Removable Disk",
        "network" => "Network Drive",
        "optical" => "DVD Drive",
        "ram" => "RAM Disk",
        _ => "Drive",
    }
}

#[cfg(windows)]
#[tauri::command(async)]
pub fn list_drives() -> Vec<Drive> {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
    };
    use windows::Win32::System::WindowsProgramming::{
        DRIVE_CDROM, DRIVE_FIXED, DRIVE_NO_ROOT_DIR, DRIVE_RAMDISK, DRIVE_REMOTE, DRIVE_REMOVABLE,
    };

    let mut out = Vec::new();
    unsafe {
        let mask = GetLogicalDrives();
        for index in 0..26u8 {
            if mask & (1 << index) == 0 {
                continue;
            }
            let letter = (b'A' + index) as char;
            let root = format!("{letter}:\\");
            let mut wide = root.encode_utf16().collect::<Vec<u16>>();
            wide.push(0);
            let root_ptr = PCWSTR(wide.as_ptr());

            let drive_type = GetDriveTypeW(root_ptr);
            if drive_type == DRIVE_NO_ROOT_DIR || drive_type == 0 {
                continue;
            }
            let kind = if drive_type == DRIVE_FIXED {
                "fixed"
            } else if drive_type == DRIVE_REMOVABLE {
                "removable"
            } else if drive_type == DRIVE_REMOTE {
                "network"
            } else if drive_type == DRIVE_CDROM {
                "optical"
            } else if drive_type == DRIVE_RAMDISK {
                "ram"
            } else {
                "other"
            };

            let mut free = 0u64;
            let mut total = 0u64;
            let _ = GetDiskFreeSpaceExW(root_ptr, Some(&mut free), Some(&mut total), None);

            let mut label_buf = [0u16; 96];
            let mut fs_buf = [0u16; 32];
            let _ = GetVolumeInformationW(
                root_ptr,
                Some(&mut label_buf),
                None,
                None,
                None,
                Some(&mut fs_buf),
            );

            let label = from_wide(&label_buf);
            let label = if label.trim().is_empty() {
                format!("{} ({letter}:)", kind_name(kind))
            } else {
                format!("{} ({letter}:)", label.trim())
            };

            out.push(Drive {
                path: root,
                label,
                total,
                free,
                kind: kind.to_string(),
            });
        }
    }
    out
}

#[cfg(not(windows))]
#[tauri::command(async)]
pub fn list_drives() -> Vec<Drive> {
    vec![Drive {
        path: "/".to_string(),
        label: "Root".to_string(),
        total: 0,
        free: 0,
        kind: "fixed".to_string(),
    }]
}

#[cfg(windows)]
fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnownFolders {
    pub home: String,
    pub desktop: Option<String>,
    pub documents: Option<String>,
    pub downloads: Option<String>,
    pub pictures: Option<String>,
    pub music: Option<String>,
    pub videos: Option<String>,
}

fn display(path: PathBuf) -> Option<String> {
    let s = path.to_string_lossy().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

#[tauri::command]
pub fn get_known_folders() -> KnownFolders {
    let home = dirs::home_dir()
        .and_then(display)
        .unwrap_or_else(|| "C:\\".to_string());
    KnownFolders {
        home,
        desktop: dirs::desktop_dir().and_then(display),
        documents: dirs::document_dir().and_then(display),
        downloads: dirs::download_dir().and_then(display),
        pictures: dirs::picture_dir().and_then(display),
        music: dirs::audio_dir().and_then(display),
        videos: dirs::video_dir().and_then(display),
    }
}

#[cfg(windows)]
#[tauri::command]
pub fn open_path(path: String) -> Result<(), String> {
    use windows::core::{w, PCWSTR};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let mut wide = path.encode_utf16().collect::<Vec<u16>>();
    wide.push(0);
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        return Err(format!("Windows could not open {path}"));
    }
    Ok(())
}

#[cfg(not(windows))]
#[tauri::command]
pub fn open_path(path: String) -> Result<(), String> {
    let _ = path;
    Err("Opening files is only implemented on Windows".into())
}

#[tauri::command]
pub fn reveal_path(path: String) -> Result<(), String> {
    std::process::Command::new("explorer.exe")
        .arg(format!("/select,{path}"))
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_terminal(path: String) -> Result<(), String> {
    let escaped = path.replace('\'', "''");
    let script = format!("Set-Location -LiteralPath '{escaped}'");

    if std::process::Command::new("wt.exe")
        .args(["-d", &path])
        .spawn()
        .is_ok()
    {
        return Ok(());
    }

    std::process::Command::new("powershell.exe")
        .args(["-NoExit", "-Command", &script])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(windows)]
fn shell_verb(verb: windows::core::PCWSTR, path: &str) -> Result<(), String> {
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let mut wide = path.encode_utf16().collect::<Vec<u16>>();
    wide.push(0);
    let result = unsafe {
        ShellExecuteW(
            None,
            verb,
            windows::core::PCWSTR(wide.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        return Err(format!("Windows could not open {path}"));
    }
    Ok(())
}

#[cfg(windows)]
#[tauri::command]
pub fn open_properties(path: String) -> Result<(), String> {
    shell_verb(windows::core::w!("properties"), &path)
}

#[cfg(not(windows))]
#[tauri::command]
pub fn open_properties(path: String) -> Result<(), String> {
    let _ = path;
    Err("Properties are only implemented on Windows".into())
}

#[cfg(windows)]
#[tauri::command]
pub fn open_with(path: String) -> Result<(), String> {
    shell_verb(windows::core::w!("openas"), &path)
}

#[cfg(not(windows))]
#[tauri::command]
pub fn open_with(path: String) -> Result<(), String> {
    let _ = path;
    Err("Open with is only implemented on Windows".into())
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Appearance {
    pub dark: bool,
    pub accent: String,
}

#[cfg(windows)]
pub fn read_appearance() -> Appearance {
    use windows::Win32::Graphics::Dwm::DwmGetColorizationColor;
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let mut dark = true;
    if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize")
    {
        if let Ok(value) = key.get_value::<u32, _>("AppsUseLightTheme") {
            dark = value == 0;
        }
    }

    let mut color = 0u32;
    let mut opaque: windows::core::BOOL = unsafe { std::mem::zeroed() };
    let accent = unsafe {
        if DwmGetColorizationColor(&mut color, &mut opaque).is_ok() {
            let base = color & 0x00ff_ffff;
            format!("#{:06x}", base)
        } else {
            "#4cc2ff".to_string()
        }
    };

    Appearance { dark, accent }
}

#[cfg(not(windows))]
pub fn read_appearance() -> Appearance {
    Appearance {
        dark: true,
        accent: "#4cc2ff".to_string(),
    }
}

#[tauri::command]
pub fn system_appearance() -> Appearance {
    read_appearance()
}

#[tauri::command]
pub fn window_effects(state: tauri::State<'_, crate::AppState>) -> bool {
    state.mica.load(std::sync::atomic::Ordering::SeqCst)
}

#[cfg(all(test, windows))]
mod tests {
    use super::fs_path;

    #[test]
    fn trims_trailing_separators_on_real_paths() {
        assert_eq!(fs_path("C:\\Users\\Ada").to_string_lossy(), "C:\\Users\\Ada");
        assert_eq!(fs_path("C:\\Users\\Ada\\").to_string_lossy(), "C:\\Users\\Ada");
    }

    #[test]
    fn keeps_drive_roots_intact() {
        assert_eq!(fs_path("C:\\").to_string_lossy(), "C:\\");
    }

    #[test]
    fn prefixes_long_local_paths() {
        let long = format!("C:\\{}", "segment\\".repeat(40));
        assert!(fs_path(&long).to_string_lossy().starts_with("\\\\?\\C:\\"));
    }

    #[test]
    fn prefixes_long_unc_paths() {
        let long = format!("\\\\server\\share\\{}", "segment\\".repeat(40));
        assert!(fs_path(&long).to_string_lossy().starts_with("\\\\?\\UNC\\server\\share"));
    }
}

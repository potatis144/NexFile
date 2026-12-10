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
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{SHObjectProperties, SHOP_FILEPATH};

    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let shown = unsafe {
        SHObjectProperties(
            None,
            SHOP_FILEPATH,
            PCWSTR(wide.as_ptr()),
            PCWSTR::null(),
        )
    };
    if shown.as_bool() {
        return Ok(());
    }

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
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{SHOpenWithDialog, OAIF_ALLOW_REGISTRATION, OPENASINFO};

    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let info = OPENASINFO {
        pcszFile: PCWSTR(wide.as_ptr()),
        pcszClass: PCWSTR::null(),
        oaifInFlags: OAIF_ALLOW_REGISTRATION,
    };

    if unsafe { SHOpenWithDialog(None, &info) }.is_ok() {
        return Ok(());
    }

    std::process::Command::new("rundll32.exe")
        .args(["shell32.dll,OpenAs_RunDLL", &path])
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(not(windows))]
#[tauri::command]
pub fn open_with(path: String) -> Result<(), String> {
    let _ = path;
    Err("Open with is only implemented on Windows".into())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileProperties {
    pub name: String,
    pub path: String,
    pub kind: String,
    pub size: u64,
    pub created: i64,
    pub modified: i64,
    pub accessed: i64,
    pub attributes: Vec<String>,
    pub is_dir: bool,
    pub hidden: bool,
    pub system: bool,
    pub read_only: bool,
    pub sha256: Option<String>,
    pub target: Option<String>,
}

fn time_ms(time: std::io::Result<std::time::SystemTime>) -> i64 {
    time.ok()
        .and_then(|value| value.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|value| value.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(windows)]
fn attribute_names(path: &std::path::Path) -> (Vec<String>, bool, bool, bool) {
    use std::os::windows::fs::MetadataExt;

    let Ok(metadata) = std::fs::metadata(path) else {
        return (Vec::new(), false, false, false);
    };
    let flags = metadata.file_attributes();
    let mut names = Vec::new();
    let known = [
        (0x1, "Read-only"),
        (0x2, "Hidden"),
        (0x4, "System"),
        (0x10, "Directory"),
        (0x20, "Archive"),
        (0x100, "Temporary"),
        (0x400, "Reparse point"),
        (0x800, "Compressed"),
        (0x1000, "Offline"),
        (0x4000, "Encrypted"),
    ];
    for (bit, label) in known {
        if flags & bit != 0 {
            names.push(label.to_string());
        }
    }
    (
        names,
        flags & 0x2 != 0,
        flags & 0x4 != 0,
        flags & 0x1 != 0,
    )
}

#[cfg(not(windows))]
fn attribute_names(_path: &std::path::Path) -> (Vec<String>, bool, bool, bool) {
    (Vec::new(), false, false, false)
}

#[tauri::command(async)]
pub fn file_properties(path: String) -> Result<FileProperties, String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;

    let target = std::path::Path::new(&path);
    let metadata = std::fs::metadata(target).map_err(|error| error.to_string())?;
    let is_dir = metadata.is_dir();
    let name = target
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| path.clone());
    let ext = target
        .extension()
        .map(|value| value.to_string_lossy().to_uppercase())
        .unwrap_or_default();
    let kind = if is_dir {
        "Folder".to_string()
    } else if ext.is_empty() {
        "File".to_string()
    } else {
        ext
    };
    let (attributes, hidden, system, read_only) = attribute_names(target);

    let sha256 = if is_dir {
        None
    } else {
        let mut hasher = Sha256::new();
        let mut file = std::fs::File::open(target).map_err(|error| error.to_string())?;
        let mut buffer = vec![0u8; 1024 * 1024];
        loop {
            let read = file.read(&mut buffer).map_err(|error| error.to_string())?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
        }
        let digest = hasher.finalize();
        Some(digest.iter().map(|byte| format!("{byte:02x}")).collect())
    };

    let link_target = std::fs::read_link(target)
        .ok()
        .map(|value| value.to_string_lossy().to_string());

    Ok(FileProperties {
        name,
        path,
        kind,
        size: if is_dir { 0 } else { metadata.len() },
        created: time_ms(metadata.created()),
        modified: time_ms(metadata.modified()),
        accessed: time_ms(metadata.accessed()),
        attributes,
        is_dir,
        hidden,
        system,
        read_only,
        sha256,
        target: link_target,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub os: String,
    pub build: String,
    pub arch: String,
    pub cpu: String,
    pub cores: u32,
    pub memory: u64,
    pub webview2: Option<String>,
    pub app_version: String,
}

#[cfg(windows)]
fn webview2_version() -> Option<String> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::RegKey;

    for hive in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        for base in [
            "SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients",
            "SOFTWARE\\Microsoft\\EdgeUpdate\\Clients",
        ] {
            if let Ok(clients) = RegKey::predef(hive).open_subkey(base) {
                for name in clients.enum_keys().flatten() {
                    if let Ok(client) = clients.open_subkey(&name) {
                        let label: String = client.get_value("name").unwrap_or_default();
                        if label.to_lowercase().contains("webview2") {
                            if let Ok(version) = client.get_value::<String, _>("pv") {
                                return Some(version);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

#[tauri::command(async)]
pub fn system_info() -> SystemInfo {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;

    let mut os = "Windows".to_string();
    let mut build = String::new();
    if let Ok(key) = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion")
    {
        let product: String = key.get_value("ProductName").unwrap_or_default();
        let display: String = key.get_value("DisplayVersion").unwrap_or_default();
        let current_build: String = key.get_value("CurrentBuild").unwrap_or_default();
        let ubr: u32 = key.get_value("UBR").unwrap_or(0);
        let build_number: u32 = current_build.parse().unwrap_or(0);
        let product = if product.contains("Windows 10") && build_number >= 22000 {
            product.replace("Windows 10", "Windows 11")
        } else {
            product
        };
        os = if display.is_empty() {
            product
        } else {
            format!("{product} {display}")
        };
        build = if current_build.is_empty() {
            String::new()
        } else {
            format!("{current_build}.{ubr}")
        };
    }

    let cpu = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0")
        .ok()
        .and_then(|key| key.get_value::<String, _>("ProcessorNameString").ok())
        .unwrap_or_else(|| "Unknown".to_string());

    #[cfg(windows)]
    let memory = {
        use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if unsafe { GlobalMemoryStatusEx(&mut status) }.is_ok() {
            status.ullTotalPhys
        } else {
            0
        }
    };
    #[cfg(not(windows))]
    let memory = 0;

    SystemInfo {
        os,
        build,
        arch: std::env::consts::ARCH.to_string(),
        cpu,
        cores: std::thread::available_parallelism()
            .map(|value| value.get() as u32)
            .unwrap_or(0),
        memory,
        webview2: {
            #[cfg(windows)]
            {
                webview2_version()
            }
            #[cfg(not(windows))]
            {
                None
            }
        },
        app_version: env!("CARGO_PKG_VERSION").to_string(),
    }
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

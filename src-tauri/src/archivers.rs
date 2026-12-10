use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use winreg::RegKey;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Archiver {
    pub id: String,
    pub name: String,
    pub path: String,
}

fn app_path(exe: &str) -> Option<String> {
    for hive in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        for base in [
            "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths",
            "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\App Paths",
        ] {
            if let Ok(key) = RegKey::predef(hive).open_subkey(format!("{base}\\{exe}")) {
                if let Ok(value) = key.get_value::<String, _>("") {
                    let value = value.trim_matches('"').trim().to_string();
                    if !value.is_empty() && Path::new(&value).is_file() {
                        return Some(value);
                    }
                }
            }
        }
    }
    None
}

fn common_paths(names: &[&str]) -> Option<String> {
    let mut roots = Vec::new();
    for variable in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Ok(value) = std::env::var(variable) {
            roots.push(PathBuf::from(value));
        }
    }
    for root in roots {
        for name in names {
            let candidate = root.join(name);
            if candidate.is_file() {
                return Some(candidate.to_string_lossy().to_string());
            }
        }
    }
    None
}

fn find_winrar() -> Option<String> {
    app_path("WinRAR.exe").or_else(|| common_paths(&["WinRAR\\WinRAR.exe", "Programs\\WinRAR\\WinRAR.exe"]))
}

fn find_7zip() -> Option<String> {
    for exe in ["7zG.exe", "7z.exe", "7zFM.exe"] {
        if let Some(path) = app_path(exe) {
            return Some(path);
        }
    }
    common_paths(&[
        "7-Zip\\7zG.exe",
        "7-Zip\\7z.exe",
        "Programs\\7-Zip\\7zG.exe",
        "Programs\\7-Zip\\7z.exe",
    ])
}

pub fn detect() -> Vec<Archiver> {
    let mut found = Vec::new();
    if let Some(path) = find_winrar() {
        found.push(Archiver {
            id: "winrar".into(),
            name: "WinRAR".into(),
            path,
        });
    }
    if let Some(path) = find_7zip() {
        found.push(Archiver {
            id: "7zip".into(),
            name: "7-Zip".into(),
            path,
        });
    }
    found
}

#[tauri::command]
pub fn list_archivers() -> Vec<Archiver> {
    detect()
}

fn find(id: &str) -> Result<Archiver, String> {
    detect()
        .into_iter()
        .find(|entry| entry.id == id)
        .ok_or_else(|| "That archiver is not installed".to_string())
}

fn launch(path: &str, args: &[String]) -> Result<(), String> {
    let mut command = Command::new(path);
    command.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not start the archiver: {error}"))
}

#[tauri::command]
pub fn extract_archive(archiver: String, archive: String, dest: String) -> Result<(), String> {
    let tool = find(&archiver)?;
    std::fs::create_dir_all(&dest).map_err(|error| error.to_string())?;

    let args = if tool.id == "winrar" {
        vec![
            "x".to_string(),
            "-o+".to_string(),
            archive.clone(),
            format!("{}\\", dest.trim_end_matches('\\')),
        ]
    } else {
        vec![
            "x".to_string(),
            archive.clone(),
            format!("-o{}", dest),
            "-y".to_string(),
        ]
    };

    launch(&tool.path, &args)
}

#[tauri::command]
pub fn create_archive(
    archiver: String,
    paths: Vec<String>,
    dest: String,
    format: String,
) -> Result<(), String> {
    if paths.is_empty() {
        return Err("Nothing to archive".into());
    }
    let tool = find(&archiver)?;
    if let Some(parent) = Path::new(&dest).parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }

    let format = format.to_lowercase();
    let mut args = if tool.id == "winrar" {
        vec![
            "a".to_string(),
            "-r".to_string(),
            format!("-af{}", if format == "zip" { "zip" } else { "rar" }),
            dest.clone(),
        ]
    } else {
        vec![
            "a".to_string(),
            format!("-t{}", if format == "7z" { "7z" } else { "zip" }),
            dest.clone(),
        ]
    };
    args.extend(paths);

    launch(&tool.path, &args)
}

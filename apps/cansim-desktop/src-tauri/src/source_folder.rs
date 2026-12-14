//! Explicit local source navigation. Never reads or executes Python.
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SourceFolder {
    path: String,
}
fn inspect(path: &Path) -> Result<PathBuf, String> {
    if !path.is_absolute()
        || path.as_os_str().as_encoded_bytes().len() > 4096
        || path.to_string_lossy().chars().any(char::is_control)
    {
        return Err("Enter an absolute source-folder path of at most 4096 bytes".into());
    }
    let folder = path
        .canonicalize()
        .map_err(|e| format!("Source folder unavailable: {e}"))?;
    if !folder.is_dir() {
        return Err("Source folder must be a directory".into());
    }
    for file in ["config/workspace.py", "panels/main.py"] {
        if !std::fs::symlink_metadata(folder.join(file))
            .map_err(|_| format!("Missing {file} in source folder"))?
            .is_file()
        {
            return Err(format!(
                "{file} must be a regular file, not a link or device"
            ));
        }
    }
    Ok(folder)
}
#[tauri::command]
pub(crate) async fn inspect_workbench_source_folder(
    path: Option<String>,
) -> Result<SourceFolder, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path = match path {
            Some(path) => PathBuf::from(path),
            None => {
                let executable = std::env::current_exe().map_err(|e| e.to_string())?;
                crate::windows_kit_examples(&executable)
                    .unwrap_or_else(|| {
                        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../examples")
                    })
                    .join("motor-workspace/rich-servo")
            }
        };
        Ok(SourceFolder {
            path: inspect(&path)?.to_string_lossy().into_owned(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub(crate) async fn reveal_workbench_source_folder(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let folder = inspect(Path::new(&path))?;
        // A directory argument to the OS file manager, never a shell or a Python file.
        #[cfg(target_os = "macos")]
        let status = std::process::Command::new("/usr/bin/open")
            .arg("--")
            .arg(&folder)
            .status();
        #[cfg(target_os = "windows")]
        let status = std::process::Command::new("explorer.exe")
            .arg(&folder)
            .status();
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let status = std::process::Command::new("xdg-open").arg(&folder).status();
        if !status
            .map_err(|e| format!("Could not open the file manager: {e}"))?
            .success()
        {
            return Err("File manager did not open the folder".into());
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_navigation_requires_a_real_folder_and_never_executes_files() {
        assert!(inspect(Path::new("relative")).is_err());
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cansim-source-folder-{}-{stamp}",
            std::process::id()
        ));
        std::fs::create_dir(&path).unwrap(); // Never reuse or remove another test's folder.
        std::fs::create_dir_all(path.join("config")).unwrap();
        std::fs::create_dir_all(path.join("panels")).unwrap();
        assert!(inspect(&path).is_err());
        for name in ["config/workspace.py", "panels/main.py"] {
            std::fs::write(path.join(name), "raise Exception('must never execute')").unwrap();
        }
        assert_eq!(inspect(&path).unwrap(), path.canonicalize().unwrap());
        assert!(inspect(&path.join("config/workspace.py")).is_err());
        #[cfg(unix)]
        {
            std::fs::remove_file(path.join("panels/main.py")).unwrap();
            std::os::unix::fs::symlink("/dev/null", path.join("panels/main.py")).unwrap();
            assert!(inspect(&path).is_err());
        }
        std::fs::remove_dir_all(path).unwrap();
    }
}

//! Desktop preference adapter. The frontend cannot choose the preference-file
//! path, open artifacts or create recording directories through these commands.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering},
};

use cansim_application::{MAX_RECORDING_DIRECTORY_BYTES, RecordingStorageSettings};
use serde::{Deserialize, Serialize};
use tauri::Manager;

// JSON can expand one control byte into six escape bytes. A valid directory
// must never save successfully and then exceed the reader's own size limit.
const MAX_SETTINGS_BYTES: u64 = (MAX_RECORDING_DIRECTORY_BYTES * 6 + 256) as u64;

#[derive(Default)]
pub struct RecordingSettingsIo(Mutex<()>);

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DesktopRecordingStorageSettings {
    default_directory: String,
    custom_directory: Option<String>,
    effective_directory: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StoredPreference {
    version: u8,
    custom_directory: Option<String>,
}

fn presentation(
    settings: &RecordingStorageSettings,
) -> Result<DesktopRecordingStorageSettings, String> {
    let text = |path: &Path| {
        path.to_str()
            .map(str::to_owned)
            .ok_or_else(|| "recording directory cannot be displayed as UTF-8".to_owned())
    };
    Ok(DesktopRecordingStorageSettings {
        default_directory: text(settings.default_directory())?,
        custom_directory: settings.custom_directory().map(text).transpose()?,
        effective_directory: text(settings.effective_directory())?,
    })
}

fn regular_preference(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() => Ok(true),
        Ok(_) => Err(
            "recording preference must be a regular file, not a directory or symlink".to_owned(),
        ),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("could not inspect recording preference: {error}")),
    }
}

fn load(default: &Path, preference: &Path) -> Result<DesktopRecordingStorageSettings, String> {
    presentation(&load_policy(default, preference)?)
}

pub(crate) fn load_policy(
    default: &Path,
    preference: &Path,
) -> Result<RecordingStorageSettings, String> {
    let custom = if regular_preference(preference)? {
        let file = File::open(preference)
            .map_err(|e| format!("could not read recording preference: {e}"))?;
        let mut bytes = Vec::new();
        file.take(MAX_SETTINGS_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("could not read recording preference: {e}"))?;
        if bytes.len() as u64 > MAX_SETTINGS_BYTES {
            return Err("recording preference exceeds its size limit".to_owned());
        }
        let saved: StoredPreference = serde_json::from_slice(&bytes)
            .map_err(|e| format!("invalid recording preference: {e}"))?;
        if saved.version != 1 {
            return Err("unsupported recording preference version".to_owned());
        }
        saved.custom_directory
    } else {
        None
    };
    let settings =
        RecordingStorageSettings::resolve(default, custom.as_deref()).map_err(|e| e.to_string())?;
    // Fail before a capture can create files if this host path cannot cross
    // the current UTF-8 desktop presentation boundary.
    presentation(&settings)?;
    Ok(settings)
}

fn save(
    default: &Path,
    preference: &Path,
    custom: Option<&str>,
) -> Result<DesktopRecordingStorageSettings, String> {
    save_with_publish(default, preference, custom, |source, destination| {
        fs::rename(source, destination)
    })
}

fn save_with_publish(
    default: &Path,
    preference: &Path,
    custom: Option<&str>,
    publish: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> Result<DesktopRecordingStorageSettings, String> {
    // Validate everything before touching preferences; directory writability
    // belongs to capture-start preflight, not this path selection operation.
    let settings = RecordingStorageSettings::resolve(default, custom).map_err(|e| e.to_string())?;
    let snapshot = presentation(&settings)?;
    regular_preference(preference)?;
    let bytes = serde_json::to_vec(&StoredPreference {
        version: 1,
        custom_directory: snapshot.custom_directory.clone(),
    })
    .map_err(|e| e.to_string())?;
    let parent = preference
        .parent()
        .ok_or("recording preference has no parent")?;
    fs::create_dir_all(parent)
        .map_err(|e| format!("could not create preference directory: {e}"))?;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let staging = parent.join(format!(
        ".recording-settings-{}-{nonce}-{}.pending",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&staging)
        .map_err(|e| format!("could not stage recording preference: {e}"))?;
    let result = (|| {
        file.write_all(&bytes)?;
        file.sync_all()?;
        // Close first: Windows cannot rename our still-open staging file.
        drop(file);
        publish(&staging, preference)
    })();
    if let Err(error) = result {
        // Only the exact staging file created by this operation is eligible
        // for cleanup. Never delete recordings or the previous preference.
        let _ = fs::remove_file(&staging);
        return Err(format!("could not save recording preference: {error}"));
    }
    Ok(snapshot)
}

fn paths(app: &tauri::AppHandle) -> Result<(PathBuf, PathBuf), String> {
    let default = app
        .path()
        .app_local_data_dir()
        .map_err(|e| e.to_string())?
        .join("recordings");
    let preference = app
        .path()
        .app_config_dir()
        .map_err(|e| e.to_string())?
        .join("recording-storage.v1.json");
    Ok((default, preference))
}

/// Called on the recording worker. Release this dedicated preference lock
/// before acquiring recording ownership; no nested session/settings locks.
pub(crate) fn resolve_for_start(
    app: &tauri::AppHandle,
) -> Result<RecordingStorageSettings, String> {
    let state = app.state::<RecordingSettingsIo>();
    let _guard = state
        .0
        .lock()
        .map_err(|_| "recording settings lock was poisoned".to_owned())?;
    let (default, preference) = paths(app)?;
    load_policy(&default, &preference)
}

#[tauri::command]
pub async fn get_recording_storage_settings(
    app: tauri::AppHandle,
) -> Result<DesktopRecordingStorageSettings, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<RecordingSettingsIo>();
        let _guard = state
            .0
            .lock()
            .map_err(|_| "recording settings lock was poisoned".to_owned())?;
        let (default, preference) = paths(&app)?;
        load(&default, &preference)
    })
    .await
    .map_err(|e| format!("recording settings worker failed: {e}"))?
}

#[tauri::command]
pub async fn save_recording_storage_settings(
    app: tauri::AppHandle,
    custom_directory: Option<String>,
) -> Result<DesktopRecordingStorageSettings, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<RecordingSettingsIo>();
        let _guard = state
            .0
            .lock()
            .map_err(|_| "recording settings lock was poisoned".to_owned())?;
        let (default, preference) = paths(&app)?;
        save(&default, &preference, custom_directory.as_deref())
    })
    .await
    .map_err(|e| format!("recording settings worker failed: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "cansim-recording-settings-{}-{nonce}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn default(&self) -> PathBuf {
            self.0.join("data").join("recordings")
        }
        fn preference(&self) -> PathBuf {
            self.0.join("config").join("recording-storage.v1.json")
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_preference_reports_default_without_creating_any_directories() {
        let fixture = Fixture::new();
        let settings = load(&fixture.default(), &fixture.preference()).unwrap();
        assert_eq!(settings.custom_directory, None);
        assert_eq!(
            settings.effective_directory,
            fixture.default().to_str().unwrap()
        );
        assert!(!fixture.preference().exists());
        assert!(!fixture.default().exists());
        let value = serde_json::to_value(settings).unwrap();
        assert!(value.get("defaultDirectory").unwrap().is_string());
        assert!(value.get("customDirectory").unwrap().is_null());
        assert!(value.get("effectiveDirectory").unwrap().is_string());
        assert!(value.get("default_directory").is_none());
    }

    #[test]
    fn custom_directory_persists_and_reset_does_not_move_or_delete_recordings() {
        let fixture = Fixture::new();
        let custom = fixture.0.join("custom recordings");
        fs::create_dir(&custom).unwrap();
        let artifact = custom.join("existing-recording");
        fs::write(&artifact, b"unchanged evidence").unwrap();
        let saved = save(&fixture.default(), &fixture.preference(), custom.to_str()).unwrap();
        assert_eq!(
            load(&fixture.default(), &fixture.preference()).unwrap(),
            saved
        );
        let reset = save(&fixture.default(), &fixture.preference(), None).unwrap();
        assert_eq!(reset.custom_directory, None);
        assert_eq!(
            load(&fixture.default(), &fixture.preference()).unwrap(),
            reset
        );
        assert_eq!(fs::read(&artifact).unwrap(), b"unchanged evidence");
        assert!(!fixture.default().exists());
    }

    #[test]
    fn invalid_override_and_failed_publication_preserve_the_last_saved_preference() {
        let fixture = Fixture::new();
        let original = save(&fixture.default(), &fixture.preference(), None).unwrap();
        let bytes = fs::read(fixture.preference()).unwrap();
        assert!(save(&fixture.default(), &fixture.preference(), Some("relative")).is_err());
        let custom = fixture.0.join("custom");
        assert!(
            save_with_publish(
                &fixture.default(),
                &fixture.preference(),
                custom.to_str(),
                |_, _| { Err(std::io::Error::other("injected publication failure")) }
            )
            .is_err()
        );
        assert_eq!(fs::read(fixture.preference()).unwrap(), bytes);
        assert_eq!(
            load(&fixture.default(), &fixture.preference()).unwrap(),
            original
        );
        assert_eq!(
            fs::read_dir(fixture.preference().parent().unwrap())
                .unwrap()
                .count(),
            1,
            "only the owned staging file may be removed on failure"
        );
    }

    #[test]
    fn malformed_unsupported_and_oversized_files_are_errors_not_default_settings() {
        let fixture = Fixture::new();
        fs::create_dir(fixture.preference().parent().unwrap()).unwrap();
        for bytes in [
            b"broken".to_vec(),
            br#"{"version":2,"customDirectory":null}"#.to_vec(),
            br#"{"version":1,"customDirectory":"relative"}"#.to_vec(),
            vec![b' '; MAX_SETTINGS_BYTES as usize + 1],
        ] {
            fs::write(fixture.preference(), bytes).unwrap();
            assert!(load(&fixture.default(), &fixture.preference()).is_err());
        }
        // Explicit reset may repair a malformed regular preference file.
        save(&fixture.default(), &fixture.preference(), None).unwrap();
        assert!(load(&fixture.default(), &fixture.preference()).is_ok());
    }

    #[test]
    fn escaped_paths_at_the_policy_limit_survive_the_storage_size_bound() {
        let fixture = Fixture::new();
        let prefix = fixture.0.to_str().unwrap();
        let custom = format!(
            "{}{}",
            prefix,
            "\u{1}".repeat(MAX_RECORDING_DIRECTORY_BYTES - prefix.len())
        );
        let saved = save(&fixture.default(), &fixture.preference(), Some(&custom)).unwrap();
        assert_eq!(
            load(&fixture.default(), &fixture.preference()).unwrap(),
            saved
        );
        assert!(!fixture.default().exists());
    }

    #[cfg(unix)]
    #[test]
    fn preference_symlink_is_refused_without_mutating_its_target() {
        let fixture = Fixture::new();
        fs::create_dir(fixture.preference().parent().unwrap()).unwrap();
        let target = fixture.0.join("unrelated");
        fs::write(&target, b"unrelated").unwrap();
        std::os::unix::fs::symlink(&target, fixture.preference()).unwrap();
        assert!(load(&fixture.default(), &fixture.preference()).is_err());
        assert!(save(&fixture.default(), &fixture.preference(), None).is_err());
        assert_eq!(fs::read(target).unwrap(), b"unrelated");
    }
}

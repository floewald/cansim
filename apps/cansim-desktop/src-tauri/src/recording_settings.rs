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
use cansim_physical::recording_size::{RecordingSizePolicy, TraceLimitBehavior};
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
    size_policy: NativeRecordingSizeSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeRecordingSizeSettings {
    #[serde(rename = "maxTraceMiB")]
    max_trace_mib: String,
    #[serde(rename = "maxRunMiB")]
    max_run_mib: String,
    at_trace_limit: LimitBehavior,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum LimitBehavior {
    Stop,
    ContinueLinked,
}
impl NativeRecordingSizeSettings {
    fn policy(&self) -> Result<RecordingSizePolicy, String> {
        fn bytes(value: &str) -> Result<u64, String> {
            if value.is_empty()
                || value.len() > 20
                || value.starts_with('0')
                || !value.bytes().all(|b| b.is_ascii_digit())
            {
                return Err(
                    "recording sizes must be positive whole MiB in canonical decimal".into(),
                );
            }
            value
                .parse::<u64>()
                .ok()
                .and_then(|n| n.checked_mul(1024 * 1024))
                .ok_or("recording size exceeds u64 byte range".into())
        }
        RecordingSizePolicy::new(
            bytes(&self.max_trace_mib)?,
            bytes(&self.max_run_mib)?,
            match self.at_trace_limit {
                LimitBehavior::Stop => TraceLimitBehavior::StopRecording,
                LimitBehavior::ContinueLinked => TraceLimitBehavior::ContinueLinkedTrace,
            },
        )
        .map_err(|e| e.to_string())
    }
    fn from_policy(p: RecordingSizePolicy) -> Self {
        Self {
            max_trace_mib: (p.max_trace_bytes() / (1024 * 1024)).to_string(),
            max_run_mib: (p.max_run_bytes() / (1024 * 1024)).to_string(),
            at_trace_limit: match p.trace_limit_behavior() {
                TraceLimitBehavior::StopRecording => LimitBehavior::Stop,
                TraceLimitBehavior::ContinueLinkedTrace => LimitBehavior::ContinueLinked,
            },
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StoredPreference {
    version: u8,
    custom_directory: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    size_policy: Option<NativeRecordingSizeSettings>,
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
        size_policy: NativeRecordingSizeSettings::from_policy(settings.size_policy()),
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
    let (custom, size) = if regular_preference(preference)? {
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
        let size = match (saved.version, saved.size_policy) {
            (1, None) => None,
            (2, Some(size)) => Some(size.policy()?),
            _ => return Err("unsupported or incomplete recording preference version".to_owned()),
        };
        (saved.custom_directory, size)
    } else {
        (None, None)
    };
    let mut settings =
        RecordingStorageSettings::resolve(default, custom.as_deref()).map_err(|e| e.to_string())?;
    if let Some(size) = size {
        settings = settings.with_size_policy(size);
    }
    // Fail before a capture can create files if this host path cannot cross
    // the current UTF-8 desktop presentation boundary.
    presentation(&settings)?;
    Ok(settings)
}

#[cfg(test)]
fn save(
    default: &Path,
    preference: &Path,
    custom: Option<&str>,
) -> Result<DesktopRecordingStorageSettings, String> {
    save_with_publish(default, preference, custom, |source, destination| {
        fs::rename(source, destination)
    })
}

#[cfg(test)]
fn save_with_publish(
    default: &Path,
    preference: &Path,
    custom: Option<&str>,
    publish: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> Result<DesktopRecordingStorageSettings, String> {
    let defaults = RecordingStorageSettings::resolve(default, custom).map_err(|e| e.to_string())?;
    save_preferences(
        default,
        preference,
        custom,
        NativeRecordingSizeSettings::from_policy(defaults.size_policy()),
        publish,
    )
}

pub(crate) fn save_preferences(
    default: &Path,
    preference: &Path,
    custom: Option<&str>,
    size: NativeRecordingSizeSettings,
    publish: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> Result<DesktopRecordingStorageSettings, String> {
    // Validate everything before touching preferences; directory writability
    // belongs to capture-start preflight, not this path selection operation.
    let settings = RecordingStorageSettings::resolve(default, custom)
        .map_err(|e| e.to_string())?
        .with_size_policy(size.policy()?);
    let snapshot = presentation(&settings)?;
    regular_preference(preference)?;
    let bytes = serde_json::to_vec(&StoredPreference {
        version: 2,
        custom_directory: snapshot.custom_directory.clone(),
        size_policy: Some(snapshot.size_policy.clone()),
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
    size_policy: NativeRecordingSizeSettings,
) -> Result<DesktopRecordingStorageSettings, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<RecordingSettingsIo>();
        let _guard = state
            .0
            .lock()
            .map_err(|_| "recording settings lock was poisoned".to_owned())?;
        let (default, preference) = paths(&app)?;
        save_preferences(
            &default,
            &preference,
            custom_directory.as_deref(),
            size_policy,
            |a, b| fs::rename(a, b),
        )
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
    fn v1_migration_preserves_folder_without_rewriting_then_v2_binds_exact_size_snapshot() {
        let f = Fixture::new();
        fs::create_dir(f.preference().parent().unwrap()).unwrap();
        let old =
            serde_json::to_vec(&serde_json::json!({"version":1,"customDirectory":f.0.join("old")}))
                .unwrap();
        fs::write(f.preference(), &old).unwrap();
        let before = load_policy(&f.default(), &f.preference()).unwrap();
        assert_eq!(before.effective_directory(), f.0.join("old"));
        assert_eq!(
            fs::read(f.preference()).unwrap(),
            old,
            "reading is not migration publication"
        );
        let size = NativeRecordingSizeSettings {
            max_trace_mib: "128".into(),
            max_run_mib: "2048".into(),
            at_trace_limit: LimitBehavior::ContinueLinked,
        };
        save_preferences(
            &f.default(),
            &f.preference(),
            before.custom_directory().unwrap().to_str(),
            size.clone(),
            |a, b| fs::rename(a, b),
        )
        .unwrap();
        let after = load_policy(&f.default(), &f.preference()).unwrap();
        assert_eq!(after.size_policy(), size.policy().unwrap());
        assert_eq!(after.effective_directory(), before.effective_directory());
        assert_ne!(
            after.size_policy(),
            before.size_policy(),
            "old start-bound policy is immutable"
        );
        let json: serde_json::Value =
            serde_json::from_slice(&fs::read(f.preference()).unwrap()).unwrap();
        assert_eq!(json["version"], 2);
        assert_eq!(json["sizePolicy"]["maxTraceMiB"], "128");
        assert_eq!(json["sizePolicy"]["atTraceLimit"], "continueLinked");
    }

    #[test]
    fn invalid_size_precision_and_unknown_behavior_refuse_before_replacing_preferences() {
        let f = Fixture::new();
        save(&f.default(), &f.preference(), None).unwrap();
        let old = fs::read(f.preference()).unwrap();
        for value in [
            "",
            "0",
            "01",
            "1.5",
            " 1",
            "-1",
            "17592186044416",
            "18446744073709551616",
        ] {
            let size = NativeRecordingSizeSettings {
                max_trace_mib: value.into(),
                max_run_mib: "1024".into(),
                at_trace_limit: LimitBehavior::Stop,
            };
            assert!(
                save_preferences(
                    &f.default(),
                    &f.preference(),
                    None,
                    size,
                    |a, b| fs::rename(a, b)
                )
                .is_err()
            );
            assert_eq!(fs::read(f.preference()).unwrap(), old);
        }
        let exact = NativeRecordingSizeSettings {
            max_trace_mib: "17592186044415".into(),
            max_run_mib: "17592186044415".into(),
            at_trace_limit: LimitBehavior::ContinueLinked,
        };
        assert_eq!(
            exact.policy().unwrap().max_trace_bytes(),
            18446744073708503040
        );
        for value in [
            serde_json::json!({"maxTraceMiB":64,"maxRunMiB":"1024","atTraceLimit":"stop"}),
            serde_json::json!({"maxTraceMiB":"64","maxRunMiB":"1024","atTraceLimit":"overwriteOld"}),
        ] {
            assert!(serde_json::from_value::<NativeRecordingSizeSettings>(value).is_err());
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

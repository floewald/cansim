//! Explicit local setup storage, separate from connection ownership and authority.
use crate::hardware_setup::{NativeCanSetup, SetupBinding, SetupSnapshot};
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering},
};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::Manager;

const MAX_FILE_BYTES: u64 = 65_536;

#[derive(Default)]
pub(crate) struct CanSetupStorageIo(Mutex<()>);

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Stored {
    version: u8,
    bindings: Vec<SetupBinding>,
}

fn regular(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_file() => Ok(true),
        Ok(_) => Err("saved CAN setup must be a regular file, not a directory or symlink".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("cannot inspect saved CAN setup: {e}")),
    }
}

fn load(state: &NativeCanSetup, expected: &str, path: &Path) -> Result<SetupSnapshot, String> {
    if !regular(path)? {
        return Err("no saved CAN setup; explicitly save one first".into());
    }
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err("saved CAN setup exceeds 64 KiB".into());
    }
    let stored: Stored =
        serde_json::from_slice(&bytes).map_err(|e| format!("invalid saved CAN setup: {e}"))?;
    if stored.version != 1 {
        return Err("unsupported saved CAN setup version".into());
    }
    // File contents cannot install providers or revive an old selection revision.
    // The entire application policy is checked before one atomic replacement.
    state.replace(expected, stored.bindings)
}

fn store(state: &NativeCanSetup, expected: &str, path: &Path) -> Result<SetupSnapshot, String> {
    store_with_publish(state, expected, path, |from, to| fs::rename(from, to))
}

fn store_with_publish(
    state: &NativeCanSetup,
    expected: &str,
    path: &Path,
    publish: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> Result<SetupSnapshot, String> {
    let snapshot = state.export(expected)?;
    let bytes = serde_json::to_vec(&Stored {
        version: 1,
        bindings: snapshot.bindings.clone(),
    })
    .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err("CAN setup exceeds saved file limit".into());
    }
    regular(path)?;
    let parent = path.parent().ok_or("saved CAN setup has no parent")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let staging = parent.join(format!(
        ".can-bindings-{}-{nonce}-{}.pending",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&staging).map_err(|e| e.to_string())?;
    let result = (|| {
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        publish(&staging, path)
    })();
    if let Err(e) = result {
        // Remove only the staging file this operation created, never the prior save.
        let _ = fs::remove_file(&staging);
        return Err(format!("could not save CAN setup: {e}"));
    }
    // This is the captured revision, not a claim that no other editor changed it
    // during I/O. Future use is still guarded by native revision resolution.
    Ok(snapshot)
}

fn path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(app
        .path()
        .app_config_dir()
        .map_err(|e| e.to_string())?
        .join("can-bindings.v1.json"))
}

#[tauri::command]
pub(crate) async fn store_can_hardware_setup(
    app: tauri::AppHandle,
    expected_revision: String,
) -> Result<SetupSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let io = app.state::<CanSetupStorageIo>();
        let _guard =
            io.0.lock()
                .map_err(|_| "CAN setup storage lock unavailable")?;
        store(
            &app.state::<NativeCanSetup>(),
            &expected_revision,
            &path(&app)?,
        )
    })
    .await
    .map_err(|e| format!("CAN setup storage worker failed: {e}"))?
}

#[tauri::command]
pub(crate) async fn load_can_hardware_setup(
    app: tauri::AppHandle,
    expected_revision: String,
) -> Result<SetupSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let io = app.state::<CanSetupStorageIo>();
        let _guard =
            io.0.lock()
                .map_err(|_| "CAN setup storage lock unavailable")?;
        load(
            &app.state::<NativeCanSetup>(),
            &expected_revision,
            &path(&app)?,
        )
    })
    .await
    .map_err(|e| format!("CAN setup storage worker failed: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(endpoint: &str) -> SetupBinding {
        SetupBinding {
            network: "Bench CAN".into(),
            provider_key: "esp32-guarded-v2".into(),
            endpoint: endpoint.into(),
            channel: 0,
            nominal_bitrate_bps: 500_000,
            data_bitrate_bps: None,
        }
    }

    #[test]
    fn mixed_fd_and_classic_storage_roundtrip_is_lossless_and_invalid_load_is_atomic() {
        let directory = std::env::temp_dir().join(format!(
            "cansim-fd-setup-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("setup.json");
        let state = NativeCanSetup::default();
        state.save("0", row("classic")).unwrap();
        let fd = serde_json::json!({"network":"C5 FD", "providerKey":"esp32-c5-wire3-rx",
            "endpoint":"fake-c5", "channel":0, "nominalBitrateBps":500000,"dataBitrateBps":2000000});
        state
            .save("1", serde_json::from_value(fd).unwrap())
            .unwrap();
        let before = serde_json::to_value(store(&state, "2", &path).unwrap()).unwrap();
        let bytes = fs::read(&path).unwrap();
        let mut stored: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(stored["version"], 1);
        assert!(stored["bindings"][0].get("dataBitrateBps").is_none());
        assert_eq!(stored["bindings"][1]["dataBitrateBps"], 2000000);
        let fresh = NativeCanSetup::default();
        let after = serde_json::to_value(load(&fresh, "0", &path).unwrap()).unwrap();
        assert_eq!(after["bindings"], before["bindings"]);
        stored["bindings"][1]["dataBitrateBps"] = 0.into();
        fs::write(&path, serde_json::to_vec(&stored).unwrap()).unwrap();
        assert!(load(&fresh, "1", &path).is_err());
        assert_eq!(
            serde_json::to_value(fresh.export("1").unwrap()).unwrap(),
            after
        );
        // The previous strict shape refuses FD rather than dropping its data rate.
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        struct LegacyBinding {
            network: String,
            provider_key: String,
            endpoint: String,
            channel: u8,
            nominal_bitrate_bps: u32,
        }
        let legacy =
            serde_json::from_value::<LegacyBinding>(stored["bindings"][0].clone()).unwrap();
        assert_eq!(
            (
                legacy.network.as_str(),
                legacy.provider_key.as_str(),
                legacy.endpoint.as_str(),
                legacy.channel,
                legacy.nominal_bitrate_bps
            ),
            ("Bench CAN", "esp32-guarded-v2", "classic", 0, 500000)
        );
        assert!(serde_json::from_value::<LegacyBinding>(stored["bindings"][1].clone()).is_err());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn explicit_storage_roundtrip_survives_new_native_state_without_connecting() {
        let directory = std::env::temp_dir().join(format!(
            "cansim-saved-setup-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("can-bindings.v1.json");
        let original = NativeCanSetup::default();
        original.save("0", row("fake-endpoint")).unwrap();
        assert!(store(&original, "0", &path).is_err());
        assert!(!path.exists(), "stale save must not create a file");
        store(&original, "1", &path).unwrap();
        let saved_bytes = fs::read(&path).unwrap();
        let restarted = NativeCanSetup::default();
        assert!(
            restarted.export("0").unwrap().bindings.is_empty(),
            "new process does not auto-load"
        );
        let loaded = load(&restarted, "0", &path).unwrap();
        assert_eq!(
            serde_json::to_value(&loaded).unwrap(),
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../tests/fixtures/can-hardware-setup.json"
            ))
            .unwrap()
        );
        original.save("1", row("later-target")).unwrap();
        assert!(
            store_with_publish(&original, "2", &path, |_, _| Err(std::io::Error::other(
                "publication failed"
            )))
            .is_err()
        );
        assert_eq!(fs::read(&path).unwrap(), saved_bytes);
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        assert!(
            load(&restarted, "0", &path).is_err(),
            "stale load preserves current state"
        );
        assert_eq!(
            restarted.resolve("1", "Bench CAN").unwrap().endpoint(),
            "fake-endpoint"
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn invalid_saved_files_preserve_all_current_bindings_and_revision() {
        let directory = std::env::temp_dir().join(format!(
            "cansim-invalid-setup-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("can-bindings.v1.json");
        let state = NativeCanSetup::default();
        state.save("0", row("original")).unwrap();
        let before = serde_json::to_value(state.export("1").unwrap()).unwrap();
        assert!(load(&state, "1", &path).is_err());
        let valid_row = serde_json::to_value(row("loaded")).unwrap();
        let encoded = |value| serde_json::to_vec(&value).unwrap();
        let mut unsupported = valid_row.clone();
        unsupported["providerKey"] = "vector".into();
        for bytes in [
            b"broken".to_vec(),
            encoded(serde_json::json!({"version":2,"bindings":[]})),
            encoded(serde_json::json!({"version":1,"bindings":[],"revision":"0"})),
            encoded(serde_json::json!({"version":1,"bindings":[valid_row.clone(),unsupported]})),
            encoded(
                serde_json::json!({"version":1,"bindings":[valid_row.clone(),valid_row.clone()]}),
            ),
            encoded(serde_json::json!({"version":1,"bindings":vec![valid_row;17]})),
            vec![b' '; MAX_FILE_BYTES as usize + 1],
        ] {
            fs::write(&path, bytes).unwrap();
            assert!(load(&state, "1", &path).is_err());
            assert_eq!(
                serde_json::to_value(state.export("1").unwrap()).unwrap(),
                before
            );
        }
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(load(&state, "1", &path).is_err());
        assert!(store(&state, "1", &path).is_err());
        fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn symlink_target_is_not_loaded_or_overwritten() {
        let directory = std::env::temp_dir().join(format!(
            "cansim-symlink-setup-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        let target = directory.join("other");
        let path = directory.join("can-bindings.v1.json");
        fs::write(&target, b"unrelated").unwrap();
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let state = NativeCanSetup::default();
        assert!(store(&state, "0", &path).is_err());
        assert!(load(&state, "0", &path).is_err());
        assert_eq!(fs::read(target).unwrap(), b"unrelated");
        fs::remove_dir_all(directory).unwrap();
    }
}

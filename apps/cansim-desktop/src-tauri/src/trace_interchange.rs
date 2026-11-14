use base64::{Engine, engine::general_purpose::STANDARD};
use std::{
    io::Write,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum TraceFormat {
    Asc,
    Blf,
}
impl TraceFormat {
    fn extension(self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Blf => "blf",
        }
    }
}
fn inspect(format: TraceFormat, source: &str) -> Result<serde_json::Value, String> {
    match format {
        TraceFormat::Asc => cansim_automation::inspect_asc_json(source),
        TraceFormat::Blf => cansim_automation::inspect_blf_json(source),
    }
}
struct PreparedExport {
    bytes: Vec<u8>,
    digest: String,
    format: TraceFormat,
}
fn prepare_export(
    format: TraceFormat,
    source: &str,
    expected: &str,
    accept: bool,
) -> Result<PreparedExport, String> {
    // Reparse the immutable input through the same owner used by MCP; frontend output is not trusted.
    let value = match format {
        TraceFormat::Asc => cansim_automation::export_asc_json(source, accept)?,
        TraceFormat::Blf => cansim_automation::export_blf_json(source, accept)?,
    };
    let digest = value["source_digest"]
        .as_str()
        .ok_or("export has no source identity")?;
    if digest != expected {
        return Err("Export source differs from inspected source".into());
    }
    let bytes = match format {
        TraceFormat::Asc => value["document"]
            .as_str()
            .ok_or("missing exported text")?
            .as_bytes()
            .to_vec(),
        TraceFormat::Blf => STANDARD
            .decode(
                value["data_base64"]
                    .as_str()
                    .ok_or("missing exported bytes")?,
            )
            .map_err(|e| e.to_string())?,
    };
    Ok(PreparedExport {
        bytes,
        digest: digest.to_owned(),
        format,
    })
}
fn publish(
    prepared: PreparedExport,
    destination: Option<PathBuf>,
) -> Result<serde_json::Value, String> {
    let Some(path) = destination else {
        return Ok(serde_json::json!({"outcome":"cancelled","source_digest":prepared.digest}));
    };
    if !path.is_absolute()
        || path.extension().and_then(|s| s.to_str()) != Some(prepared.format.extension())
    {
        return Err(format!(
            "Choose a new absolute .{} file path",
            prepared.format.extension()
        ));
    }
    let parent = path.parent().ok_or("destination has no parent")?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|e| format!("Could not prepare export: {e}"))?;
    temporary
        .write_all(&prepared.bytes)
        .and_then(|()| temporary.as_file().sync_all())
        .map_err(|e| format!("Could not write export; destination unchanged: {e}"))?;
    // No exists-then-write race: even symlinks and a file created during the dialog refuse.
    temporary.persist_noclobber(&path).map_err(|e| {
        format!("Could not publish new export; existing files were not replaced: {e}")
    })?;
    Ok(
        serde_json::json!({"outcome":"saved","source_digest":prepared.digest,"path":path,"bytes":prepared.bytes.len()}),
    )
}
static SAVING: AtomicBool = AtomicBool::new(false);
struct SaveGuard;
impl Drop for SaveGuard {
    fn drop(&mut self) {
        SAVING.store(false, Ordering::Release);
    }
}

#[tauri::command]
pub(crate) async fn save_trace_export(
    window: tauri::WebviewWindow,
    format: TraceFormat,
    source: String,
    expected_digest: String,
    accept_metadata_loss: bool,
) -> Result<serde_json::Value, String> {
    if SAVING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return Err("Another trace Save dialog is already open".into());
    }
    let _guard = SaveGuard;
    let prepared = tauri::async_runtime::spawn_blocking(move || {
        prepare_export(format, &source, &expected_digest, accept_metadata_loss)
    })
    .await
    .map_err(|e| e.to_string())??;
    let selected = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_title("Save a new frames-only trace — existing files cannot be replaced")
        .set_file_name(format!("frames-export.{}", format.extension()))
        .add_filter("CAN trace", &[format.extension()])
        .save_file()
        .await;
    tauri::async_runtime::spawn_blocking(move || {
        publish(prepared, selected.map(|f| f.path().to_path_buf()))
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub(crate) async fn inspect_blf_trace(source: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || inspect(TraceFormat::Blf, &source))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
pub(crate) async fn export_blf_trace(
    source: String,
    accept_metadata_loss: bool,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        cansim_automation::export_blf_json(&source, accept_metadata_loss)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub(crate) async fn inspect_asc_trace(source: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || inspect(TraceFormat::Asc, &source))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
pub(crate) async fn export_asc_trace(
    source: String,
    accept_metadata_loss: bool,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        cansim_automation::export_asc_json(&source, accept_metadata_loss)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[cfg(test)]
mod tests {
    #[test]
    fn native_projection_matches_frontend_owned_fixture() {
        let source =
            include_str!("../../../../crates/cansim-trace-asc/tests/fixtures/python-can-4.6.1.asc");
        let actual = cansim_automation::inspect_asc_json(source).unwrap();
        let expected: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/fixtures/asc-inspection.json")).unwrap();
        assert_eq!(actual, expected);
        assert!(cansim_automation::export_asc_json(source, false).is_err());
    }
}

#[cfg(test)]
mod file_tests {
    use super::*;
    use base64::{Engine, engine::general_purpose::STANDARD};
    #[test]
    fn shared_export_is_reopened_and_never_replaces_existing_evidence() {
        let root = tempfile::tempdir().unwrap();
        let sources = [
            (
                TraceFormat::Asc,
                include_str!(
                    "../../../../crates/cansim-trace-asc/tests/fixtures/python-can-4.6.1.asc"
                )
                .to_owned(),
            ),
            (
                TraceFormat::Blf,
                STANDARD.encode(include_bytes!(
                    "../../../../crates/cansim-trace-blf/tests/fixtures/mixed-zlib.blf"
                )),
            ),
        ];
        for (format, source) in sources {
            let report = inspect(format, &source).unwrap();
            let digest = report["source_digest"].as_str().unwrap();
            assert!(prepare_export(format, &source, "wrong", true).is_err());
            assert!(prepare_export(format, &source, digest, false).is_err());
            let cancel =
                publish(prepare_export(format, &source, digest, true).unwrap(), None).unwrap();
            assert_eq!(cancel["outcome"], "cancelled");
            assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
            let path = root.path().join(format!("new.{}", format.extension()));
            let saved = publish(
                prepare_export(format, &source, digest, true).unwrap(),
                Some(path.clone()),
            )
            .unwrap();
            assert_eq!(saved["outcome"], "saved");
            let bytes = std::fs::read(&path).unwrap();
            let reopen = match format {
                TraceFormat::Asc => String::from_utf8(bytes.clone()).unwrap(),
                TraceFormat::Blf => STANDARD.encode(&bytes),
            };
            let reopened = inspect(format, &reopen).unwrap();
            let semantic = |value: &serde_json::Value| {
                value["frames"].as_array().unwrap().iter().map(|f|
                    serde_json::json!({"at_ns":f["at_ns"],"channel":f["channel"],"direction":f["direction"],"frame":f["frame"]})
                ).collect::<Vec<_>>()
            };
            assert_eq!(semantic(&reopened), semantic(&report));
            // Persisting again cannot truncate or replace even a complete existing export.
            assert!(
                publish(
                    prepare_export(format, &source, digest, true).unwrap(),
                    Some(path.clone())
                )
                .is_err()
            );
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
            std::fs::remove_file(path).unwrap();
            assert_eq!(
                std::fs::read_dir(root.path()).unwrap().count(),
                0,
                "temporary files cleaned on failed publication"
            );
        }
    }
    #[test]
    fn binary_native_projection_matches_frontend_fixture() {
        let source = STANDARD.encode(include_bytes!(
            "../../../../crates/cansim-trace-blf/tests/fixtures/mixed-zlib.blf"
        ));
        let actual = inspect(TraceFormat::Blf, &source).unwrap();
        let expected: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/fixtures/blf-inspection.json")).unwrap();
        assert_eq!(actual, expected);
    }
    #[cfg(unix)]
    #[test]
    fn existing_symlink_and_invalid_parent_cannot_publish() {
        let root = tempfile::tempdir().unwrap();
        let original = root.path().join("original.asc");
        std::fs::write(&original, b"original").unwrap();
        let link = root.path().join("link.asc");
        std::os::unix::fs::symlink(&original, &link).unwrap();
        let source =
            include_str!("../../../../crates/cansim-trace-asc/tests/fixtures/python-can-4.6.1.asc");
        let report = inspect(TraceFormat::Asc, source).unwrap();
        let digest = report["source_digest"].as_str().unwrap();
        for destination in [
            link,
            root.path().join("missing/new.asc"),
            root.path().join("bad.blf"),
        ] {
            assert!(
                publish(
                    prepare_export(TraceFormat::Asc, source, digest, true).unwrap(),
                    Some(destination)
                )
                .is_err()
            );
        }
        assert_eq!(std::fs::read(original).unwrap(), b"original");
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 2);
    }
}

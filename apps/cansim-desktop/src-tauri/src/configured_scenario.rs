//! Native presentation/file-picker adapter; shared validation and execution stay below UI.
use cansim_workspace_local::{MAX_SCENARIO_BYTES, run_scenario_json, validate_scenario_json};
use serde_json::Value;
use std::{
    io::{Read, Write},
    path::Path,
};
#[tauri::command]
pub(crate) async fn run_configured_scenario(document: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || run_scenario_json(&document))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
pub(crate) fn validate_configured_scenario(document: String) -> Result<Value, String> {
    validate_scenario_json(&document)
}
fn read(path: &Path) -> Result<String, String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(MAX_SCENARIO_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let text = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    validate_scenario_json(&text)?;
    Ok(text)
}
fn save(path: &Path, document: &str) -> Result<(), String> {
    validate_scenario_json(document)?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    file.write_all(document.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub(crate) async fn open_configured_scenario() -> Result<Option<String>, String> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .add_filter("Scenario JSON", &["json"])
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    let path = file.path().to_owned();
    tauri::async_runtime::spawn_blocking(move || read(&path).map(Some))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
pub(crate) async fn save_configured_scenario(document: String) -> Result<bool, String> {
    validate_scenario_json(&document)?;
    let Some(file) = rfd::AsyncFileDialog::new()
        .add_filter("Scenario JSON", &["json"])
        .set_file_name("scenario.json")
        .save_file()
        .await
    else {
        return Ok(false);
    };
    let path = file.path().to_owned();
    tauri::async_runtime::spawn_blocking(move || save(&path, &document).map(|()| true))
        .await
        .map_err(|e| e.to_string())?
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_file_roundtrip_never_overwrites_and_uses_shared_verdict() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("scenario.json");
        let text = include_str!("../../../../examples/scenarios/missing-door.scenario.json");
        save(&path, text).unwrap();
        assert!(save(&path, text).is_err());
        assert_eq!(read(&path).unwrap(), text);
        assert_eq!(
            run_scenario_json(&read(&path).unwrap()).unwrap()["verdict"],
            "fail"
        );
        std::fs::write(&path, b"bad").unwrap();
        assert!(read(&path).is_err());
    }
}

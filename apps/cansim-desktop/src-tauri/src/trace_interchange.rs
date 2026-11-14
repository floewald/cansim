#[tauri::command]
pub(crate) async fn inspect_asc_trace(source: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || cansim_automation::inspect_asc_json(&source))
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

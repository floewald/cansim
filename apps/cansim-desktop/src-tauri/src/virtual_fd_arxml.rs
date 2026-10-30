//! Bounded isolated software demonstration; does not use the active owner.
fn run() -> Result<serde_json::Value, String> {
    let report = cansim_application::virtual_fd_arxml_demo()?;
    Ok(cansim_automation::virtual_fd_arxml_report_json(&report))
}

#[tauri::command]
pub(crate) async fn run_virtual_fd_arxml_demo() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(run)
        .await
        .map_err(|error| error.to_string())?
}

#[cfg(test)]
mod tests {
    #[test]
    fn native_fd_demo_matches_frontend_fixture() {
        let actual = super::run().unwrap();
        let expected: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/virtual-fd-arxml-demo.json"
        ))
        .unwrap();
        assert_eq!(actual, expected);
        assert_eq!(actual["frame"]["data"].as_array().unwrap().len(), 16);
        assert_eq!(actual["decode"]["samples"][0]["raw_value"], "677");
        assert_eq!(
            actual["decode"]["samples"][0]["physical_value"]["display"],
            "67.7"
        );
    }
}

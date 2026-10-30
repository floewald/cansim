//! Bounded isolated software example; never uses the active workspace owner.
fn run() -> Result<serde_json::Value, String> {
    let report = cansim_application::virtual_can_lin_demo()?;
    Ok(cansim_automation::virtual_can_lin_report_json(&report))
}

#[tauri::command]
pub(crate) async fn run_virtual_can_lin_demo() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(run)
        .await
        .map_err(|error| error.to_string())?
}

#[cfg(test)]
mod tests {
    #[test]
    fn mixed_timeline_native_output_is_frontend_fixture() {
        let actual = super::run().unwrap();
        let expected: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/virtual-can-lin-demo.json"
        ))
        .unwrap();
        assert_eq!(actual, expected);
        assert_eq!(actual["virtual_time_ns"], "50000000");
        let events = actual["events"].as_array().unwrap();
        assert!(events.iter().any(|event| event["protocol"] == "can"));
        assert!(
            events
                .iter()
                .any(|event| event["protocol"] == "lin" && event["kind"] == "header")
        );
        assert!(
            events
                .iter()
                .any(|event| event["protocol"] == "lin" && event["kind"] == "response")
        );
    }
}

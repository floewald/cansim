//! One isolated application run; the active workspace is not replaced.
fn run(model: &str, case: &str) -> Result<serde_json::Value, String> {
    cansim_application::run_local_ticket_named(model, case)
        .map(|report| cansim_automation::local_ticket_report_json(&report))
}
#[tauri::command]
pub(crate) async fn run_local_ticket(
    model: String,
    case: String,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || run(&model, &case))
        .await
        .map_err(|e| e.to_string())?
}
#[cfg(test)]
mod tests {
    #[test]
    fn native_ticket_matches_frontend_fixture_and_rejects_unknown_profile() {
        let expected: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/fixtures/local-ticket.json")).unwrap();
        assert_eq!(super::run("faulty", "missing").unwrap(), expected);
        assert!(super::run("arbitrary", "missing").is_err());
        assert!(super::run("corrected", "unknown").is_err());
    }
}

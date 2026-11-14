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

fn compare(baseline: &str, candidate: &str, cases: &[String]) -> Result<serde_json::Value, String> {
    let cases: Vec<_> = cases.iter().map(String::as_str).collect();
    cansim_application::compare_local_ticket_named(baseline, candidate, &cases)
        .map(|report| cansim_automation::local_ticket_batch_json(&report))
}
#[tauri::command]
pub(crate) async fn compare_local_ticket(
    baseline: String,
    candidate: String,
    cases: Vec<String>,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || compare(&baseline, &candidate, &cases))
        .await
        .map_err(|e| e.to_string())?
}
#[cfg(test)]
#[test]
fn native_comparison_matches_producer_fixture() {
    let expected: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/fixtures/local-ticket-batch.json")).unwrap();
    let cases: Vec<_> = [
        "missing",
        "at_deadline",
        "wrong_bus",
        "extended_id",
        "wrong_form",
        "wrong_length",
        "evidence_gap",
    ]
    .iter()
    .map(|v| v.to_string())
    .collect();
    assert_eq!(compare("faulty", "corrected", &cases).unwrap(), expected);
    assert!(compare("faulty", "corrected", &[]).is_err());
}

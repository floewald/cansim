//! Offline adapter only. No site credentials, transport or publication command.
#[tauri::command]
pub(crate) fn jira_ticket_example() -> String {
    cansim_automation::jira_owned_example().into()
}
#[tauri::command]
pub(crate) async fn prepare_jira_ticket(
    site_label: String,
    issue_key: String,
    acceptance_field: Option<String>,
    document: String,
    result_text: Option<String>,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        cansim_automation::jira_ticket_prepare(
            &site_label,
            &issue_key,
            acceptance_field.as_deref(),
            &document,
            result_text.as_deref(),
        )
    })
    .await
    .map_err(|e| e.to_string())?
}
#[cfg(test)]
#[test]
fn offline_ticket_native_producer_matches_ui_fixture() {
    let result = cansim_automation::jira_ticket_prepare(
        "fixture",
        "DEMO-1",
        Some("customfield_10001"),
        &jira_ticket_example(),
        Some("LOCAL-001: inconclusive; synthetic evidence only."),
    )
    .unwrap();
    let expected: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/fixtures/jira-ticket.json")).unwrap();
    assert_eq!(result, expected);
}

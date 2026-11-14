//! Offline owned Jira-response example; never creates a network transport.
fn main() -> Result<(), String> {
    let result = cansim_automation::jira_ticket_prepare(
        "fixture",
        "DEMO-1",
        Some("customfield_10001"),
        cansim_automation::jira_owned_example(),
        Some("LOCAL-001: inconclusive; synthetic evidence only."),
    )?;
    println!(
        "{}",
        serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?
    );
    Ok(())
}

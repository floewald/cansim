//! Shared offline ticket preparation: no configured transport or publication.
use serde_json::{Value, json};
pub fn jira_ticket_prepare(
    site: &str,
    key: &str,
    acceptance_field: Option<&str>,
    document: &str,
    result_text: Option<&str>,
) -> Result<Value, String> {
    // The common UI/MCP envelope duplicates structured and text results. Keep
    // inline input smaller than the adapter limit to bound that whole reply.
    if document.len() > 16384 {
        return Err("inline ticket response exceeds 16384 UTF-8 bytes".into());
    }
    let snapshot = cansim_ticket_jira::import_issue(site, key, acceptance_field, document)
        .map_err(|e| e.to_string())?;
    let draft = result_text
        .map(|text| cansim_application::TicketPublication::prepare(snapshot.clone(), text))
        .transpose()
        .map_err(|e| e.to_string())?;
    Ok(
        json!({"api_version":1,"profile":"jira-cloud-v3-offline","source_kind":"untrusted_external_ticket",
        "live_verified":false,"publication_available":false,
        "ticket":{"site_label":snapshot.site_id,"issue_id":snapshot.issue_id,"key":snapshot.key,"updated":snapshot.updated,"summary":snapshot.summary,
            "description":serde_json::from_str::<Value>(&snapshot.description_json).map_err(|e|e.to_string())?,
            "acceptance_field":snapshot.acceptance_field,"acceptance":snapshot.acceptance_json.as_ref().map(|v|serde_json::from_str::<Value>(v)).transpose().map_err(|e|e.to_string())?,
            "source_digest":snapshot.source_digest,"original_response":snapshot.original_json},
        "draft":draft.map(|draft|json!({"state":"prepared","authorship":"caller_supplied_not_a_verified_test_verdict","text":draft.text(),
            "request_body":serde_json::from_str::<Value>(&cansim_ticket_jira::comment_body(draft.text())).expect("owned JSON encoder"),
            "expected_source_digest":draft.snapshot().source_digest,"expected_updated":draft.snapshot().updated}))}),
    )
}
pub fn jira_owned_example() -> &'static str {
    include_str!("../../../examples/tickets/jira-cloud-issue.json")
}

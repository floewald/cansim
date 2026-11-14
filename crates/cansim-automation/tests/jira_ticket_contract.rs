use cansim_application::SharedVirtualWorkspace;
use cansim_automation::{DesktopBridge, DesktopClient, jira_owned_example, jira_ticket_prepare};
use serde_json::{Value, json, value::RawValue};
use std::sync::{Arc, Mutex};
fn raw(v: Value) -> Box<RawValue> {
    RawValue::from_string(v.to_string()).unwrap()
}
#[test]
fn readonly_bridge_prepares_inert_ticket_and_exact_draft_without_workspace_or_network() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let request = raw(
        json!({"site_label":"fixture","issue_key":"DEMO-1","document":jira_owned_example(),"acceptance_field":"customfield_10001","result_text":"LOCAL-001: inconclusive; synthetic evidence only."}),
    );
    let response = client
        .call_tool("cansim_jira_ticket_prepare", &request)
        .unwrap();
    assert_eq!(response["isError"], false);
    assert_eq!(
        response["structuredContent"],
        jira_ticket_prepare(
            "fixture",
            "DEMO-1",
            Some("customfield_10001"),
            jira_owned_example(),
            Some("LOCAL-001: inconclusive; synthetic evidence only.")
        )
        .unwrap()
    );
    assert_eq!(
        response["structuredContent"]["publication_available"],
        false
    );
    assert_eq!(response["structuredContent"]["draft"]["state"], "prepared");
    assert_eq!(
        serde_json::from_str::<Value>(response["content"][0]["text"].as_str().unwrap()).unwrap(),
        response["structuredContent"]
    );
    assert!(serde_json::to_vec(&response).unwrap().len() < 262144);
    assert!(
        client
            .call_tool("cansim_jira_publish", &raw(json!({})))
            .is_err()
    );
    assert!(client.call_tool("cansim_jira_ticket_prepare",&raw(json!({"site_label":"fixture","issue_key":"DEMO-1","document":jira_owned_example(),"publish":true}))).is_err());
    let bad=client.call_tool("cansim_jira_ticket_prepare",&raw(json!({"site_label":"fixture","issue_key":"DEMO-2","document":jira_owned_example()}))).unwrap();
    assert_eq!(bad["isError"], true);
    assert!(owner.lock().unwrap().current().is_err());
    bridge.close().unwrap();
    assert!(
        client
            .call_tool("cansim_jira_ticket_prepare", &request)
            .is_err()
    );
}
#[test]
fn escaped_maximum_inline_content_stays_bounded_and_cannot_become_execution() {
    let mut issue: Value = serde_json::from_str(jira_owned_example()).unwrap();
    issue["fields"]["description"]["content"][0]["content"][0]["text"] =
        json!("\\\"\n".repeat(2400));
    let source = issue.to_string();
    assert!(source.len() <= 16384);
    let response = jira_ticket_prepare(
        "fixture",
        "DEMO-1",
        None,
        &source,
        Some(&"\\\"".repeat(2048)),
    )
    .unwrap();
    let wrapper = json!({"structuredContent":response,"content":[{"type":"text","text":response.to_string()}],"isError":false});
    assert!(serde_json::to_vec(&wrapper).unwrap().len() < 262144);
    assert!(jira_ticket_prepare("fixture", "DEMO-1", None, &" ".repeat(16385), None).is_err());
}

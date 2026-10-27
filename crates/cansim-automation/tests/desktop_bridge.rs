use cansim_application::SharedVirtualWorkspace;
use cansim_automation::{DesktopBridge, DesktopClient};
use serde_json::{json, value::RawValue};
use std::sync::{Arc, Mutex};

fn raw(value: serde_json::Value) -> Box<RawValue> {
    RawValue::from_string(value.to_string()).unwrap()
}

#[test]
fn authenticated_readonly_revocation_and_desktop_lifetime() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    assert!(DesktopClient::connect(&bridge.endpoint(), &"0".repeat(64)).is_err());
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    assert!(!client.info().allow_control);
    assert_eq!(
        client.info().instance_id,
        owner.lock().unwrap().instance_id()
    );
    let inspected = client
        .call_tool("cansim_session_inspect", &raw(json!({})))
        .unwrap();
    assert_eq!(inspected["structuredContent"]["revision"], "0");
    assert!(
        client
            .call_tool("cansim_virtual_start", &raw(json!({})))
            .is_err()
    );
    assert_eq!(owner.lock().unwrap().revision(), 0);
    bridge.close().unwrap();
    assert!(
        client
            .call_tool("cansim_session_inspect", &raw(json!({})))
            .is_err()
    );
    assert_eq!(owner.lock().unwrap().revision(), 0);
}

#[test]
fn same_owner_bidirectional_control_and_replacement_cas() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let definition = cansim_workspace_local::parse_motor_workspace_json(include_bytes!(
        "../../../examples/motor-workspace/bench.workspace.json"
    ))
    .unwrap();
    let opened = owner.lock().unwrap().open(definition, Some(0)).unwrap();
    let inspected = client
        .call_tool("cansim_session_inspect", &raw(json!({})))
        .unwrap();
    let snapshot = &inspected["structuredContent"];
    assert_eq!(snapshot["revision"], "1");
    let token = snapshot["session_token"].as_str().unwrap();
    let started = client
        .call_tool(
            "cansim_virtual_start",
            &raw(json!({"session_token":token,"expected_revision":"1"})),
        )
        .unwrap();
    assert_eq!(started["isError"], false);
    assert_eq!(owner.lock().unwrap().current().unwrap().revision, 2);
    let stale = client
        .call_tool(
            "cansim_virtual_stop",
            &raw(json!({"session_token":token,"expected_revision":"1"})),
        )
        .unwrap();
    assert_eq!(stale["isError"], true);
    assert_eq!(owner.lock().unwrap().revision(), 2);
    drop(client);
    assert_eq!(owner.lock().unwrap().get(opened.token).unwrap().revision, 2);
    bridge.close().unwrap();
    assert_eq!(owner.lock().unwrap().revision(), 2);
}

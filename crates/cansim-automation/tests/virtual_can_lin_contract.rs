use cansim_application::{SharedVirtualWorkspace, VirtualAutomationOperation};
use cansim_automation::{DesktopBridge, DesktopClient, McpServer};
use serde_json::{Value, json, value::RawValue};
use std::sync::{Arc, Mutex};

fn args(value: Value) -> Box<RawValue> {
    RawValue::from_string(value.to_string()).unwrap()
}

#[test]
fn shared_mcp_requires_virtual_control_and_returns_same_ordered_typed_evidence() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let workspace = cansim_workspace_local::parse_motor_workspace_json(include_bytes!(
        "../../../examples/motor-workspace/bench.workspace.json"
    ))
    .unwrap();
    let ready = owner.lock().unwrap().open(workspace, Some(0)).unwrap();
    let before = owner
        .lock()
        .unwrap()
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    let mut bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut reader = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    assert!(
        reader
            .call_tool("cansim_virtual_can_lin_demo", &args(json!({})))
            .is_err()
    );
    assert_eq!(owner.lock().unwrap().current().unwrap(), before);
    bridge.close().unwrap();

    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let expected = cansim_automation::virtual_can_lin_report_json(
        &cansim_application::virtual_can_lin_demo().unwrap(),
    );
    let reply = client
        .call_tool("cansim_virtual_can_lin_demo", &args(json!({})))
        .unwrap();
    assert_eq!(reply["isError"], false, "{reply}");
    assert_eq!(reply["structuredContent"], expected);
    assert_eq!(
        serde_json::from_str::<Value>(reply["content"][0]["text"].as_str().unwrap()).unwrap(),
        expected
    );
    let events = expected["events"].as_array().unwrap();
    assert_eq!(events.len(), 16);
    assert_eq!(
        (
            events[0]["protocol"].as_str(),
            events[0]["sequence"].as_str(),
            events[0]["dispatch_order"].as_str()
        ),
        (Some("can"), Some("3"), None)
    );
    assert_eq!(events[1]["protocol"], "can");
    assert_eq!(events[1]["sequence"], "7");
    assert_eq!(events[1]["dispatch_order"], "3");
    assert_eq!(events[1]["frame"]["identifier"], 0x101);
    assert_eq!(events[2]["protocol"], "lin");
    assert_eq!(events[2]["kind"], "header");
    assert_eq!(events[2]["sequence"], "1");
    assert_eq!(events[2]["protected_identifier"], 0x50);
    assert_eq!(events[3]["kind"], "response");
    assert_eq!(events[3]["header_sequence"], "1");
    assert_eq!(events[3]["checksum"], 0x96);
    assert_eq!(events[2]["dispatch_order"], events[3]["dispatch_order"]);
    assert!(
        serde_json::to_vec(&json!({"kind":"Ok","value":reply}))
            .unwrap()
            .len()
            + 1
            < 262_144
    );
    assert!(
        client
            .call_tool(
                "cansim_virtual_can_lin_demo",
                &args(json!({"path":"/tmp/example"}))
            )
            .is_err()
    );
    let mut mcp = McpServer::attach(&bridge.endpoint(), bridge.token(), true).unwrap();
    let call = |server: &mut McpServer, value: Value| {
        server.handle_line(&serde_json::to_vec(&value).unwrap())
    };
    call(&mut mcp,json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"mixed","version":"1"}}})).unwrap();
    call(
        &mut mcp,
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    );
    let result=call(&mut mcp,json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_virtual_can_lin_demo","arguments":{}}})).unwrap();
    assert_eq!(result["result"], reply);
    assert_eq!(owner.lock().unwrap().current().unwrap(), before);
    bridge.close().unwrap();
    assert!(
        client
            .call_tool("cansim_virtual_can_lin_demo", &args(json!({})))
            .is_err()
    );
    assert_eq!(owner.lock().unwrap().current().unwrap(), before);
}

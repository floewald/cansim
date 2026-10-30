use cansim_application::{SharedVirtualWorkspace, VirtualAutomationOperation};
use cansim_automation::{DesktopBridge, DesktopClient, McpServer};
use serde_json::{Value, json, value::RawValue};
use std::sync::{Arc, Mutex};

const DOCUMENT: &str = include_str!("../../../examples/virtual-project/two-motor-project.json");
fn raw(value: Value) -> Box<RawValue> {
    RawValue::from_string(value.to_string()).unwrap()
}

#[test]
fn real_bridge_enforces_permission_and_returns_same_frozen_application_report() {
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
    let mut reader_bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut reader =
        DesktopClient::connect(&reader_bridge.endpoint(), reader_bridge.token()).unwrap();
    let validated = reader
        .call_tool(
            "cansim_virtual_motor_project_validate",
            &raw(json!({"document":DOCUMENT})),
        )
        .unwrap();
    assert_eq!(validated["isError"], false, "{validated}");
    assert_eq!(validated["structuredContent"]["binding_count"], 2);
    assert!(
        reader
            .call_tool(
                "cansim_virtual_motor_project_run",
                &raw(json!({"document":DOCUMENT}))
            )
            .is_err()
    );
    assert_eq!(owner.lock().unwrap().current().unwrap(), before);
    reader_bridge.close().unwrap();
    assert!(
        reader
            .call_tool(
                "cansim_virtual_motor_project_validate",
                &raw(json!({"document":DOCUMENT}))
            )
            .is_err()
    );

    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let expected = cansim_workspace_local::parse_virtual_motor_project_json(DOCUMENT.as_bytes())
        .unwrap()
        .start()
        .unwrap()
        .run()
        .unwrap();
    let response = client
        .call_tool(
            "cansim_virtual_motor_project_run",
            &raw(json!({"document":DOCUMENT})),
        )
        .unwrap();
    assert_eq!(response["isError"], false, "{response}");
    assert_eq!(
        response["structuredContent"],
        cansim_automation::virtual_motor_project_report_json(&expected)
    );
    assert_eq!(
        response["structuredContent"]["bindings"][0]["target_ticks"],
        600
    );
    assert_eq!(
        response["structuredContent"]["motors"][0]["position_ticks"],
        10
    );
    assert_eq!(
        response["structuredContent"]["motors"][1]["position_ticks"],
        0
    );
    assert_eq!(owner.lock().unwrap().current().unwrap(), before);
    let invalid = DOCUMENT.replace("\"target_ticks\": 600", "\"target_ticks\": 1001");
    let refusal = client
        .call_tool(
            "cansim_virtual_motor_project_run",
            &raw(json!({"document":invalid})),
        )
        .unwrap();
    assert_eq!(refusal["isError"], true);
    let duplicate = DOCUMENT.replace(
        "\"project_id\": \"two_motor_demo\"",
        "\"project_id\": \"two_motor_demo\", \"project_id\": \"other\"",
    );
    assert_ne!(duplicate, DOCUMENT);
    assert_eq!(
        client
            .call_tool(
                "cansim_virtual_motor_project_validate",
                &raw(json!({"document":duplicate}))
            )
            .unwrap()["isError"],
        true
    );
    assert!(
        client
            .call_tool(
                "cansim_virtual_motor_project_validate",
                &raw(json!({"path":"/tmp/example.json"}))
            )
            .is_err()
    );
    let mut swapped: Value = serde_json::from_str(DOCUMENT).unwrap();
    swapped["bindings"][0]["target_ticks"] = json!(0);
    swapped["bindings"][1]["target_ticks"] = json!(600);
    let swapped = client
        .call_tool(
            "cansim_virtual_motor_project_run",
            &raw(json!({"document":swapped.to_string()})),
        )
        .unwrap();
    assert_eq!(
        (
            swapped["structuredContent"]["motors"][0]["position_ticks"].as_u64(),
            swapped["structuredContent"]["motors"][1]["position_ticks"].as_u64()
        ),
        (Some(0), Some(10))
    );
    assert_eq!(owner.lock().unwrap().current().unwrap(), before);
    let mut mcp = McpServer::attach(&bridge.endpoint(), bridge.token(), true).unwrap();
    let call =
        |server: &mut McpServer, v: Value| server.handle_line(&serde_json::to_vec(&v).unwrap());
    call(&mut mcp, json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"project","version":"1"}}})).unwrap();
    call(
        &mut mcp,
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    );
    let through_mcp = call(&mut mcp, json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_virtual_motor_project_run","arguments":{"document":DOCUMENT}}})).unwrap();
    assert_eq!(through_mcp["result"], response);
    bridge.close().unwrap();
    assert!(
        client
            .call_tool(
                "cansim_virtual_motor_project_run",
                &raw(json!({"document":DOCUMENT}))
            )
            .is_err()
    );
    assert_eq!(owner.lock().unwrap().current().unwrap(), before);
}

#[test]
fn maximal_project_and_escaped_name_fit_actual_request_and_complete_bridge_reply() {
    // Max topology counts and identifier bytes with eight independently bound
    // networks; quotes/backslashes in the name stress both JSON encodings.
    let id = |prefix: &str, index: usize| format!("{prefix}{index:02}{}", "X".repeat(61));
    let networks: Vec<_> = (0..16)
        .map(|i| json!({"id":id("N",i),"protocol":"can","fd_enabled":false}))
        .collect();
    let participants: Vec<_> = (0..32).map(|i| json!({"id":id("P",i),"ports":[{"id":id("A",i),"protocol":"can"},{"id":id("B",i),"protocol":"can"}]})).collect();
    let connections: Vec<_> = (0..32).flat_map(|i| ["A","B"].into_iter().map(move |port| json!({"participant_id":id("P",i),"port_id":id(port,i),"network_id":id("N",i/2)}))).collect();
    let bindings: Vec<_> = (0..8).map(|i|json!({"controller_participant":id("P",2*i),"controller_port":id("A",2*i),"motor_participant":id("P",2*i+1),"motor_port":id("A",2*i+1),"target_ticks":1000})).collect();
    let document = json!({"version":1,"kind":"virtual-motor-project","profile":"motor-target-v1","topology":{"version":1,"project_id":id("D",0),"revision":"18446744073709551615","name":"\"\\".repeat(64),"mode":"virtual","networks":networks,"participants":participants,"connections":connections},"bindings":bindings}).to_string();
    assert!(document.len() <= 49_152);
    let request = json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_virtual_motor_project_run","arguments":{"document":document}}});
    let request_len = serde_json::to_vec(&request).unwrap().len();
    assert!(request_len <= 65_536, "encoded MCP request: {request_len}");
    let definition =
        cansim_workspace_local::parse_virtual_motor_project_json(document.as_bytes()).unwrap();
    let serialized =
        cansim_workspace_local::serialize_virtual_motor_project_json(&definition).unwrap();
    assert_eq!(
        cansim_workspace_local::parse_virtual_motor_project_json(&serialized).unwrap(),
        definition
    );
    let expected = definition.start().unwrap().run().unwrap();
    assert_eq!(expected.observations.len(), 16);
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let reply = client
        .call_tool(
            "cansim_virtual_motor_project_run",
            &raw(json!({"document":document})),
        )
        .unwrap();
    assert_eq!(reply["isError"], false, "{reply}");
    assert_eq!(
        reply["structuredContent"],
        cansim_automation::virtual_motor_project_report_json(&expected)
    );
    assert_eq!(
        reply["structuredContent"]["project"]["connections"]
            .as_array()
            .unwrap()
            .len(),
        64
    );
    let wire_len =
        serde_json::to_vec(&json!({"kind":"OkCompact","value":reply["structuredContent"]}))
            .unwrap()
            .len()
            + 1;
    assert!(wire_len <= 262_144, "compact private reply: {wire_len}");
    let uncompressed = serde_json::to_vec(&json!({"kind":"Ok","value":reply}))
        .unwrap()
        .len()
        + 1;
    eprintln!(
        "max project request: {request_len} bytes; compact reply: {wire_len}; legacy reply: {uncompressed}"
    );
    assert!(
        uncompressed <= 262_144,
        "legacy private reply: {uncompressed}"
    );
    assert_eq!(owner.lock().unwrap().revision(), 0);
    bridge.close().unwrap();
}

use cansim_application::{SharedVirtualWorkspace, VirtualAutomationOperation};
use cansim_automation::{DesktopBridge, DesktopClient, McpServer};
use serde_json::{Value, json, value::RawValue};
use std::sync::{Arc, Mutex};

fn args(value: Value) -> Box<RawValue> {
    RawValue::from_string(value.to_string()).unwrap()
}

#[test]
fn actual_bridge_enforces_virtual_permission_and_matches_application_report() {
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
    let mut read_bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut reader = DesktopClient::connect(&read_bridge.endpoint(), read_bridge.token()).unwrap();
    let source = include_str!("../../../examples/arxml/virtual-fd-probe.arxml");
    let matrix = reader
        .call_tool(
            "cansim_arxml_matrix_inspect",
            &args(json!({"document":source})),
        )
        .unwrap();
    assert_eq!(matrix["isError"], false);
    assert_eq!(
        matrix["structuredContent"]["channel"]["messages"][0]["frame_form"],
        "fd_data"
    );
    assert_eq!(
        matrix["structuredContent"]["channel"]["messages"][0]["signals"][0]["start_bit"],
        80
    );
    assert!(
        reader
            .call_tool("cansim_virtual_fd_arxml_demo", &args(json!({})))
            .is_err()
    );
    assert_eq!(owner.lock().unwrap().current().unwrap(), before);
    read_bridge.close().unwrap();

    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let report = cansim_application::virtual_fd_arxml_demo().unwrap();
    let result = client
        .call_tool("cansim_virtual_fd_arxml_demo", &args(json!({})))
        .unwrap();
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(
        result["structuredContent"],
        cansim_automation::virtual_fd_arxml_report_json(&report)
    );
    let data = &result["structuredContent"];
    assert_eq!(data["frame"]["frame_form"], "fd_data");
    assert_eq!(data["frame"]["dlc"], 10);
    assert_eq!(data["frame"]["data"][10], 165);
    assert_eq!(data["frame"]["bit_rate_switch"], true);
    assert_eq!(data["frame"]["error_state_indicator"], "error_active");
    assert_eq!(data["decode"]["samples"][0]["raw_value"], "677");
    assert_eq!(
        data["decode"]["samples"][0]["physical_value"]["display"],
        "67.7"
    );
    assert_eq!(
        data["decode"]["samples"][0]["physical_value"]["unit"],
        "probe units"
    );
    assert_eq!(
        data["definition_digest"],
        matrix["structuredContent"]["source_digest"]
    );
    assert!(
        client
            .call_tool(
                "cansim_virtual_fd_arxml_demo",
                &args(json!({"path":"/tmp/fake"}))
            )
            .is_err()
    );
    assert_eq!(
        serde_json::from_str::<Value>(result["content"][0]["text"].as_str().unwrap()).unwrap(),
        *data
    );
    assert!(
        serde_json::to_vec(&json!({"kind":"Ok","value":result}))
            .unwrap()
            .len()
            + 1
            < 262_144
    );
    assert_eq!(owner.lock().unwrap().current().unwrap(), before);
    let mut mcp = McpServer::attach(&bridge.endpoint(), bridge.token(), true).unwrap();
    let call =
        |server: &mut McpServer, v: Value| server.handle_line(&serde_json::to_vec(&v).unwrap());
    call(&mut mcp, json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"fd-example","version":"1"}}})).unwrap();
    call(
        &mut mcp,
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    );
    let through_mcp = call(&mut mcp, json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_virtual_fd_arxml_demo","arguments":{}}})).unwrap();
    assert_eq!(through_mcp["result"], result);
    bridge.close().unwrap();
    assert!(
        client
            .call_tool("cansim_virtual_fd_arxml_demo", &args(json!({})))
            .is_err()
    );
    assert_eq!(owner.lock().unwrap().current().unwrap(), before);
}

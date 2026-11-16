use cansim_application::SharedVirtualWorkspace;
use cansim_automation::{DesktopBridge, DesktopClient};
use serde_json::{json, value::RawValue};
use std::sync::{Arc, Mutex};
#[test]
fn workflow_discovery_is_bundled_readonly_and_scoped_to_actual_tools() {
    for control in [false, true] {
        let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
        let mut bridge = DesktopBridge::start(owner.clone(), control).unwrap();
        let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
        let response = client
            .call_tool(
                "cansim_workflow_guide",
                &RawValue::from_string("{}".into()).unwrap(),
            )
            .unwrap();
        assert_eq!(response["isError"], false);
        let guide = &response["structuredContent"];
        assert_eq!(guide["guide_version"], 1);
        assert_eq!(guide["executes_actions"], false);
        let flows = guide["workflows"].as_array().unwrap();
        let jira = flows.iter().find(|f| f["id"] == "jira_offline").unwrap();
        assert_eq!(jira["available"], true);
        let check = flows
            .iter()
            .find(|f| f["id"] == "ticket_regression")
            .unwrap();
        assert_eq!(check["available"], control);
        let step = &jira["example"];
        let imported = client
            .call_tool(
                step["tool"].as_str().unwrap(),
                &RawValue::from_string(step["arguments"].to_string()).unwrap(),
            )
            .unwrap();
        assert_eq!(imported["isError"], false);
        assert_eq!(imported["structuredContent"]["ticket"]["key"], "DEMO-1");
        if control {
            let sample = &check["example"];
            let report = client
                .call_tool(
                    sample["tool"].as_str().unwrap(),
                    &RawValue::from_string(sample["arguments"].to_string()).unwrap(),
                )
                .unwrap();
            assert_eq!(report["isError"], false);
        }
        assert_eq!(
            owner.lock().unwrap().revision(),
            0,
            "isolated examples cannot replace the desktop run"
        );
        assert!(serde_json::to_vec(&response).unwrap().len() < 65536);
        assert!(
            client
                .call_tool(
                    "cansim_workflow_guide",
                    &RawValue::from_string(json!({"execute":true}).to_string()).unwrap()
                )
                .is_err()
        );
        bridge.close().unwrap();
    }
}

#[test]
fn packaged_stdio_guide_works_outside_the_repository() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_cansim-automation"))
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for request in [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"packaged-guide-test","version":"1"}}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_workflow_guide","arguments":{}}}),
    ] {
        writeln!(input, "{request}").unwrap();
    }
    drop(input);
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let lines: Vec<serde_json::Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let guide = &lines.iter().find(|line| line["id"] == 2).unwrap()["result"]["structuredContent"];
    assert_eq!(guide["repository_required"], false);
    assert!(guide["workflows"].as_array().unwrap().iter().any(|flow| {
        flow["id"] == "jira_offline"
            && flow["example"]["arguments"]["document"]
                .as_str()
                .unwrap()
                .contains("DEMO-1")
    }));
}

#[test]
fn readonly_client_guide_cannot_inherit_writable_host_availability() {
    use cansim_automation::McpServer;
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut server = McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
    let request = |server: &mut McpServer, id, method, params| {
        server
            .handle_line(
                &serde_json::to_vec(
                    &json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}),
                )
                .unwrap(),
            )
            .unwrap()
    };
    request(
        &mut server,
        1,
        "initialize",
        json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"narrow-guide","version":"1"}}),
    );
    assert!(
        server
            .handle_line(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
            .is_none()
    );
    let reply = request(
        &mut server,
        2,
        "tools/call",
        json!({"name":"cansim_workflow_guide","arguments":{}}),
    );
    let flows = reply["result"]["structuredContent"]["workflows"]
        .as_array()
        .unwrap();
    assert_eq!(
        flows
            .iter()
            .find(|f| f["id"] == "ticket_regression")
            .unwrap()["available"],
        false
    );
    assert_eq!(
        flows.iter().find(|f| f["id"] == "jira_offline").unwrap()["available"],
        true
    );
    assert_eq!(owner.lock().unwrap().revision(), 0);
    bridge.close().unwrap();
}

#[test]
fn packaged_configured_bench_example_executes_mixed_fd_without_checkout() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let guide = client
        .call_tool(
            "cansim_workflow_guide",
            &RawValue::from_string("{}".into()).unwrap(),
        )
        .unwrap();
    let flow = guide["structuredContent"]["workflows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == "configured_bench")
        .unwrap();
    let example = &flow["example"];
    assert_eq!(example["tool"], "cansim_configured_measurement_run");
    let report = client
        .call_tool(
            example["tool"].as_str().unwrap(),
            &RawValue::from_string(example["arguments"].to_string()).unwrap(),
        )
        .unwrap();
    assert_eq!(report["isError"], false, "{report}");
    let state = &report["structuredContent"];
    assert_eq!(state["mode"], "virtual");
    assert_eq!(state["hardware_access"], false);
    let frames = state["observations"].as_array().unwrap();
    assert_eq!(frames[0]["source"], "fd_publisher");
    assert_eq!(frames[0]["data"], json!((0u8..64).collect::<Vec<_>>()));
    assert_eq!(frames[0]["frame_form"], "fd_data");
    assert_eq!(frames[0]["dlc"], 15);
    assert_eq!(
        frames[0]["fd_flags"],
        json!({"bit_rate_switch":true,"error_state_indicator":false})
    );
    assert!(
        frames
            .iter()
            .any(|frame| frame["frame_form"] == "classic_data" && frame["time_ns"] == 100_000_000)
    );
    assert_eq!(owner.lock().unwrap().revision(), 0);
    bridge.close().unwrap();
}

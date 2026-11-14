use cansim_application::SharedVirtualWorkspace;
use cansim_automation::McpServer;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex, atomic::AtomicBool};

const MODERN: &str = "2026-07-28";
const DOCUMENT: &str = include_str!("../../../examples/motor-workspace/bench.workspace.json");

fn metadata(version: &str) -> Value {
    json!({"io.modelcontextprotocol/protocolVersion":version,
        "io.modelcontextprotocol/clientCapabilities":{},
        "io.modelcontextprotocol/clientInfo":{"name":"modern-contract","version":"1"}})
}
fn request(server: &mut McpServer, id: u64, method: &str, params: Value) -> Value {
    server
        .handle_line(
            &serde_json::to_vec(&json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}))
                .unwrap(),
        )
        .unwrap()
}
fn tool(server: &mut McpServer, id: u64, name: &str, arguments: Value) -> Value {
    request(
        server,
        id,
        "tools/call",
        json!({"_meta":metadata(MODERN),"name":name,"arguments":arguments}),
    )
}
fn shared(control: bool) -> (McpServer, Arc<Mutex<SharedVirtualWorkspace>>) {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    (
        McpServer::shared(owner.clone(), Arc::new(AtomicBool::new(true)), control).unwrap(),
        owner,
    )
}

#[test]
fn modern_discovery_and_tools_operate_without_initialize_on_the_same_owner() {
    let (mut server, owner) = shared(true);
    let discovered = request(
        &mut server,
        1,
        "server/discover",
        json!({"_meta":metadata(MODERN)}),
    );
    assert_eq!(discovered["result"]["resultType"], "complete");
    assert_eq!(discovered["result"]["ttlMs"], 0);
    assert_eq!(discovered["result"]["cacheScope"], "private");
    assert!(
        discovered["result"]["supportedVersions"]
            .as_array()
            .unwrap()
            .contains(&json!(MODERN))
    );
    assert!(discovered["result"]["capabilities"]["tools"].is_object());
    assert_eq!(owner.lock().unwrap().revision(), 0);
    let listed = request(
        &mut server,
        2,
        "tools/list",
        json!({"_meta":metadata(MODERN)}),
    );
    assert_eq!(listed["result"]["resultType"], "complete");
    assert_eq!(listed["result"]["ttlMs"], 0);
    assert_eq!(listed["result"]["cacheScope"], "private");
    assert_eq!(listed["result"]["tools"].as_array().unwrap().len(), 27);
    assert!(
        listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["name"] == "cansim_arxml_watch"
                && item["annotations"]["readOnlyHint"] == true)
    );
    assert!(
        listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["name"] == "cansim_virtual_can_lin_demo")
    );
    let ticket = tool(
        &mut server,
        107,
        "cansim_local_ticket_run",
        json!({"model":"corrected", "case":"missing"}),
    );
    assert_eq!(ticket["result"]["structuredContent"]["verdict"], "pass");
    let mixed = tool(&mut server, 106, "cansim_virtual_can_lin_demo", json!({}));
    assert_eq!(
        mixed["result"]["structuredContent"]["events"]
            .as_array()
            .unwrap()
            .len(),
        16
    );
    assert!(
        listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["name"] == "cansim_virtual_fd_arxml_demo")
    );
    let fd = tool(&mut server, 105, "cansim_virtual_fd_arxml_demo", json!({}));
    assert_eq!(
        fd["result"]["structuredContent"]["decode"]["samples"][0]["raw_value"],
        "677"
    );
    assert!(
        listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["name"] == "cansim_virtual_motor_project_run")
    );
    let project = tool(
        &mut server,
        104,
        "cansim_virtual_motor_project_run",
        json!({"document":include_str!("../../../examples/virtual-project/two-motor-project.json")}),
    );
    assert_eq!(
        project["result"]["structuredContent"]["motors"][0]["position_ticks"],
        10
    );
    assert_eq!(owner.lock().unwrap().revision(), 0);
    let matrix_tool = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["name"] == "cansim_arxml_matrix_inspect")
        .unwrap();
    assert_eq!(matrix_tool["annotations"]["readOnlyHint"], true);
    let matrix = tool(
        &mut server,
        103,
        "cansim_arxml_matrix_inspect",
        json!({"document":include_str!("../../../examples/arxml/virtual-servo.arxml")}),
    );
    assert_eq!(matrix["result"]["resultType"], "complete");
    assert_eq!(
        matrix["result"]["structuredContent"]["profile"],
        "cansim-arxml-can-v1"
    );
    assert_eq!(owner.lock().unwrap().revision(), 0);
    assert!(
        listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["name"] == "cansim_servo_panel_create")
    );
    let panel = tool(
        &mut server,
        102,
        "cansim_servo_panel_create",
        json!({"panel_title":"Demo","low_label":"Low","low_target_ticks":400,"high_label":"High","high_target_ticks":600}),
    );
    assert_eq!(panel["result"]["resultType"], "complete");
    assert_eq!(
        panel["result"]["structuredContent"]["ownership"],
        "inert_draft"
    );
    assert_eq!(owner.lock().unwrap().revision(), 0);
    assert!(
        listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["name"] == "cansim_virtual_lin_demo")
    );
    let lin = tool(&mut server, 101, "cansim_virtual_lin_demo", json!({}));
    assert_eq!(lin["result"]["resultType"], "complete");
    assert_eq!(
        lin["result"]["structuredContent"]["events"][1]["checksum"],
        0x96
    );
    assert_eq!(owner.lock().unwrap().revision(), 0);
    assert!(
        listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["name"] == "cansim_virtual_two_motor_demo")
    );
    let demo = tool(
        &mut server,
        100,
        "cansim_virtual_two_motor_demo",
        json!({"target_a":600,"target_b":0}),
    );
    assert_eq!(demo["result"]["resultType"], "complete");
    assert_eq!(
        demo["result"]["structuredContent"]["motors"][0]["position_ticks"],
        10
    );
    assert_eq!(owner.lock().unwrap().revision(), 0);
    let opened = tool(
        &mut server,
        3,
        "cansim_workspace_open",
        json!({"document":DOCUMENT,"expected_revision":"0"}),
    );
    assert_eq!(opened["result"]["resultType"], "complete");
    let token = opened["result"]["structuredContent"]["session_token"].clone();
    assert_eq!(
        tool(
            &mut server,
            4,
            "cansim_virtual_start",
            json!({"session_token":token,"expected_revision":"1"})
        )["result"]["isError"],
        false
    );
    tool(
        &mut server,
        5,
        "cansim_virtual_action",
        json!({"session_token":token,"expected_revision":"2","action_id":"direction_1"}),
    );
    let advanced = tool(
        &mut server,
        6,
        "cansim_virtual_advance",
        json!({"session_token":token,"expected_revision":"3","delta_ms":100}),
    );
    let state = &advanced["result"]["structuredContent"];
    assert_eq!(state["virtual_time_ns"], "100000000");
    assert_eq!(state["latest_status"]["actual_ticks"], 10);
    assert_eq!(state["latest_status"]["target_ticks"], 750);
    assert_eq!(
        state["revision"],
        owner.lock().unwrap().revision().to_string()
    );
    let text: Value =
        serde_json::from_str(advanced["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text, *state);
    assert_eq!(
        tool(
            &mut server,
            6,
            "cansim_virtual_stop",
            json!({"session_token":token,"expected_revision":"4"})
        )["error"]["code"],
        -32600
    );
    assert_eq!(owner.lock().unwrap().revision(), 4);
}

#[test]
fn modern_metadata_is_per_request_and_never_a_permission_or_legacy_downgrade() {
    let (mut server, owner) = shared(false);
    let mut meta = metadata(MODERN);
    meta["io.modelcontextprotocol/clientCapabilities"] =
        json!({"virtualControl":true,"allow_control":true,"tools":{}});
    assert_eq!(
        request(&mut server, 1, "server/discover", json!({"_meta":meta}))["result"]["resultType"],
        "complete"
    );
    assert!(
        tool(
            &mut server,
            2,
            "cansim_workspace_open",
            json!({"document":DOCUMENT,"expected_revision":"0"})
        )["error"]
            .is_object()
    );
    assert!(
        request(&mut server, 3, "tools/list", json!({}))["error"].is_object(),
        "a previous request cannot supply missing metadata"
    );
    let bad_version = request(
        &mut server,
        4,
        "tools/list",
        json!({"_meta":metadata("1900-01-01")}),
    );
    assert_eq!(bad_version["error"]["code"], -32022);
    assert_eq!(bad_version["error"]["data"]["requested"], "1900-01-01");
    assert!(
        bad_version["error"]["data"]["supported"]
            .as_array()
            .unwrap()
            .contains(&json!(MODERN))
    );
    for (id, bad) in [
        (5, Value::Null),
        (6, json!({"io.modelcontextprotocol/protocolVersion":MODERN})),
        (
            7,
            json!({"io.modelcontextprotocol/protocolVersion":MODERN,"io.modelcontextprotocol/clientCapabilities":null}),
        ),
    ] {
        assert!(request(&mut server, id, "tools/list", json!({"_meta":bad}))["error"].is_object());
    }
    assert_eq!(owner.lock().unwrap().revision(), 0);
    let legacy = request(
        &mut server,
        8,
        "initialize",
        json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"legacy","version":"1"}}),
    );
    assert_eq!(legacy["result"]["protocolVersion"], "2025-11-25");
    server.handle_line(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    let inspected = request(
        &mut server,
        9,
        "tools/call",
        json!({"name":"cansim_session_inspect","arguments":{}}),
    );
    assert_eq!(inspected["result"]["structuredContent"]["revision"], "0");
    assert!(
        inspected["result"].get("resultType").is_none(),
        "legacy wire result stays compatible"
    );
    assert!(
        request(&mut server, 10, "tools/list", json!({"_meta":null}))["error"].is_object(),
        "explicit malformed metadata cannot fall through to initialized legacy mode"
    );
}

#[test]
fn modern_raw_metadata_and_nested_argument_duplicates_are_not_collapsed() {
    let (mut server, owner) = shared(true);
    let meta = metadata(MODERN).to_string();
    for message in [
        format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{{"_meta":{meta},"_meta":{meta}}}}}"#
        ),
        format!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{{"_meta":{{"io.modelcontextprotocol/protocolVersion":"{MODERN}","io.modelcontextprotocol/protocolVersion":"{MODERN}","io.modelcontextprotocol/clientCapabilities":{{}}}}}}}}"#
        ),
        format!(
            r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"_meta":{meta},"name":"cansim_workspace_open","arguments":{{"document":"{{}}","expected_revision":"0","expected_revision":"1"}}}}}}"#
        ),
    ] {
        assert!(server.handle_line(message.as_bytes()).unwrap()["error"].is_object());
    }
    assert_eq!(owner.lock().unwrap().revision(), 0);
    assert!(server.handle_line(&serde_json::to_vec(&json!({"jsonrpc":"2.0","method":"tools/call","params":{"_meta":metadata(MODERN),"name":"cansim_workspace_open","arguments":{"document":DOCUMENT,"expected_revision":"0"}}})).unwrap()).is_none());
    assert_eq!(
        owner.lock().unwrap().revision(),
        0,
        "notifications never execute tools"
    );
}

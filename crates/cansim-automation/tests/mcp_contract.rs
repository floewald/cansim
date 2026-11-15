use cansim_automation::{McpServer, serve};
use serde_json::{Value, json};

fn server(control: bool) -> McpServer {
    McpServer::new(
        cansim_workspace_local::parse_motor_workspace_json(include_bytes!(
            "../../../examples/motor-workspace/bench.workspace.json"
        ))
        .unwrap(),
        control,
    )
}
fn call(server: &mut McpServer, id: u64, method: &str, params: Value) -> Value {
    server
        .handle_line(
            &serde_json::to_vec(&json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}))
                .unwrap(),
        )
        .unwrap()
}
fn initialize(s: &mut McpServer) {
    assert_eq!(
        call(
            s,
            1,
            "initialize",
            json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"contract","version":"1"}})
        )["result"]["protocolVersion"],
        "2025-11-25"
    );
    assert!(
        s.handle_line(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
            .is_none()
    );
}
fn tool(s: &mut McpServer, id: u64, name: &str, args: Value) -> Value {
    call(s, id, "tools/call", json!({"name":name,"arguments":args}))
}

#[test]
fn read_only_default_lifecycle_strict_args_and_no_hidden_mutation() {
    let mut s = server(false);
    assert!(call(&mut s, 0, "tools/list", json!({}))["error"].is_object());
    initialize(&mut s);
    let list = call(&mut s, 2, "tools/list", json!({}));
    let names: Vec<_> = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "cansim_workflow_guide",
            "cansim_jira_ticket_prepare",
            "cansim_capture_workspace_inspect",
            "cansim_blf_inspect",
            "cansim_blf_export",
            "cansim_asc_inspect",
            "cansim_asc_export",
            "cansim_capabilities",
            "cansim_scenario_validate",
            "cansim_workspace_validate",
            "cansim_virtual_project_validate",
            "cansim_virtual_motor_project_validate",
            "cansim_servo_bench_prepare",
            "cansim_servo_panel_create",
            "cansim_arxml_matrix_inspect",
            "cansim_session_inspect",
            "cansim_arxml_inspect",
            "cansim_arxml_decode",
            "cansim_arxml_watch"
        ]
    );
    let initial = tool(&mut s, 3, "cansim_session_inspect", json!({}));
    let token = initial["result"]["structuredContent"]["session_token"].clone();
    assert_eq!(initial["result"]["structuredContent"]["phase"], "ready");
    assert!(
        tool(
            &mut s,
            4,
            "cansim_virtual_start",
            json!({"session_token":token})
        )["error"]
            .is_object()
    );
    assert!(
        tool(
            &mut s,
            5,
            "cansim_session_inspect",
            json!({"port":"/dev/fake"})
        )["error"]
            .is_object()
    );
    assert!(
        tool(
            &mut s,
            6,
            "cansim_capabilities",
            json!({"allow_virtual_control":true})
        )["error"]
            .is_object()
    );
    let after = tool(&mut s, 7, "cansim_session_inspect", json!({}));
    assert_eq!(initial["result"], after["result"]);
    let replay = tool(&mut s, 7, "cansim_session_inspect", json!({}));
    assert!(replay["error"].is_object());
}

#[test]
fn token_replacement_cross_process_and_notification_never_execute_control() {
    let mut s = server(true);
    initialize(&mut s);
    let invalid_id = s
        .handle_line(br#"{"jsonrpc":"2.0","id":null,"method":"tools/list"}"#)
        .unwrap();
    assert_eq!(invalid_id["error"]["code"], -32600);
    let token = tool(&mut s, 2, "cansim_session_inspect", json!({}))["result"]["structuredContent"]
        ["session_token"]
        .clone();
    assert!(s.handle_line(&serde_json::to_vec(&json!({"jsonrpc":"2.0","method":"tools/call","params":{"name":"cansim_virtual_start","arguments":{"session_token":token}}})).unwrap()).is_none());
    assert_eq!(
        tool(&mut s, 3, "cansim_session_inspect", json!({}))["result"]["structuredContent"]["phase"],
        "ready"
    );
    let fresh = tool(
        &mut s,
        4,
        "cansim_virtual_new_run",
        json!({"session_token":token}),
    );
    assert_ne!(fresh["result"]["structuredContent"]["session_token"], token);
    assert_eq!(
        tool(
            &mut s,
            5,
            "cansim_virtual_start",
            json!({"session_token":token})
        )["result"]["isError"],
        true
    );
    let mut other = server(true);
    initialize(&mut other);
    assert_eq!(
        tool(
            &mut other,
            2,
            "cansim_virtual_start",
            json!({"session_token":fresh["result"]["structuredContent"]["session_token"]})
        )["result"]["isError"],
        true
    );
}

#[test]
fn transport_is_bounded_and_stdout_is_only_protocol() {
    let mut output = Vec::new();
    serve(&mut server(false), &b"{broken}\n"[..], &mut output).unwrap();
    let parsed: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(parsed["error"]["code"], -32700);
    assert!(serve(&mut server(false), &vec![b'x'; 65537][..], &mut Vec::new()).is_err());
    let mut s = server(true);
    initialize(&mut s);
    // Raw nested arguments must reject duplicate keys, not collapse them.
    let response = s.handle_line(br#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"cansim_virtual_advance","arguments":{"session_token":"x","delta_ms":1,"delta_ms":2}}}"#).unwrap();
    assert!(response["error"].is_object());
}

#[test]
fn full_run_returns_bounded_original_rows_receipts_and_explicit_omissions() {
    let mut s = server(true);
    initialize(&mut s);
    let token = tool(&mut s, 2, "cansim_session_inspect", json!({}))["result"]["structuredContent"]
        ["session_token"]
        .clone();
    tool(
        &mut s,
        3,
        "cansim_virtual_start",
        json!({"session_token":token}),
    );
    tool(
        &mut s,
        4,
        "cansim_virtual_action",
        json!({"session_token":token,"action_id":"high"}),
    );
    let mut last = Value::Null;
    for id in 5..65 {
        last = tool(
            &mut s,
            id,
            "cansim_virtual_advance",
            json!({"session_token":token,"delta_ms":1000}),
        );
        assert_eq!(last["result"]["isError"], false);
        assert!(last.to_string().len() < 65536);
    }
    let state = &last["result"]["structuredContent"];
    assert_eq!(state["phase"], "completed");
    assert_eq!(state["virtual_time_ns"], "60000000000");
    assert_eq!(state["observations"].as_array().unwrap().len(), 64);
    assert!(
        state["omitted_observations"]
            .as_str()
            .unwrap()
            .parse::<u64>()
            .unwrap()
            > 0
    );
    for sample in state["status_samples"].as_array().unwrap() {
        assert!(
            state["observations"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["sequence"] == sample["raw_sequence"])
        );
    }
    for id in 65..70 {
        assert_eq!(
            tool(
                &mut s,
                id,
                "cansim_virtual_advance",
                json!({"session_token":token,"delta_ms":1})
            )["result"]["isError"],
            true
        );
    }
    let final_state = tool(&mut s, 70, "cansim_session_inspect", json!({}));
    assert_eq!(
        final_state["result"]["structuredContent"]["operation_receipts"]
            .as_array()
            .unwrap()
            .len(),
        64
    );
    assert_eq!(
        final_state["result"]["structuredContent"]["omitted_operations"],
        "3"
    );
}

#[test]
fn virtual_project_validation_is_read_only_and_rejects_dangling_connections() {
    let mut server = server(false);
    initialize(&mut server);
    let listed = call(&mut server, 2, "tools/list", json!({}));
    let entry = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "cansim_virtual_project_validate")
        .unwrap();
    let project = entry["inputSchema"]["properties"]["document"]["examples"][0]
        .as_str()
        .unwrap();
    assert_eq!(
        project,
        include_str!("../../../examples/virtual-project/two-can-networks.json")
    );
    let before = tool(&mut server, 3, "cansim_session_inspect", json!({}));
    let validated = tool(
        &mut server,
        4,
        "cansim_virtual_project_validate",
        json!({"document":project}),
    );
    assert_eq!(validated["result"]["isError"], false);
    let result = &validated["result"]["structuredContent"];
    assert_eq!(result["project_id"], "two_networks");
    assert_eq!(result["network_count"], 2);
    assert_eq!(result["participant_count"], 5);
    assert_eq!(result["executable"], false);
    let bad = project.replacen(
        "\"network_id\": \"can_a\"",
        "\"network_id\": \"missing\"",
        1,
    );
    let rejected = tool(
        &mut server,
        5,
        "cansim_virtual_project_validate",
        json!({"document":bad}),
    );
    assert_eq!(rejected["result"]["isError"], true);
    let after = tool(&mut server, 6, "cansim_session_inspect", json!({}));
    assert_eq!(before["result"], after["result"]);
}

#[test]
fn isolated_project_probe_requires_virtual_control_and_does_not_change_current_session() {
    let document = include_str!("../../../examples/virtual-project/two-can-networks.json");
    let mut read_only = server(false);
    initialize(&mut read_only);
    assert!(
        tool(
            &mut read_only,
            2,
            "cansim_virtual_project_probe",
            json!({"document":document})
        )["error"]
            .is_object()
    );
    let mut writable = server(true);
    initialize(&mut writable);
    let before = tool(&mut writable, 2, "cansim_session_inspect", json!({}));
    let output = tool(
        &mut writable,
        3,
        "cansim_virtual_project_probe",
        json!({"document":document}),
    );
    assert_eq!(output["result"]["isError"], false);
    let report = &output["result"]["structuredContent"];
    assert_eq!(report["ownership"], "isolated_probe");
    assert_eq!(report["project_id"], "two_networks");
    assert_eq!(report["observations"].as_array().unwrap().len(), 3);
    assert_eq!(report["observations"][0]["network_id"], "can_a");
    assert_eq!(report["observations"][1]["network_id"], "can_b");
    assert_eq!(report["observations"][2]["frame"]["form"], "fd_data");
    let listener = report["deliveries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|port| port["participant_id"] == "listener_b")
        .unwrap();
    assert_eq!(
        listener["received_frames"], 2,
        "CAN B listener receives both Classic and FD probe frames"
    );
    let after = tool(&mut writable, 4, "cansim_session_inspect", json!({}));
    assert_eq!(before["result"], after["result"]);
    let bad = document.replacen(
        "\"network_id\": \"can_a\"",
        "\"network_id\": \"missing\"",
        1,
    );
    assert_eq!(
        tool(
            &mut writable,
            5,
            "cansim_virtual_project_probe",
            json!({"document":bad})
        )["result"]["isError"],
        true
    );
}

#[test]
fn maximum_project_probe_reply_fits_existing_bridge_bounds() {
    let id = |i: usize| format!("n{i:03}{}", "x".repeat(60));
    let networks: Vec<_> = (0..16)
        .map(|i| json!({"id":id(i),"protocol":"can","fd_enabled":true}))
        .collect();
    let participants: Vec<_> = (0..32).map(|i| json!({"id":id(i),"ports":[{"id":id(0),"protocol":"can"},{"id":id(1),"protocol":"can"}]})).collect();
    let connections: Vec<_> = (0..32)
        .flat_map(|i| {
            (0..2).map(
                move |p| json!({"participant_id":id(i),"port_id":id(p),"network_id":id(i % 16)}),
            )
        })
        .collect();
    let project = json!({"version":1,"project_id":id(0),"revision":u64::MAX.to_string(),"name":"maximum probe","mode":"virtual","networks":networks,"participants":participants,"connections":connections}).to_string();
    let mut server = server(true);
    initialize(&mut server);
    let response = tool(
        &mut server,
        2,
        "cansim_virtual_project_probe",
        json!({"document":project}),
    );
    assert_eq!(response["result"]["isError"], false);
    assert_eq!(
        response["result"]["structuredContent"]["observations"]
            .as_array()
            .unwrap()
            .len(),
        32
    );
    assert_eq!(
        response["result"]["structuredContent"]["deliveries"]
            .as_array()
            .unwrap()
            .len(),
        64
    );
    assert!(
        serde_json::to_vec(&response).unwrap().len() < 262_000,
        "structured and text fallback must fit the bridge reply bound"
    );
}

#[test]
fn declared_input_uses_shared_validation_and_never_grants_read_only_control() {
    let definition = cansim_workspace_local::parse_motor_workspace_json(include_bytes!(
        "../../../examples/motor-workspace/rich-servo.workspace.json"
    ))
    .unwrap();
    for allowed in [false, true] {
        let mut s = McpServer::new(definition.clone(), allowed);
        initialize(&mut s);
        let initial = tool(&mut s, 90, "cansim_session_inspect", json!({}));
        let view = &initial["result"]["structuredContent"];
        let token = view["session_token"].clone();
        assert_eq!(view["inputs"][0]["id"], "target");
        assert_eq!(view["inputs"][0]["minimum"], 400);
        if !allowed {
            assert!(
                tool(
                    &mut s,
                    91,
                    "cansim_virtual_input",
                    json!({"session_token":token,"input_id":"target","value":550})
                )["error"]
                    .is_object()
            );
            continue;
        }
        let start = tool(
            &mut s,
            92,
            "cansim_virtual_start",
            json!({"session_token":token}),
        );
        assert_ne!(start["result"]["isError"], true);
        let bad = tool(
            &mut s,
            93,
            "cansim_virtual_input",
            json!({"session_token":token,"input_id":"target","value":552}),
        );
        assert_eq!(bad["result"]["isError"], true);
        let good = tool(
            &mut s,
            94,
            "cansim_virtual_input",
            json!({"session_token":token,"input_id":"target","value":550}),
        );
        assert_eq!(
            good["result"]["structuredContent"]["requested_target_ticks"],
            550
        );
        let later = tool(
            &mut s,
            95,
            "cansim_virtual_advance",
            json!({"session_token":token,"delta_ms":100}),
        );
        assert_eq!(
            later["result"]["structuredContent"]["latest_status"]["target_ticks"],
            550
        );
    }
}

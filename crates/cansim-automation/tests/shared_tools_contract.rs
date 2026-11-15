use cansim_application::{SharedVirtualWorkspace, VirtualAutomationOperation};
use cansim_automation::{DesktopBridge, McpServer};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

fn call(server: &mut McpServer, id: u64, method: &str, params: Value) -> Value {
    server
        .handle_line(
            &serde_json::to_vec(&json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}))
                .unwrap(),
        )
        .unwrap()
}
fn init(server: &mut McpServer) {
    call(
        server,
        1,
        "initialize",
        json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"shared-contract","version":"1"}}),
    );
    server.handle_line(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
}
fn tool(server: &mut McpServer, id: u64, name: &str, args: Value) -> Value {
    call(
        server,
        id,
        "tools/call",
        json!({"name":name,"arguments":args}),
    )
}
const DOCUMENT: &str = include_str!("../../../examples/motor-workspace/bench.workspace.json");

#[test]
fn servo_bench_prepare_reuses_shared_validation_without_starting_a_source() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut server =
        McpServer::shared(owner.clone(), Arc::new(AtomicBool::new(true)), false).unwrap();
    init(&mut server);
    let document = include_str!("../../../examples/servo-workbench/servo.bench.json");
    let response = tool(
        &mut server,
        2,
        "cansim_servo_bench_prepare",
        json!({"document":document}),
    );
    let content = &response["result"]["structuredContent"];
    assert_eq!(content["ownership"], "inert_draft");
    let bench = cansim_workspace_local::parse_servo_workbench_json(
        content["document"].as_str().unwrap().as_bytes(),
    )
    .unwrap();
    let virtual_input = cansim_workspace_local::parse_motor_workspace_json(
        content["virtual_document"].as_str().unwrap().as_bytes(),
    )
    .unwrap();
    assert_eq!(virtual_input, bench.virtual_workspace().unwrap());
    assert_eq!(owner.lock().unwrap().revision(), 0);
    assert!(owner.lock().unwrap().current().is_err());

    let mut workspace: Value = serde_json::from_str(document).unwrap();
    workspace = workspace["workspace"].take();
    workspace["name"] = "API import".into();
    workspace["actions"][1]["target_ticks"] = 550.into();
    let imported = tool(
        &mut server,
        3,
        "cansim_servo_bench_prepare",
        json!({"document":document,"workspace_document":workspace.to_string()}),
    );
    let prepared = &imported["result"]["structuredContent"];
    let bench = cansim_workspace_local::parse_servo_workbench_json(
        prepared["document"].as_str().unwrap().as_bytes(),
    )
    .unwrap();
    assert_eq!(bench.spec().name, "API import");
    assert_eq!(bench.spec().workspace.spec().actions[1].target_ticks, 550);
    assert_eq!(owner.lock().unwrap().revision(), 0);
    let bad = tool(
        &mut server,
        4,
        "cansim_servo_bench_prepare",
        json!({"document":document,"workspace_document":"{}"}),
    );
    assert_eq!(bad["result"]["isError"], true);
    assert!(owner.lock().unwrap().current().is_err());
}

#[test]
fn servo_bench_network_check_round_trips_prepared_nodes_without_touching_a_running_owner() {
    const BENCH: &str = include_str!("../../../examples/servo-workbench/body-can.bench.json");
    const CHECK: &str = "cansim_servo_bench_network_check";
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let definition =
        cansim_workspace_local::parse_motor_workspace_json(DOCUMENT.as_bytes()).unwrap();
    {
        let mut active = owner.lock().unwrap();
        let ready = active.open(definition, Some(0)).unwrap();
        active
            .control(
                ready.token,
                Some(ready.revision),
                VirtualAutomationOperation::Start,
            )
            .unwrap();
    }
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut reader = McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
    let mut writer = McpServer::attach(&bridge.endpoint(), bridge.token(), true).unwrap();
    init(&mut reader);
    init(&mut writer);
    let before = tool(&mut reader, 2, "cansim_session_inspect", json!({}));
    assert_eq!(before["result"]["structuredContent"]["phase"], "running");

    // The read-only client may prepare this exact draft but cannot transmit even virtually.
    let prepared = tool(
        &mut reader,
        3,
        "cansim_servo_bench_prepare",
        json!({"document":BENCH}),
    );
    assert_eq!(prepared["result"]["isError"], false, "{prepared}");
    let document = prepared["result"]["structuredContent"]["document"]
        .as_str()
        .unwrap();
    let canonical: Value = serde_json::from_str(document).unwrap();
    let original: Value = serde_json::from_str(BENCH).unwrap();
    assert_eq!(canonical["nodes"], original["nodes"]);
    assert_eq!(canonical["placement"], original["placement"]);
    assert!(tool(&mut reader, 4, CHECK, json!({"document":document}))["error"].is_object());

    let result = tool(&mut writer, 2, CHECK, json!({"document":document}));
    assert_eq!(result["result"]["isError"], false, "{result}");
    let report = &result["result"]["structuredContent"];
    assert_eq!(report["ownership"], "isolated_bench_check");
    assert_eq!(report["network"], "Body CAN");
    assert_eq!(report["clock"], "session_virtual_nanoseconds");
    assert_eq!(report["name"], "Body CAN bench");
    assert_eq!(report["network_id"], "bench-can");
    assert!(report.get("project_id").is_none() && report.get("project_revision").is_none());
    // These inputs have the same name and observations. Exact supplied bytes,
    // including whitespace, identify the document behind each independent check.
    let equivalent = format!("{document}\n");
    let second = tool(&mut writer, 7, CHECK, json!({"document":equivalent}));
    let second = &second["result"]["structuredContent"];
    assert_eq!(report["observations"], second["observations"]);
    assert_ne!(report["document_sha256"], second["document_sha256"]);
    assert_eq!(
        report["document_sha256"],
        format!("{:x}", Sha256::digest(document.as_bytes()))
    );
    assert_eq!(
        second["document_sha256"],
        format!("{:x}", Sha256::digest(equivalent.as_bytes()))
    );
    let observations = report["observations"].as_array().unwrap();
    assert_eq!(observations.len(), 2);
    for (row, (source, id, data, sequence, at_ns)) in observations.iter().zip([
        ("door_ecu", 0x301, json!([1]), "3", "1000000"),
        ("lamp_ecu", 0x302, json!([2, 0]), "7", "2000000"),
    ]) {
        assert_eq!(row["source_participant"], source);
        assert_eq!(row["source_port"], "can");
        assert_eq!(row["network_id"], "bench-can");
        assert_eq!(row["sequence"], sequence);
        assert_eq!(row["at_ns"], at_ns);
        assert_eq!(
            row["frame"],
            json!({
                "identifier":id, "extended":false, "form":"classic_data",
                "dlc":data.as_array().unwrap().len(), "data":data, "fd_flags":null
            })
        );
    }
    let deliveries = report["deliveries"].as_array().unwrap();
    assert_eq!(deliveries.len(), 5);
    for (id, count) in [
        ("controller", 2),
        ("ecu", 2),
        ("door_ecu", 1),
        ("lamp_ecu", 1),
        ("diagnostic_monitor", 2),
    ] {
        assert!(deliveries.contains(&json!({
            "network_id":"bench-can", "participant_id":id, "port_id":"can", "received_frames":count
        })));
    }

    let mut invalid = original;
    invalid["nodes"][0]["message"]["can_id"] = json!(0x100);
    assert_eq!(
        tool(
            &mut writer,
            3,
            CHECK,
            json!({"document":invalid.to_string()})
        )["result"]["isError"],
        true
    );
    // A document-only isolated check never accepts an active run's stale revision.
    assert!(
        tool(
            &mut writer,
            4,
            CHECK,
            json!({"document":document,"expected_revision":"0"})
        )["error"]
            .is_object()
    );
    let after = tool(&mut writer, 5, "cansim_session_inspect", json!({}));
    assert_eq!(after["result"], before["result"]);
    bridge.close().unwrap();
    assert!(tool(&mut writer, 6, CHECK, json!({"document":document}))["error"].is_object());
}

#[test]
fn servo_panel_draft_is_read_only_structured_and_uses_the_same_validated_bytes() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut client = McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
    init(&mut client);
    let input = json!({"panel_title":"My panel","low_label":"Lower","low_target_ticks":350,"high_label":"Higher","high_target_ticks":650});
    let draft = cansim_application::ServoPanelDraft {
        panel_title: "My panel".into(),
        low_label: "Lower".into(),
        low_target_ticks: 350,
        high_label: "Higher".into(),
        high_target_ticks: 650,
    };
    let definition = cansim_application::build_servo_panel(&draft).unwrap();
    let bytes = cansim_workspace_local::serialize_motor_panel_workspace_json(&definition).unwrap();
    let result = tool(&mut client, 2, "cansim_servo_panel_create", input);
    let content = &result["result"]["structuredContent"];
    assert_eq!(content["ownership"], "inert_draft");
    assert_eq!(content["document"], String::from_utf8(bytes).unwrap());
    assert_eq!(
        cansim_workspace_local::parse_motor_workspace_json(
            content["document"].as_str().unwrap().as_bytes()
        )
        .unwrap(),
        definition
    );
    assert_eq!(owner.lock().unwrap().revision(), 0);
    let bad = tool(
        &mut client,
        3,
        "cansim_servo_panel_create",
        json!({"panel_title":" ","low_label":"L","low_target_ticks":0,"high_label":"H","high_target_ticks":1001}),
    );
    assert_eq!(bad["result"]["isError"], true);
    bridge.close().unwrap();
    assert!(tool(&mut client, 4, "cansim_servo_panel_create", json!({}))["error"].is_object());
}

#[test]
fn shared_empty_discovery_exact_revisions_and_native_mutations_are_one_owner() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let lease = Arc::new(AtomicBool::new(true));
    let mut server = McpServer::shared(owner.clone(), lease, true).unwrap();
    init(&mut server);
    let empty = tool(&mut server, 2, "cansim_session_inspect", json!({}));
    assert_eq!(empty["result"]["structuredContent"]["revision"], "0");
    assert_eq!(empty["result"]["structuredContent"]["has_workspace"], false);
    let capability = tool(&mut server, 3, "cansim_capabilities", json!({}));
    assert_eq!(
        capability["result"]["structuredContent"]["session_ownership"],
        "shared_desktop"
    );
    let list = call(&mut server, 4, "tools/list", json!({}));
    for item in list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| {
            t["annotations"]["readOnlyHint"] == false
                && t["name"] != "cansim_servo_bench_network_check"
                && t["name"] != "cansim_configured_measurement_run"
                && t["name"] != "cansim_virtual_project_probe"
                && t["name"] != "cansim_virtual_motor_project_run"
                && t["name"] != "cansim_virtual_two_motor_demo"
                && t["name"] != "cansim_virtual_lin_demo"
                && t["name"] != "cansim_virtual_fd_arxml_demo"
                && t["name"] != "cansim_local_ticket_run"
                && t["name"] != "cansim_scenario_run"
                && t["name"] != "cansim_local_ticket_compare"
                && t["name"] != "cansim_virtual_can_lin_demo"
        })
    {
        assert!(
            item["inputSchema"]["required"]
                .as_array()
                .unwrap()
                .contains(&json!("expected_revision"))
        );
    }
    assert!(
        tool(
            &mut server,
            5,
            "cansim_workspace_open",
            json!({"document":DOCUMENT})
        )["error"]
            .is_object()
    );
    assert_eq!(owner.lock().unwrap().revision(), 0);
    let opened = tool(
        &mut server,
        6,
        "cansim_workspace_open",
        json!({"document":DOCUMENT,"expected_revision":"0"}),
    );
    assert_eq!(opened["result"]["isError"], false);
    let state = &opened["result"]["structuredContent"];
    let token = state["session_token"].clone();
    assert_eq!(state["instance_id"], owner.lock().unwrap().instance_id());
    assert_eq!(state["revision"], "1");
    // A native caller wins the next revision; MCP must not silently retry it.
    owner
        .lock()
        .unwrap()
        .control(1, Some(1), VirtualAutomationOperation::Start)
        .unwrap();
    let stale = tool(
        &mut server,
        7,
        "cansim_virtual_start",
        json!({"session_token":token,"expected_revision":"1"}),
    );
    assert_eq!(stale["result"]["isError"], true);
    assert_eq!(owner.lock().unwrap().revision(), 2);
    let inspected = tool(&mut server, 8, "cansim_session_inspect", json!({}));
    assert_eq!(inspected["result"]["structuredContent"]["revision"], "2");
    assert_eq!(inspected["result"]["structuredContent"]["phase"], "running");
    let advanced = tool(
        &mut server,
        9,
        "cansim_virtual_advance",
        json!({"session_token":token,"expected_revision":"2","delta_ms":100}),
    );
    assert_eq!(
        advanced["result"]["structuredContent"]["virtual_time_ns"],
        "100000000"
    );
    assert_eq!(
        owner
            .lock()
            .unwrap()
            .current()
            .unwrap()
            .state
            .virtual_time_ns,
        100_000_000
    );
    for (id, revision) in ["03", "+3", "3.0", "18446744073709551616"]
        .into_iter()
        .enumerate()
    {
        assert!(
            tool(
                &mut server,
                10 + id as u64,
                "cansim_virtual_stop",
                json!({"session_token":token,"expected_revision":revision})
            )["error"]
                .is_object()
        );
    }
    let duplicate = server.handle_line(format!(r#"{{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{{"name":"cansim_virtual_stop","arguments":{{"session_token":{token},"expected_revision":"3","expected_revision":"3"}}}}}}"#).as_bytes()).unwrap();
    assert!(duplicate["error"].is_object());
    assert_eq!(owner.lock().unwrap().revision(), 3);
}

#[test]
fn isolated_motor_demo_requires_permission_matches_application_and_respects_revocation() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut reader = McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
    let mut writer = McpServer::attach(&bridge.endpoint(), bridge.token(), true).unwrap();
    init(&mut reader);
    init(&mut writer);
    let args = json!({"target_a":600,"target_b":0});
    assert!(
        tool(
            &mut reader,
            2,
            "cansim_virtual_two_motor_demo",
            args.clone()
        )["error"]
            .is_object()
    );
    let expected = cansim_application::bundled_two_motor_project(600, 0)
        .unwrap()
        .run()
        .unwrap();
    let response = tool(
        &mut writer,
        2,
        "cansim_virtual_two_motor_demo",
        args.clone(),
    );
    assert_eq!(
        response["result"]["structuredContent"],
        cansim_automation::virtual_motor_project_report_json(&expected)
    );
    let content = &response["result"]["structuredContent"];
    assert_eq!(content["ownership"], "isolated_motor_demo");
    assert_eq!(content["profile"], "motor-target-v1");
    assert_eq!(content["status_period_ms"], 100);
    assert_eq!(content["motors"][0]["position_ticks"], 10);
    assert_eq!(content["motors"][1]["position_ticks"], 0);
    assert_eq!(content["observations"].as_array().unwrap().len(), 4);
    assert_eq!(content["observations"][0]["identifier_format"], "standard");
    assert_eq!(content["observations"][0]["frame_form"], "classic_data");
    assert_eq!(content["bindings"][0]["target_ticks"], 600);
    assert_eq!(owner.lock().unwrap().revision(), 0);
    assert!(owner.lock().unwrap().current().is_err());
    let invalid = tool(
        &mut writer,
        3,
        "cansim_virtual_two_motor_demo",
        json!({"target_a":1001,"target_b":0}),
    );
    assert_eq!(invalid["result"]["isError"], true);
    bridge.close().unwrap();
    assert!(tool(&mut writer, 4, "cansim_virtual_two_motor_demo", args)["error"].is_object());
}

#[test]
fn isolated_lin_demo_uses_shared_report_and_requires_live_virtual_control() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut reader = McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
    let mut writer = McpServer::attach(&bridge.endpoint(), bridge.token(), true).unwrap();
    init(&mut reader);
    init(&mut writer);
    assert!(tool(&mut reader, 2, "cansim_virtual_lin_demo", json!({}))["error"].is_object());
    let response = tool(&mut writer, 2, "cansim_virtual_lin_demo", json!({}));
    let expected = cansim_application::virtual_lin_demo().unwrap();
    assert_eq!(
        response["result"]["structuredContent"],
        cansim_automation::virtual_lin_demo_json(&expected)
    );
    let report = &response["result"]["structuredContent"];
    assert_eq!(report["ownership"], "isolated_lin_demo");
    assert_eq!(report["network_id"], "lin_demo");
    assert_eq!(report["events"].as_array().unwrap().len(), 10);
    assert_eq!(report["events"][0]["kind"], "header");
    assert_eq!(report["events"][0]["protected_identifier"], 0x50);
    assert_eq!(report["events"][1]["kind"], "response");
    assert_eq!(
        report["events"][1]["header_sequence"],
        report["events"][0]["sequence"]
    );
    assert_eq!(report["events"][1]["checksum"], 0x96);
    assert_eq!(owner.lock().unwrap().revision(), 0);
    assert!(owner.lock().unwrap().current().is_err());
    assert!(
        tool(
            &mut writer,
            3,
            "cansim_virtual_lin_demo",
            json!({"extra":true})
        )["error"]
            .is_object()
    );
    bridge.close().unwrap();
    assert!(tool(&mut writer, 4, "cansim_virtual_lin_demo", json!({}))["error"].is_object());
}

#[test]
fn shared_read_only_and_revocation_refuse_without_engine_mutation() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let lease = Arc::new(AtomicBool::new(true));
    let mut server = McpServer::shared(owner.clone(), lease.clone(), false).unwrap();
    init(&mut server);
    assert_eq!(
        call(&mut server, 2, "tools/list", json!({}))["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        19
    );
    assert!(
        tool(
            &mut server,
            3,
            "cansim_workspace_open",
            json!({"document":DOCUMENT,"expected_revision":"0"})
        )["error"]
            .is_object()
    );
    let mut writable = McpServer::shared(owner.clone(), lease.clone(), true).unwrap();
    init(&mut writable);
    // Disable serializes this flag with the very same owner mutex. Even a
    // previously constructed server cannot mutate after that point.
    {
        let _guard = owner.lock().unwrap();
        lease.store(false, Ordering::SeqCst);
    }
    assert!(
        tool(
            &mut writable,
            2,
            "cansim_workspace_open",
            json!({"document":DOCUMENT,"expected_revision":"0"})
        )["error"]
            .is_object()
    );
    assert!(tool(&mut server, 4, "cansim_session_inspect", json!({}))["error"].is_object());
    assert_eq!(owner.lock().unwrap().revision(), 0);
}

#[test]
fn already_constructed_dispatcher_waiting_behind_owner_cannot_outlive_revocation() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let lease = Arc::new(AtomicBool::new(true));
    let mut server = McpServer::shared(owner.clone(), lease.clone(), true).unwrap();
    init(&mut server);
    // The exact request is queued before revocation. Holding the owner guard
    // makes execution impossible until after the lease is revoked; this test
    // uses barriers/channels, not a timing sleep or a thread scheduling guess.
    let blocker = owner.lock().unwrap();
    let (queued_tx, queued_rx) = std::sync::mpsc::channel();
    let (dispatch_tx, dispatch_rx) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let request = json!({"document":DOCUMENT,"expected_revision":"0"});
        queued_tx.send(()).unwrap();
        dispatch_rx.recv().unwrap();
        tool(&mut server, 2, "cansim_workspace_open", request)
    });
    queued_rx.recv().unwrap();
    dispatch_tx.send(()).unwrap();
    lease.store(false, Ordering::SeqCst);
    drop(blocker);
    let response = worker.join().unwrap();
    assert!(response["error"].is_object());
    assert_eq!(owner.lock().unwrap().revision(), 0);
    assert!(owner.lock().unwrap().current().is_err());
}

#[test]
fn attached_mcp_permissions_are_the_intersection_and_revocation_never_falls_back() {
    for (desktop_control, client_control) in [(true, false), (false, true), (true, true)] {
        let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
        let mut bridge = DesktopBridge::start(owner.clone(), desktop_control).unwrap();
        let mut server =
            McpServer::attach(&bridge.endpoint(), bridge.token(), client_control).unwrap();
        init(&mut server);
        let writable = desktop_control && client_control;
        let listed = call(&mut server, 2, "tools/list", json!({}));
        assert_eq!(
            listed["result"]["tools"].as_array().unwrap().len(),
            if writable { 39 } else { 19 }
        );
        let capabilities = tool(&mut server, 3, "cansim_capabilities", json!({}));
        assert_eq!(
            capabilities["result"]["structuredContent"]["read_only"],
            !writable
        );
        let text: Value = serde_json::from_str(
            capabilities["result"]["content"][0]["text"]
                .as_str()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            text, capabilities["result"]["structuredContent"],
            "text fallback must retain the effective permission policy"
        );
        let opened = tool(
            &mut server,
            4,
            "cansim_workspace_open",
            json!({"document":DOCUMENT,"expected_revision":"0"}),
        );
        if writable {
            assert_eq!(opened["result"]["structuredContent"]["revision"], "1");
            assert_eq!(owner.lock().unwrap().revision(), 1);
        } else {
            assert!(opened["error"].is_object());
            assert_eq!(owner.lock().unwrap().revision(), 0);
        }
        bridge.close().unwrap();
        let revoked = tool(&mut server, 5, "cansim_session_inspect", json!({}));
        assert!(
            revoked["error"].is_object(),
            "revoked desktop cannot become a successful independent session"
        );
        assert_eq!(owner.lock().unwrap().revision(), u64::from(writable));
    }
}

#[test]
fn attached_read_only_project_validation_uses_shared_contract_without_changing_owner() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut server = McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
    init(&mut server);
    let document = include_str!("../../../examples/virtual-project/two-can-networks.json");
    let local = cansim_workspace_local::parse_virtual_project_json(document.as_bytes()).unwrap();
    let response = tool(
        &mut server,
        2,
        "cansim_virtual_project_validate",
        json!({"document":document}),
    );
    let result = &response["result"]["structuredContent"];
    assert_eq!(result["project_id"], local.spec().project_id);
    assert_eq!(result["network_count"], local.spec().networks.len());
    assert_eq!(result["participant_count"], local.spec().participants.len());
    assert_eq!(result["executable"], false);
    assert_eq!(owner.lock().unwrap().revision(), 0);
    bridge.close().unwrap();
    assert!(
        tool(
            &mut server,
            3,
            "cansim_virtual_project_validate",
            json!({"document":document})
        )["error"]
            .is_object()
    );
}

#[test]
fn attached_isolated_probe_requires_control_and_preserves_desktop_owner() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut reader = McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
    let mut writer = McpServer::attach(&bridge.endpoint(), bridge.token(), true).unwrap();
    init(&mut reader);
    init(&mut writer);
    let doc = include_str!("../../../examples/virtual-project/two-can-networks.json");
    assert!(
        tool(
            &mut reader,
            2,
            "cansim_virtual_project_probe",
            json!({"document":doc})
        )["error"]
            .is_object()
    );
    let definition = cansim_workspace_local::parse_virtual_project_json(doc.as_bytes()).unwrap();
    let original = cansim_application::VirtualProjectProbe::start(&definition)
        .unwrap()
        .run()
        .unwrap();
    let report = tool(
        &mut writer,
        2,
        "cansim_virtual_project_probe",
        json!({"document":doc}),
    );
    let result = &report["result"]["structuredContent"];
    assert_eq!(result["ownership"], "isolated_probe");
    assert_eq!(
        result["observations"].as_array().unwrap().len(),
        original.observations.len()
    );
    for (json, observation) in result["observations"]
        .as_array()
        .unwrap()
        .iter()
        .zip(&original.observations)
    {
        assert_eq!(json["sequence"], observation.sequence.to_string());
        assert_eq!(json["at_ns"], observation.at_ns.to_string());
        assert_eq!(json["network_id"], observation.network_id);
        assert_eq!(json["source_participant"], observation.source_participant);
        assert_eq!(
            json["frame"]["data"],
            serde_json::json!(observation.frame.payload())
        );
    }
    assert_eq!(owner.lock().unwrap().revision(), 0);
    assert!(owner.lock().unwrap().current().is_err());
    bridge.close().unwrap();
    assert!(
        tool(
            &mut writer,
            3,
            "cansim_virtual_project_probe",
            json!({"document":doc})
        )["error"]
            .is_object()
    );
}

#[test]
fn configured_measurement_bridge_matches_shared_runner_and_never_changes_active_workspace() {
    const DOC: &str =
        include_str!("../../../examples/servo-workbench/body-can-authenticated.bench.json");
    const NAME: &str = "cansim_configured_measurement_run";
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let definition =
        cansim_workspace_local::parse_motor_workspace_json(DOCUMENT.as_bytes()).unwrap();
    {
        let mut active = owner.lock().unwrap();
        let ready = active.open(definition, Some(0)).unwrap();
        active
            .control(
                ready.token,
                Some(ready.revision),
                VirtualAutomationOperation::Start,
            )
            .unwrap();
    }
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut reader = McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
    let mut writer = McpServer::attach(&bridge.endpoint(), bridge.token(), true).unwrap();
    init(&mut reader);
    init(&mut writer);
    let before = tool(&mut reader, 2, "cansim_session_inspect", json!({}));
    let ops =
        json!([{"kind":"send","nodeId":"lock_switch"},{"kind":"send","nodeId":"lock_switch"}]);
    assert!(
        tool(
            &mut reader,
            3,
            NAME,
            json!({"document":DOC,"operations":ops})
        )["error"]
            .is_object()
    );
    let response = tool(
        &mut writer,
        2,
        NAME,
        json!({"document":DOC,"operations":ops}),
    );
    assert_eq!(response["result"]["isError"], false, "{response}");
    let actual = &response["result"]["structuredContent"];
    let bench = cansim_workspace_local::parse_servo_workbench_json(DOC.as_bytes()).unwrap();
    let operations: Vec<cansim_workspace_local::ConfiguredOperation> =
        serde_json::from_value(ops).unwrap();
    let report = cansim_workspace_local::run_configured_operations(&bench, &operations).unwrap();
    let expected = cansim_workspace_local::configured_measurement_json(
        &report,
        &cansim_workspace_local::configured_document_sha256(DOC.as_bytes()),
    );
    assert_eq!(actual, &expected);
    assert_eq!(actual["observations"].as_array().unwrap().len(), 3);
    assert_ne!(
        actual["decisions"][0]["verdict"],
        actual["decisions"][1]["verdict"]
    );
    assert_eq!(
        actual["decisions"][1]["last_accepted_sequence"],
        actual["observations"][0]["sequence"]
    );
    assert!(
        actual["receivers"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["received"].as_u64().unwrap() > 0)
    );
    let after = tool(&mut reader, 4, "cansim_session_inspect", json!({}));
    assert_eq!(before["result"], after["result"]);
    let bad = tool(
        &mut writer,
        3,
        NAME,
        json!({"document":DOC,"operations":[{"kind":"send","nodeId":"missing"}]}),
    );
    assert_eq!(bad["result"]["isError"], true);
    let too_many = tool(
        &mut writer,
        4,
        NAME,
        json!({"document":DOC,"operations":vec![json!({"kind":"advance","deltaMs":0}); 1025]}),
    );
    assert_eq!(too_many["result"]["isError"], true);
    let large = tool(
        &mut writer,
        5,
        NAME,
        json!({"document":DOC,"operations":vec![json!({"kind":"send","nodeId":"lock_switch"}); 800]}),
    );
    assert_eq!(large["result"]["isError"], true, "{large}");
    assert!(
        large["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("result exceeds")
    );
    assert_eq!(
        before["result"],
        tool(&mut reader, 5, "cansim_session_inspect", json!({}))["result"]
    );
    bridge.close().unwrap();
}

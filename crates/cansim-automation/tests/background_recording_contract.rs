use cansim_application::BackgroundVirtualWorkspace;
use cansim_automation::{DesktopBridge, DesktopClient};
use serde_json::{Value, json, value::RawValue};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

fn raw(value: Value) -> Box<RawValue> {
    RawValue::from_string(value.to_string()).unwrap()
}
fn call(client: &mut DesktopClient, name: &str, arguments: Value) -> Value {
    let result = client
        .call_tool(name, &raw(arguments))
        .unwrap_or_else(|error| panic!("{name}: {error}"));
    assert_eq!(result["isError"], false, "{result}");
    let content = result["structuredContent"].clone();
    assert_eq!(
        serde_json::from_str::<Value>(result["content"][0]["text"].as_str().unwrap()).unwrap(),
        content
    );
    content
}
fn wait(client: &mut DesktopClient, id: &Value) -> Value {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let job = call(client, "cansim_job_inspect", json!({"job_id":id}));
        if job["state"] != "running" {
            assert_eq!(job["state"], "succeeded", "{job}");
            return job;
        }
        assert!(Instant::now() < deadline, "bounded test job completion");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn actual_socket_jobs_share_recording_identity_and_original_reader_facts() {
    let directory = std::env::temp_dir().join(format!(
        "cansim-background-mcp-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&directory).unwrap();
    let mut runtime = BackgroundVirtualWorkspace::default();
    runtime.bind_recording_directory(directory.clone()).unwrap();
    let owner = Arc::new(Mutex::new(runtime));
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    assert!(client.info().recording_jobs);
    let capability = call(&mut client, "cansim_capabilities", json!({}));
    assert_eq!(capability["recording_jobs"], true);
    let definition = include_str!("../../../examples/motor-workspace/bench.workspace.json");
    let mut state = call(
        &mut client,
        "cansim_workspace_open",
        json!({"document":definition,"expected_revision":"0"}),
    );
    let token = state["session_token"].clone();
    state = call(
        &mut client,
        "cansim_virtual_start",
        json!({"session_token":token,"expected_revision":state["revision"]}),
    );
    assert_eq!(state["job"]["state"], "running");
    wait(&mut client, &state["job"]["id"]);
    state = call(&mut client, "cansim_session_inspect", json!({}));
    state = call(
        &mut client,
        "cansim_virtual_action",
        json!({"session_token":token,"expected_revision":state["revision"],"action_id":"direction_1"}),
    );
    wait(&mut client, &state["job"]["id"]);
    state = call(&mut client, "cansim_session_inspect", json!({}));
    state = call(
        &mut client,
        "cansim_virtual_advance",
        json!({"session_token":token,"expected_revision":state["revision"],"delta_ms":100}),
    );
    wait(&mut client, &state["job"]["id"]);
    state = call(&mut client, "cansim_session_inspect", json!({}));
    assert_eq!(state["latest_status"]["target_ticks"], 750);
    assert_eq!(state["latest_status"]["actual_ticks"], 10);
    let status = state["latest_status"].clone();
    state = call(
        &mut client,
        "cansim_virtual_stop",
        json!({"session_token":token,"expected_revision":state["revision"]}),
    );
    state = call(
        &mut client,
        "cansim_recording_save",
        json!({"session_token":token,"expected_revision":state["revision"]}),
    );
    wait(&mut client, &state["job"]["id"]);
    let recordings = call(&mut client, "cansim_recordings_list", json!({}));
    let recording = &recordings["recordings"][0];
    assert_eq!(recording["profile"], "motor-target-v1");
    assert_eq!(recording["state"], "saved");
    let opened = call(
        &mut client,
        "cansim_recording_open",
        json!({"recording_id":recording["id"]}),
    );
    let read = wait(&mut client, &opened["id"]);
    assert_eq!(
        read["page"]["status_samples"][0], status,
        "MCP saved status must preserve the original live sample and its raw identity"
    );
    let facts = read["page"]["facts"].as_array().unwrap();
    assert!(
        facts
            .iter()
            .any(|fact| fact["sequence"] == status["raw_sequence"]
                && fact["at_ns"] == status["at_ns"]
                && fact["kind"] == "frame_observed")
    );
    let page = call(
        &mut client,
        "cansim_recording_page",
        json!({"inspection_id":read["inspection_id"],"first_sequence":"1","limit":256}),
    );
    assert_eq!(
        wait(&mut client, &page["id"])["page"]["facts"],
        read["page"]["facts"]
    );
    assert!(
        client
            .call_tool(
                "cansim_recording_open",
                &raw(json!({"recording_id":"/tmp/not-an-owned-id"}))
            )
            .unwrap()["isError"]
            .as_bool()
            .unwrap()
    );
    bridge.close().unwrap();
    assert!(
        client
            .call_tool("cansim_session_inspect", &raw(json!({})))
            .is_err()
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
    // A new read-only desktop owner must discover and inspect the same file
    // without creating a session or granting virtual-control access.
    let mut restarted = BackgroundVirtualWorkspace::default();
    restarted
        .bind_recording_directory(directory.clone())
        .unwrap();
    let restarted = Arc::new(Mutex::new(restarted));
    let mut bridge = DesktopBridge::start(restarted.clone(), false).unwrap();
    let mut reader = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let discover = call(&mut reader, "cansim_recording_discover", json!({}));
    let discovered = wait(&mut reader, &discover["id"]);
    let candidates = discovered["catalog"].as_array().unwrap();
    assert_eq!(candidates.len(), 1);
    let opened = call(
        &mut reader,
        "cansim_recording_catalog_open",
        json!({"recording_id":candidates[0]["id"]}),
    );
    let historical = wait(&mut reader, &opened["id"]);
    assert_eq!(historical["page"]["facts"], read["page"]["facts"]);
    assert_eq!(historical["page"]["profile"], "motor-target-v1");
    // A read-only socket client owns reader lifetime, never file deletion or a run.
    assert!(
        reader
            .call_tool(
                "cansim_recording_close",
                &raw(json!({"inspection_id":"foreign"}))
            )
            .unwrap()["isError"]
            .as_bool()
            .unwrap()
    );
    for _ in 0..2 {
        let released = call(
            &mut reader,
            "cansim_recording_close",
            json!({"inspection_id":historical["inspection_id"]}),
        );
        assert_eq!(released["closed"], true);
    }
    assert!(reader.call_tool("cansim_recording_page", &raw(json!({"inspection_id":historical["inspection_id"],"first_sequence":"1","limit":1}))).unwrap()["isError"].as_bool().unwrap());
    let reopened = call(
        &mut reader,
        "cansim_recording_catalog_open",
        json!({"recording_id":candidates[0]["id"]}),
    );
    let reopened = wait(&mut reader, &reopened["id"]);
    assert_eq!(
        reopened["page"]["facts"], historical["page"]["facts"],
        "release leaves saved evidence unchanged"
    );
    assert_eq!(
        call(&mut reader, "cansim_session_inspect", json!({}))["has_workspace"],
        false
    );
    assert!(
        reader
            .call_tool(
                "cansim_recording_catalog_open",
                &raw(json!({"recording_id":"/tmp/not-owned"}))
            )
            .unwrap()["isError"]
            .as_bool()
            .unwrap()
    );
    bridge.close().unwrap();
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn active_storage_job_keeps_socket_inspection_revocation_and_maximum_page_bounded() {
    let directory = std::env::temp_dir().join(format!(
        "cansim-background-mcp-max-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&directory).unwrap();
    let mut runtime = BackgroundVirtualWorkspace::default();
    runtime.bind_recording_directory(directory.clone()).unwrap();
    let owner = Arc::new(Mutex::new(runtime));
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let definition = json!({"version":3,"profile":"motor-target-v1","mode":"virtual","name":"Maximum page","status_period_ms":10,"actions":[{"id":"high","target_ticks":600},{"id":"low","target_ticks":400}],"panel":{"title":"Target","widgets":[{"kind":"button","label":"High","action_id":"high"}]},"cyclic_command":{"name":"command","signal":{"name":"target","start_bit":0,"bit_length":16,"byte_order":"little_endian","minimum":0,"maximum":1000},"period_ms":10,"can_id":256,"extended":false,"frame_form":"classic_data","dlc":3}});
    let mut state = call(
        &mut client,
        "cansim_workspace_open",
        json!({"document":definition.to_string(),"expected_revision":"0"}),
    );
    let token = state["session_token"].clone();
    for (name, extra) in [
        ("cansim_virtual_start", json!({})),
        ("cansim_virtual_action", json!({"action_id":"high"})),
    ] {
        let mut args = extra;
        args["session_token"] = token.clone();
        args["expected_revision"] = state["revision"].clone();
        state = call(&mut client, name, args);
        wait(&mut client, &state["job"]["id"]);
        state = call(&mut client, "cansim_session_inspect", json!({}));
    }
    state = call(
        &mut client,
        "cansim_virtual_advance",
        json!({"session_token":token,"expected_revision":state["revision"],"delta_ms":1000}),
    );
    let inspect_started = Instant::now();
    let inspected = call(&mut client, "cansim_session_inspect", json!({}));
    assert!(
        inspect_started.elapsed() < Duration::from_secs(1),
        "inspection must not wait for synchronous per-fact disk writes"
    );
    if inspected["job"]["state"] == "running" {
        let competing = client
            .call_tool(
                "cansim_virtual_stop",
                &raw(json!({"session_token":token,"expected_revision":inspected["revision"]})),
            )
            .unwrap();
        assert_eq!(
            competing["isError"], true,
            "busy refuses, never queues a Stop"
        );
    }
    let revoke_started = Instant::now();
    bridge.close().unwrap();
    assert!(
        revoke_started.elapsed() < Duration::from_secs(1),
        "revoke must not join the recording worker"
    );
    assert!(
        client
            .call_tool(
                "cansim_job_inspect",
                &raw(json!({"job_id":state["job"]["id"]}))
            )
            .is_err()
    );
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let job = owner
            .lock()
            .unwrap()
            .job(state["job"]["id"].as_str().unwrap())
            .unwrap();
        if job.state != "running" {
            assert_eq!(job.state, "succeeded");
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(10));
    }
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    state = call(&mut client, "cansim_session_inspect", json!({}));
    assert_eq!(state["virtual_time_ns"], "1000000000");
    state = call(
        &mut client,
        "cansim_virtual_stop",
        json!({"session_token":token,"expected_revision":state["revision"]}),
    );
    state = call(
        &mut client,
        "cansim_recording_save",
        json!({"session_token":token,"expected_revision":state["revision"]}),
    );
    wait(&mut client, &state["job"]["id"]);
    let recordings = call(&mut client, "cansim_recordings_list", json!({}));
    let open = call(
        &mut client,
        "cansim_recording_open",
        json!({"recording_id":recordings["recordings"][0]["id"]}),
    );
    let inspected = wait(&mut client, &open["id"]);
    let page = call(
        &mut client,
        "cansim_recording_page",
        json!({"inspection_id":inspected["inspection_id"],"first_sequence":"1","limit":256}),
    );
    let result = wait(&mut client, &page["id"]);
    assert_eq!(result["page"]["facts"].as_array().unwrap().len(), 256);
    let full = client
        .call_tool("cansim_job_inspect", &raw(json!({"job_id":page["id"]})))
        .unwrap();
    assert!(
        serde_json::to_vec(&full).unwrap().len() < 262_000,
        "text fallback plus structured original facts must fit the existing private reply bound"
    );
    let snapshot = client
        .call_tool("cansim_session_inspect", &raw(json!({})))
        .unwrap();
    assert!(
        serde_json::to_vec(&snapshot).unwrap().len() < 262_000,
        "a retained page in the current job plus live evidence must also fit the reply bound"
    );
    assert_eq!(result["page"]["has_more"], true);
    assert_eq!(result["page"]["next_sequence"], "257");
    assert!(
        !result["page"]["status_samples"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    bridge.close().unwrap();
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn readonly_catalogue_and_strict_selectors_never_admit_engine_control() {
    use cansim_automation::McpServer;
    use std::sync::atomic::AtomicBool;
    let owner = Arc::new(Mutex::new(BackgroundVirtualWorkspace::default()));
    let mut server =
        McpServer::shared(owner.clone(), Arc::new(AtomicBool::new(true)), false).unwrap();
    let mut id = 0;
    let mut request = |method: &str, params: Value| {
        id += 1;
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
        "initialize",
        json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"readonly-job-contract","version":"1"}}),
    );
    // Use modern per-request metadata so this test does not depend on a
    // connection notification to establish any permission.
    let meta = json!({"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{"virtualControl":true}});
    let listed = request("tools/list", json!({"_meta":meta}));
    assert_eq!(listed["result"]["tools"].as_array().unwrap().len(), 26);
    let tools = listed["result"]["tools"].as_array().unwrap();
    assert!(tools.iter().any(
        |t| t["name"] == "cansim_scenario_validate" && t["annotations"]["readOnlyHint"] == true
    ));
    assert!(!tools.iter().any(|t| t["name"] == "cansim_scenario_run"));
    for name in ["cansim_recording_discover", "cansim_recording_catalog_open"] {
        assert!(
            listed["result"]["tools"]
                .as_array()
                .unwrap()
                .iter()
                .any(|tool| tool["name"] == name)
        );
    }
    for name in [
        "cansim_recording_discover",
        "cansim_recording_catalog_open",
        "cansim_recording_open",
        "cansim_recording_page",
    ] {
        let tool = listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == name)
            .unwrap();
        assert_eq!(tool["annotations"]["readOnlyHint"], true);
        assert_eq!(
            tool["annotations"]["idempotentHint"], false,
            "{name} admits a job and cannot be blindly retried"
        );
    }
    assert!(
        !listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|tool| tool["name"] == "cansim_recording_save")
    );
    assert!(
        !listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|tool| tool["name"] == "cansim_recording_discard")
    );
    for (name, args) in [
        (
            "cansim_recording_save",
            json!({"session_token":"foreign:1","expected_revision":"0"}),
        ),
        (
            "cansim_recording_discard",
            json!({"session_token":"foreign:1","expected_revision":"0"}),
        ),
        (
            "cansim_recording_page",
            json!({"inspection_id":"foreign","first_sequence":"01","limit":1}),
        ),
        (
            "cansim_recording_page",
            json!({"inspection_id":"foreign","first_sequence":"1","limit":257}),
        ),
        (
            "cansim_recording_page",
            json!({"inspection_id":"foreign","first_sequence":"1","limit":true}),
        ),
        (
            "cansim_recording_open",
            json!({"recording_id":"foreign","path":"/tmp/never-open"}),
        ),
        (
            "cansim_recording_catalog_open",
            json!({"recording_id":"foreign","path":"/tmp/never-open"}),
        ),
        (
            "cansim_recording_discover",
            json!({"path":"/tmp/never-open"}),
        ),
    ] {
        assert!(
            request(
                "tools/call",
                json!({"_meta":meta,"name":name,"arguments":args})
            )["error"]
                .is_object()
        );
    }
    let foreign = request(
        "tools/call",
        json!({"_meta":meta,"name":"cansim_recording_open","arguments":{"recording_id":"/tmp/not-owned"}}),
    );
    assert_eq!(foreign["result"]["isError"], true);
    assert_eq!(owner.lock().unwrap().revision(), 0);
    assert!(owner.lock().unwrap().current().is_err());
}

#[test]
fn attached_control_must_explicitly_discard_the_current_unsaved_recording_before_replacement() {
    let directory = std::env::temp_dir().join(format!(
        "cansim-background-discard-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&directory).unwrap();
    let mut runtime = BackgroundVirtualWorkspace::default();
    runtime.bind_recording_directory(directory.clone()).unwrap();
    let owner = Arc::new(Mutex::new(runtime));
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let definition = include_str!("../../../examples/motor-workspace/bench.workspace.json");
    let ready = call(
        &mut client,
        "cansim_workspace_open",
        json!({"document":definition,"expected_revision":"0"}),
    );
    let token = ready["session_token"].clone();
    let admitted = call(
        &mut client,
        "cansim_virtual_start",
        json!({"session_token":token,"expected_revision":ready["revision"]}),
    );
    wait(&mut client, &admitted["job"]["id"]);
    let started = call(&mut client, "cansim_session_inspect", json!({}));
    let running_discard = client
        .call_tool(
            "cansim_recording_discard",
            &raw(json!({"session_token":token,"expected_revision":started["revision"]})),
        )
        .unwrap();
    assert_eq!(running_discard["isError"], true);
    let stopped = call(
        &mut client,
        "cansim_virtual_stop",
        json!({"session_token":token,"expected_revision":started["revision"]}),
    );
    assert_eq!(stopped["recording"]["state"], "stopped");
    let recording_id = stopped["recording"]["id"].clone();
    // Even when the desktop grants virtual control, an attached MCP client
    // launched read-only must not widen its own authority.
    let mut reader =
        cansim_automation::McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
    let init = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"readonly-discard","version":"1"}}});
    reader
        .handle_line(&serde_json::to_vec(&init).unwrap())
        .unwrap();
    let attempt = json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_recording_discard","arguments":{"session_token":token,"expected_revision":stopped["revision"]},"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}}});
    let denied = reader
        .handle_line(&serde_json::to_vec(&attempt).unwrap())
        .unwrap();
    assert!(denied["error"].is_object());
    for (name, args) in [
        (
            "cansim_virtual_new_run",
            json!({"session_token":token,"expected_revision":stopped["revision"]}),
        ),
        (
            "cansim_workspace_open",
            json!({"document":definition,"expected_revision":stopped["revision"]}),
        ),
    ] {
        let response = client.call_tool(name, &raw(args)).unwrap();
        assert_eq!(response["isError"], true, "{name}: {response}");
    }
    // Neither absent/stale authority nor malformed selectors can grant discard.
    for args in [
        json!({"session_token":token}),
        json!({"session_token":token,"expected_revision":started["revision"]}),
        json!({"session_token":token,"expected_revision":stopped["revision"],"extra":true}),
    ] {
        let response = client.call_tool("cansim_recording_discard", &raw(args));
        assert!(response.is_err() || response.unwrap()["isError"] == true);
    }
    let unchanged = call(&mut client, "cansim_session_inspect", json!({}));
    assert_eq!(unchanged["revision"], stopped["revision"]);
    assert_eq!(unchanged["recording"]["state"], "stopped");
    let discarded = call(
        &mut client,
        "cansim_recording_discard",
        json!({"session_token":token,"expected_revision":stopped["revision"]}),
    );
    assert_eq!(discarded["recording"]["state"], "discarded");
    assert_ne!(discarded["revision"], stopped["revision"]);
    let save = client
        .call_tool(
            "cansim_recording_save",
            &raw(json!({"session_token":token,"expected_revision":discarded["revision"]})),
        )
        .unwrap();
    assert_eq!(save["isError"], true);
    let next = call(
        &mut client,
        "cansim_virtual_new_run",
        json!({"session_token":token,"expected_revision":discarded["revision"]}),
    );
    assert_ne!(next["session_token"], token);
    let attempts = call(&mut client, "cansim_recordings_list", json!({}));
    assert_eq!(attempts["recordings"][0]["id"], recording_id);
    assert_eq!(attempts["recordings"][0]["state"], "discarded");
    assert!(
        std::fs::read_dir(&directory).unwrap().next().is_some(),
        "discard must not delete the artifact"
    );
    assert!(
        client
            .call_tool(
                "cansim_recording_discard",
                &raw(json!({"session_token":token,"expected_revision":next["revision"]}))
            )
            .unwrap()["isError"]
            == true
    );
    bridge.close().unwrap();
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn discard_is_discoverable_only_with_virtual_control_and_requires_revision() {
    use cansim_automation::McpServer;
    use std::sync::atomic::AtomicBool;
    let owner = Arc::new(Mutex::new(BackgroundVirtualWorkspace::default()));
    let mut server = McpServer::shared(owner, Arc::new(AtomicBool::new(true)), true).unwrap();
    let initialize = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"discard-contract","version":"1"}}});
    server
        .handle_line(&serde_json::to_vec(&initialize).unwrap())
        .unwrap();
    let listed = server.handle_line(&serde_json::to_vec(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}}})).unwrap()).unwrap();
    let entry = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "cansim_recording_discard")
        .unwrap();
    assert_eq!(entry["annotations"]["readOnlyHint"], false);
    assert_eq!(entry["annotations"]["idempotentHint"], false);
    assert!(
        entry["inputSchema"]["required"]
            .as_array()
            .unwrap()
            .contains(&json!("session_token"))
    );
    assert!(
        entry["inputSchema"]["required"]
            .as_array()
            .unwrap()
            .contains(&json!("expected_revision"))
    );
    assert_eq!(entry["inputSchema"]["additionalProperties"], false);
}

#[test]
fn attached_client_can_explicitly_discard_a_failed_recording_attempt() {
    let root = std::env::temp_dir().join(format!(
        "cansim-failed-discard-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&root).unwrap();
    let blocked = root.join("recording-root");
    let mut runtime = BackgroundVirtualWorkspace::default();
    runtime.bind_recording_directory(blocked.clone()).unwrap();
    // The selected storage root is an ordinary file: real worker setup fails
    // without relying on permissions, platform-specific faults or HIL.
    std::fs::write(&blocked, b"not a directory").unwrap();
    let mut bridge = DesktopBridge::start(Arc::new(Mutex::new(runtime)), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let definition = include_str!("../../../examples/motor-workspace/bench.workspace.json");
    let ready = call(
        &mut client,
        "cansim_workspace_open",
        json!({"document":definition,"expected_revision":"0"}),
    );
    let token = ready["session_token"].clone();
    let admitted = call(
        &mut client,
        "cansim_virtual_start",
        json!({"session_token":token,"expected_revision":ready["revision"]}),
    );
    let deadline = Instant::now() + Duration::from_secs(15);
    let failed_job = loop {
        let job = call(
            &mut client,
            "cansim_job_inspect",
            json!({"job_id":admitted["job"]["id"]}),
        );
        if job["state"] != "running" {
            break job;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(failed_job["state"], "failed");
    let failed = call(&mut client, "cansim_session_inspect", json!({}));
    assert_eq!(failed["recording"]["state"], "failed");
    let refusal = client
        .call_tool(
            "cansim_virtual_new_run",
            &raw(json!({"session_token":token,"expected_revision":failed["revision"]})),
        )
        .unwrap();
    assert_eq!(refusal["isError"], true);
    let discarded = call(
        &mut client,
        "cansim_recording_discard",
        json!({"session_token":token,"expected_revision":failed["revision"]}),
    );
    assert_eq!(discarded["recording"]["state"], "discarded");
    assert!(discarded["recording"]["failure"].is_string());
    let next = call(
        &mut client,
        "cansim_virtual_new_run",
        json!({"session_token":token,"expected_revision":discarded["revision"]}),
    );
    assert_ne!(next["session_token"], token);
    assert_eq!(std::fs::read(&blocked).unwrap(), b"not a directory");
    bridge.close().unwrap();
    std::fs::remove_dir_all(root).unwrap();
}

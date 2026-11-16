use cansim_application::SharedVirtualWorkspace;
use cansim_automation::{DesktopBridge, DesktopClient};
use cansim_workspace_local::ConfiguredWorkspace;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
const DOC: &str = include_str!("../../../examples/servo-workbench/mixed-fd.bench.json");
fn call(c: &mut DesktopClient, tool: &str, args: Value) -> Value {
    c.call_tool(tool, &serde_json::value::to_raw_value(&args).unwrap())
        .unwrap()
}
fn ok(c: &mut DesktopClient, tool: &str, args: Value) -> Value {
    let result = call(c, tool, args);
    assert_eq!(result["isError"], false, "{result}");
    result["structuredContent"].clone()
}
fn completed(c: &mut DesktopClient, admitted: Value) -> Value {
    for _ in 0..1000 {
        let state = ok(
            c,
            "cansim_configured_archive_job",
            json!({"job_id":admitted["id"]}),
        );
        if state["phase"] != "running" {
            assert_eq!(state["phase"], "complete", "{state}");
            return state["result"].clone();
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    panic!("archive timeout")
}
#[test]
fn fd_shared_owner_pages_archive_and_readonly_queries_preserve_original_frames() {
    let root = std::env::temp_dir().join(format!(
        "cansim-fd-mcp-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let owner = Arc::new(Mutex::new(ConfiguredWorkspace::default()));
    owner
        .lock()
        .unwrap()
        .bind_archive_root(root.clone())
        .unwrap();
    let motor = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge =
        DesktopBridge::start_with_configured(motor.clone(), true, owner.clone()).unwrap();
    let mut c = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let prepared = ok(
        &mut c,
        "cansim_servo_bench_prepare",
        json!({"document":DOC}),
    );
    assert!(prepared["virtual_document"].is_null());
    assert_eq!(prepared["execution_profile"], "configured_virtual_nodes");
    let scope = owner.lock().unwrap().scope();
    let started = ok(
        &mut c,
        "cansim_configured_start",
        json!({"scope":scope,"document":DOC}),
    );
    let id = started["sessionId"].clone();
    let scope = started["state"]["scope"].clone();
    let sent = ok(
        &mut c,
        "cansim_configured_operate",
        json!({"scope":scope,"session_id":id,"operation":{"kind":"send","nodeId":"fd_publisher"}}),
    );
    assert_eq!(sent["format"], "cansim-configured-node-measurement-v2");
    assert_eq!(
        sent["observations"][0]["data"],
        json!((0u8..64).collect::<Vec<_>>())
    );
    assert_eq!(sent["observations"][0]["frame_form"], "fd_data");
    assert_eq!(sent["observations"][0]["dlc"], 15);
    assert_eq!(
        sent["observations"][0]["fd_flags"],
        json!({"bit_rate_switch":true,"error_state_indicator":false})
    );
    assert_eq!(
        sent["observations"][1]["fd_flags"],
        json!({"bit_rate_switch":false,"error_state_indicator":true})
    );
    // Native adapter advances the same owner; MCP sees the exact mixed prefix.
    let native = {
        let mut o = owner.lock().unwrap();
        let scope = o.scope();
        o.operate(
            &scope,
            id.as_str().unwrap(),
            cansim_workspace_local::ConfiguredOperation::Advance { delta_ms: 100 },
        )
        .unwrap()
    };
    let page = ok(
        &mut c,
        "cansim_configured_page",
        json!({"session_id":id,"offset":0,"limit":128}),
    );
    assert_eq!(page["observations"], native["observations"]);
    assert_eq!(page["observations"][2]["frame_form"], "classic_data");
    assert_eq!(page["observations"][2]["dlc"], 4);
    assert!(page["observations"][2]["fd_flags"].is_null());
    let stopped = ok(
        &mut c,
        "cansim_configured_stop",
        json!({"scope":native["scope"],"session_id":id}),
    );
    let saved_job = ok(
        &mut c,
        "cansim_configured_archive_save",
        json!({"scope":stopped["scope"],"session_id":id}),
    );
    let saved = completed(&mut c, saved_job);
    bridge.close().unwrap();
    let mut readonly = DesktopBridge::start_with_configured(motor, false, owner.clone()).unwrap();
    let mut c = DesktopClient::connect(&readonly.endpoint(), readonly.token()).unwrap();
    assert!(
        c.call_tool(
            "cansim_configured_start",
            &serde_json::value::to_raw_value(
                &json!({"scope":owner.lock().unwrap().scope(),"document":DOC})
            )
            .unwrap()
        )
        .is_err()
    );
    let opened_job = ok(
        &mut c,
        "cansim_configured_archive_open",
        json!({"recording_id":saved["recording_id"]}),
    );
    let opened = completed(&mut c, opened_job.clone());
    assert_eq!(opened["state"]["observations"], stopped["observations"]);
    let queried = ok(
        &mut c,
        "cansim_configured_archive_query",
        json!({"job_id":opened_job["id"],"filter":{"source":"fd_publisher"},"offset":0,"limit":128}),
    );
    assert_eq!(queried["matched"], 1);
    for field in ["can_id", "data", "frame_form", "dlc", "fd_flags"] {
        assert_eq!(
            queried["rows"][0][field], stopped["observations"][0][field],
            "{field}"
        );
    }
    let before = owner.lock().unwrap().inspect().unwrap();
    readonly.close().unwrap();
    assert!(
        c.call_tool(
            "cansim_configured_inspect",
            &serde_json::value::to_raw_value(&json!({})).unwrap()
        )
        .is_err()
    );
    assert_eq!(owner.lock().unwrap().inspect().unwrap(), before);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn attached_bridge_bounds_full_fd64_run_and_pages_exact_originals() {
    // Longest admitted source ID and all three-digit bytes exercise the reply budget.
    let source = format!("n{}", "x".repeat(63));
    let payload = vec![255u8; 64];
    let mut doc: Value = serde_json::from_str(DOC).unwrap();
    let mut node = doc["nodes"][0].clone();
    node["id"] = json!(source);
    node["name"] = json!("N".repeat(120));
    node["behavior"] = json!({"kind":"periodic","period_ms":1});
    node["message"]["data"] = json!(payload);
    node["message"]["fd"] = json!({"bit_rate_switch":true,"error_state_indicator":true});
    doc["nodes"] = json!([node]);
    let mut placements = doc["placement"].as_array().unwrap()[..3].to_vec();
    placements.push(json!({"id":source,"x":50,"y":50}));
    doc["placement"] = json!(placements);
    let owner = Arc::new(Mutex::new(ConfiguredWorkspace::default()));
    let motor = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start_with_configured(motor, true, owner.clone()).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let scope = owner.lock().unwrap().scope();
    let start = ok(
        &mut client,
        "cansim_configured_start",
        json!({"scope":scope,"document":doc.to_string()}),
    );
    let id = start["sessionId"].clone();
    let response = call(
        &mut client,
        "cansim_configured_operate",
        json!({"scope":start["state"]["scope"],"session_id":id,"operation":{"kind":"advance","deltaMs":1000}}),
    );
    assert_eq!(response["isError"], false, "{response}");
    // The real bridge also enforces this limit; retain margin for its outer JSON-RPC envelope.
    assert!(serde_json::to_vec(&response).unwrap().len() < 262_144 - 512);
    let result = &response["structuredContent"];
    assert_eq!(result["observations_retained"], 1000);
    assert_eq!(result["observations_omitted"], 872);
    assert_eq!(result["observations"].as_array().unwrap().len(), 128);
    let mut count = 0;
    let mut previous_sequence = 0;
    while count < 1000 {
        let response = call(
            &mut client,
            "cansim_configured_page",
            json!({"session_id":id,"offset":count,"limit":128}),
        );
        assert_eq!(response["isError"], false, "{response}");
        assert!(serde_json::to_vec(&response).unwrap().len() < 262_144 - 512);
        let page = &response["structuredContent"];
        assert_eq!(page["retained"], 1000);
        for row in page["observations"].as_array().unwrap() {
            count += 1;
            assert_eq!(row["source"], source);
            assert_eq!(row["can_id"], 1280);
            assert_eq!(row["frame_form"], "fd_data");
            assert_eq!(row["dlc"], 15);
            assert_eq!(
                row["fd_flags"],
                json!({"bit_rate_switch":true,"error_state_indicator":true})
            );
            assert_eq!(row["data"], json!(payload));
            let sequence = row["sequence"].as_u64().unwrap();
            assert!(sequence > previous_sequence);
            previous_sequence = sequence;
            assert_eq!(row["time_ns"], count as u64 * 1_000_000);
        }
        assert_eq!(page["next_offset"], count);
        assert_eq!(page["has_more"], count < 1000);
    }
    let invalid = call(
        &mut client,
        "cansim_configured_page",
        json!({"session_id":id,"offset":0,"limit":129}),
    );
    assert_eq!(
        invalid["isError"], true,
        "oversized page must be explicitly rejected: {invalid}"
    );
    assert!(invalid.to_string().contains("1..128"));
    bridge.close().unwrap();
}

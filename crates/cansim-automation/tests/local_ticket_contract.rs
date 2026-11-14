use cansim_application::SharedVirtualWorkspace;
use cansim_automation::{DesktopBridge, DesktopClient, McpServer};
use serde_json::{Value, json, value::RawValue};
use std::sync::{Arc, Mutex};
fn args(value: Value) -> Box<RawValue> {
    RawValue::from_string(value.to_string()).unwrap()
}
#[test]
fn real_mcp_bridge_preserves_verdicts_and_requires_control_without_touching_workspace() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut read = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut client = DesktopClient::connect(&read.endpoint(), read.token()).unwrap();
    assert!(
        client
            .call_tool(
                "cansim_local_ticket_run",
                &args(json!({"model":"faulty","case":"missing"}))
            )
            .is_err()
    );
    read.close().unwrap();
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    for (model, case, verdict) in [
        ("faulty", "missing", "fail"),
        ("corrected", "missing", "pass"),
        ("corrected", "evidence_gap", "inconclusive"),
    ] {
        let actual = client
            .call_tool(
                "cansim_local_ticket_run",
                &args(json!({"model":model,"case":case})),
            )
            .unwrap();
        assert_eq!(actual["isError"], false);
        assert_eq!(actual["structuredContent"]["verdict"], verdict);
        assert_eq!(
            actual["structuredContent"],
            cansim_automation::local_ticket_report_json(
                &cansim_application::run_local_ticket_named(model, case).unwrap()
            )
        );
        assert_eq!(
            serde_json::from_str::<Value>(actual["content"][0]["text"].as_str().unwrap()).unwrap(),
            actual["structuredContent"]
        );
        assert!(serde_json::to_vec(&actual).unwrap().len() < 65536);
    }
    for bad in [
        r#"{"model":"faulty","case":"missing","path":"/tmp/x"}"#,
        r#"{"model":"faulty","model":"corrected","case":"missing"}"#,
    ] {
        assert!(
            client
                .call_tool(
                    "cansim_local_ticket_run",
                    &RawValue::from_string(bad.into()).unwrap()
                )
                .is_err()
        );
    }
    let bad = client
        .call_tool(
            "cansim_local_ticket_run",
            &args(json!({"model":"unknown","case":"missing"})),
        )
        .unwrap();
    assert_eq!(bad["isError"], true);
    let mut mcp = McpServer::attach(&bridge.endpoint(), bridge.token(), true).unwrap();
    let call =
        |server: &mut McpServer, v: Value| server.handle_line(&serde_json::to_vec(&v).unwrap());
    call(
        &mut mcp,
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"ticket","version":"1"}}}),
    );
    call(
        &mut mcp,
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    );
    let reply=call(&mut mcp,json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_local_ticket_run","arguments":{"model":"faulty","case":"missing"}}})).unwrap();
    assert_eq!(reply["result"]["structuredContent"]["verdict"], "fail");
    assert!(owner.lock().unwrap().current().is_err());
    bridge.close().unwrap();
    assert!(
        client
            .call_tool(
                "cansim_local_ticket_run",
                &args(json!({"model":"faulty","case":"missing"}))
            )
            .is_err()
    );
}

#[test]
fn comparison_bridge_requires_control_preserves_full_reports_and_fits_reply_bound() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let cases = [
        "missing",
        "at_deadline",
        "wrong_bus",
        "extended_id",
        "wrong_form",
        "wrong_length",
        "evidence_gap",
    ];
    let input = args(json!({"baseline":"faulty","candidate":"corrected","cases":cases}));
    let mut read = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut client = DesktopClient::connect(&read.endpoint(), read.token()).unwrap();
    assert!(
        client
            .call_tool("cansim_local_ticket_compare", &input)
            .is_err()
    );
    read.close().unwrap();
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let result = client
        .call_tool("cansim_local_ticket_compare", &input)
        .unwrap();
    assert_eq!(result["isError"], false);
    assert_eq!(
        result["structuredContent"],
        cansim_automation::local_ticket_batch_json(
            &cansim_application::compare_local_ticket_named("faulty", "corrected", &cases).unwrap()
        )
    );
    assert_eq!(
        serde_json::from_str::<Value>(result["content"][0]["text"].as_str().unwrap()).unwrap(),
        result["structuredContent"]
    );
    assert!(serde_json::to_vec(&result).unwrap().len() < 262144);
    assert_eq!(
        result["structuredContent"]["rows"][6]["comparison"],
        "inconclusive"
    );
    for bad in [
        r#"{"baseline":"faulty","candidate":"corrected","cases":[],"extra":true}"#,
        r#"{"baseline":"faulty","baseline":"corrected","candidate":"corrected","cases":["missing"]}"#,
    ] {
        assert!(
            client
                .call_tool(
                    "cansim_local_ticket_compare",
                    &RawValue::from_string(bad.into()).unwrap()
                )
                .is_err()
        );
    }
    for bad_cases in [json!([]), json!(["missing", "missing"]), json!(["unknown"])] {
        let reply = client
            .call_tool(
                "cansim_local_ticket_compare",
                &args(json!({"baseline":"faulty","candidate":"corrected","cases":bad_cases})),
            )
            .unwrap();
        assert_eq!(reply["isError"], true);
    }
    assert!(owner.lock().unwrap().current().is_err());
    bridge.close().unwrap();
    assert!(
        client
            .call_tool("cansim_local_ticket_compare", &input)
            .is_err()
    );
}

use cansim_application::SharedVirtualWorkspace;
use cansim_automation::{DesktopBridge, DesktopClient, McpServer};
use serde_json::{Value, json, value::RawValue};
use std::sync::{Arc, Mutex};
const SOURCE: &str = include_str!("../../cansim-trace-asc/tests/fixtures/python-can-4.6.1.asc");
fn raw(v: Value) -> Box<RawValue> {
    RawValue::from_string(v.to_string()).unwrap()
}
#[test]
fn read_only_bridge_and_mcp_share_original_source_and_explicit_export_losses() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let reply = client
        .call_tool("cansim_asc_inspect", &raw(json!({"document":SOURCE})))
        .unwrap();
    assert_eq!(
        reply["structuredContent"],
        cansim_automation::inspect_asc_json(SOURCE).unwrap()
    );
    assert_eq!(
        serde_json::from_str::<Value>(reply["content"][0]["text"].as_str().unwrap()).unwrap(),
        reply["structuredContent"]
    );
    let refused = client
        .call_tool(
            "cansim_asc_export",
            &raw(json!({"document":SOURCE,"accept_metadata_loss":false})),
        )
        .unwrap();
    assert_eq!(refused["isError"], true);
    let exported = client
        .call_tool(
            "cansim_asc_export",
            &raw(json!({"document":SOURCE,"accept_metadata_loss":true})),
        )
        .unwrap();
    assert_eq!(
        exported["structuredContent"],
        cansim_automation::export_asc_json(SOURCE, true).unwrap()
    );
    assert_eq!(exported["structuredContent"]["saved"], false);
    for bad in [
        r#"{"document":"x","path":"/tmp/x"}"#,
        r#"{"document":"x","document":"y"}"#,
    ] {
        assert!(
            client
                .call_tool(
                    "cansim_asc_inspect",
                    &RawValue::from_string(bad.into()).unwrap()
                )
                .is_err()
        );
    }
    let mut mcp = McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
    let call = |m: &mut McpServer, v: Value| m.handle_line(&serde_json::to_vec(&v).unwrap());
    call(
        &mut mcp,
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"asc","version":"1"}}}),
    );
    call(
        &mut mcp,
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    );
    let result=call(&mut mcp,json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_asc_inspect","arguments":{"document":SOURCE}}})).unwrap();
    assert_eq!(result["result"], reply);
    assert_eq!(owner.lock().unwrap().revision(), 0);
    assert!(owner.lock().unwrap().current().is_err());
    bridge.close().unwrap();
    assert!(
        client
            .call_tool("cansim_asc_inspect", &raw(json!({"document":SOURCE})))
            .is_err()
    );
}
#[test]
fn maximum_fd_and_metadata_reply_fits_real_bridge_without_omitting_frames() {
    let payload = vec!["FF"; 64].join(" ");
    let line = format!(
        "0.000000 CANFD 65535 Tx 1FFFFFFFx 1 1 f 64 {payload} 9999999999 9999999999 7000 FFFFFFFFFFFFFFFF FFFFFFFFFFFFFFFF FFFFFFFFFFFFFFFF FFFFFFFFFFFFFFFF FFFFFFFFFFFFFFFF\n"
    );
    let source = format!(
        "date nominal\nbase hex timestamps absolute\ninternal events logged\nBegin Triggerblock nominal\n0.000000 Start of measurement\n{}End TriggerBlock\n",
        line.repeat(64)
    );
    assert!(source.len() < 32768);
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner, false).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    for (tool, args) in [
        ("cansim_asc_inspect", json!({"document":source})),
        (
            "cansim_asc_export",
            json!({"document":source,"accept_metadata_loss":true}),
        ),
    ] {
        let reply = client.call_tool(tool, &raw(args)).unwrap();
        assert_eq!(reply["isError"], false);
        assert!(serde_json::to_vec(&reply).unwrap().len() < 262144);
        assert_eq!(
            reply["structuredContent"]["losses"]
                .as_array()
                .unwrap()
                .len(),
            451
        );
    }
    bridge.close().unwrap();
}

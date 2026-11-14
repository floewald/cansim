use base64::{Engine, engine::general_purpose::STANDARD};
use cansim_application::SharedVirtualWorkspace;
use cansim_automation::{DesktopBridge, DesktopClient};
use serde_json::{Value, json, value::RawValue};
use std::sync::{Arc, Mutex};
const SOURCE: &[u8] = include_bytes!("../../cansim-trace-blf/tests/fixtures/mixed-zlib.blf");
fn args(v: Value) -> Box<RawValue> {
    RawValue::from_string(v.to_string()).unwrap()
}
#[test]
fn real_read_only_bridge_exports_same_frames_and_refuses_oversized_input() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let source = STANDARD.encode(SOURCE);
    let report = client
        .call_tool("cansim_blf_inspect", &args(json!({"data_base64":source})))
        .unwrap();
    assert_eq!(
        report["structuredContent"],
        cansim_automation::inspect_blf_json(&source).unwrap()
    );
    assert_eq!(
        serde_json::from_str::<Value>(report["content"][0]["text"].as_str().unwrap()).unwrap(),
        report["structuredContent"]
    );
    assert_eq!(
        report["structuredContent"]["frames"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
    let refused = client
        .call_tool(
            "cansim_blf_export",
            &args(json!({"data_base64":source,"accept_metadata_loss":false})),
        )
        .unwrap();
    assert_eq!(refused["isError"], true);
    let output = client
        .call_tool(
            "cansim_blf_export",
            &args(json!({"data_base64":source,"accept_metadata_loss":true})),
        )
        .unwrap();
    let reopened = cansim_automation::inspect_blf_json(
        output["structuredContent"]["data_base64"].as_str().unwrap(),
    )
    .unwrap();
    assert_eq!(reopened["frames"], report["structuredContent"]["frames"]);
    for bad in [
        "!".into(),
        "A".repeat(43693),
        STANDARD.encode(vec![0; 32769]),
    ] {
        let refused = client
            .call_tool("cansim_blf_inspect", &args(json!({"data_base64":bad})))
            .unwrap();
        assert_eq!(refused["isError"], true);
    }
    assert!(
        client
            .call_tool(
                "cansim_blf_inspect",
                &args(json!({"data_base64":source,"file":"/tmp/x"}))
            )
            .is_err()
    );
    assert_eq!(owner.lock().unwrap().revision(), 0);
    assert!(owner.lock().unwrap().current().is_err());
    bridge.close().unwrap();
    assert!(
        client
            .call_tool("cansim_blf_inspect", &args(json!({"data_base64":source})))
            .is_err()
    );
}

#[test]
fn maximum_fd_reply_fits_bridge_with_all_original_object_references() {
    use cansim_application::BinaryCanTraceCodec;
    let seed =
        cansim_application::inspect_binary_can_trace(&cansim_trace_blf::BlfCodec, SOURCE).unwrap();
    let frames = vec![seed.records[3].clone(); 64];
    let data = cansim_trace_blf::BlfCodec.write_frames(&frames).unwrap();
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner, false).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let response = client
        .call_tool(
            "cansim_blf_inspect",
            &args(json!({"data_base64":STANDARD.encode(data)})),
        )
        .unwrap();
    assert_eq!(
        response["structuredContent"]["frames"]
            .as_array()
            .unwrap()
            .len(),
        64
    );
    assert_eq!(
        response["structuredContent"]["frames"][63]["source"]["object_index"],
        64
    );
    assert!(serde_json::to_vec(&response).unwrap().len() < 262144);
    bridge.close().unwrap();
}

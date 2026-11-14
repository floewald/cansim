use cansim_application::SharedVirtualWorkspace;
use cansim_automation::{DesktopBridge, DesktopClient};
use serde_json::{Value, json, value::RawValue};
use std::sync::{Arc, Mutex};
const SOURCE: &str = include_str!("../../../examples/capture-workspace/c5-receive.json");
fn args(v: Value) -> Box<RawValue> {
    RawValue::from_string(v.to_string()).unwrap()
}
#[test]
fn real_c5_provider_and_read_only_bridge_inspect_all_policies_without_installing_or_granting() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    for policy in [
        "read_only",
        "one_capture_per_approval",
        "selected_channel_until_revoked",
    ] {
        let source = SOURCE.replace("read_only", policy);
        let actual = client
            .call_tool(
                "cansim_capture_workspace_inspect",
                &args(json!({"document":source})),
            )
            .unwrap();
        let r = &actual["structuredContent"];
        assert_eq!(
            *r,
            cansim_automation::inspect_capture_workspace_json(&source).unwrap()
        );
        assert_eq!(r["policy"], policy);
        assert_eq!(r["grants_hardware_access"], false);
        assert_eq!(r["installed"], false);
        assert_eq!(r["scope"], "document_only");
        assert_eq!(r["target"]["data_bitrate_bps"], 2_000_000);
        let canonical = r["document"].as_str().unwrap();
        assert_eq!(
            cansim_automation::inspect_capture_workspace_json(canonical).unwrap(),
            *r
        );
    }
    for bad in [
        SOURCE.replace("2000000", "1000000"),
        SOURCE.replace("500000", "250000"),
        SOURCE.replace("esp32-c5-wire3-rx", "esp32-serial"),
        SOURCE.replace("\"channel\": 0", "\"channel\": 1"),
        SOURCE.replace(
            "\"data_bitrate_bps\": 2000000",
            "\"data_bitrate_bps\": null",
        ),
        SOURCE.replace(
            "\"physical_capture\": \"read_only\"",
            "\"physical_capture\": \"read_only\", \"enabled\": true",
        ),
        format!("{SOURCE}{}", " ".repeat(8192)),
    ] {
        assert_eq!(
            client
                .call_tool(
                    "cansim_capture_workspace_inspect",
                    &args(json!({"document":bad}))
                )
                .unwrap()["isError"],
            true
        );
    }
    assert!(
        client
            .call_tool(
                "cansim_capture_workspace_inspect",
                &args(json!({"document":SOURCE,"enable":true}))
            )
            .is_err()
    );
    assert_eq!(owner.lock().unwrap().revision(), 0);
    assert!(owner.lock().unwrap().current().is_err());
    bridge.close().unwrap();
    assert!(
        client
            .call_tool(
                "cansim_capture_workspace_inspect",
                &args(json!({"document":SOURCE}))
            )
            .is_err()
    );
}

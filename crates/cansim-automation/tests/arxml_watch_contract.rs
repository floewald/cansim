use cansim_application::{
    SharedVirtualWorkspace, VirtualAutomationOperation, prepare_virtual_arxml,
};
use cansim_automation::{DesktopBridge, DesktopClient, McpServer};
use serde_json::{Value, json, value::RawValue};
use std::sync::{Arc, Mutex};
fn args(v: Value) -> Box<RawValue> {
    RawValue::from_string(v.to_string()).unwrap()
}
#[test]
fn read_only_watch_preserves_bound_identity_values_and_revocation() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let definition = cansim_workspace_local::parse_motor_workspace_json(include_bytes!(
        "../../../examples/motor-workspace/servo.workspace.json"
    ))
    .unwrap();
    let ready = owner.lock().unwrap().open(definition, Some(0)).unwrap();
    let xml = include_str!("../../../examples/arxml/virtual-servo.arxml");
    let selected = owner
        .lock()
        .unwrap()
        .install_arxml(
            ready.token,
            ready.revision,
            0,
            prepare_virtual_arxml(xml).unwrap(),
        )
        .unwrap();
    let mut bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let token = format!("{}:{}", ready.instance_id, ready.token);
    let request = |rev: u64, selection: u64| json!({"session_token":token,"expected_revision":rev.to_string(),"expected_selection_revision":selection.to_string()});
    let response = client
        .call_tool(
            "cansim_arxml_watch",
            &args(request(ready.revision, selected.revision)),
        )
        .unwrap();
    assert_eq!(response["isError"], false, "{response}");
    let content = &response["structuredContent"];
    assert_eq!(content["session_token"], token);
    assert_eq!(
        content["definition_digest"],
        selected.digest.clone().unwrap()
    );
    let item = content["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["signal_name"] == "ModelPosition")
        .unwrap();
    assert_eq!(item["identifier"], 0x101);
    assert_eq!(item["frame_form"], "classic_data");
    assert!(item["sample"].is_null());
    let started = owner
        .lock()
        .unwrap()
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    let action = owner
        .lock()
        .unwrap()
        .control(
            ready.token,
            Some(started.revision),
            VirtualAutomationOperation::Action {
                action_id: "high".into(),
            },
        )
        .unwrap();
    let after = owner
        .lock()
        .unwrap()
        .control(
            ready.token,
            Some(action.revision),
            VirtualAutomationOperation::Advance { delta_ms: 100 },
        )
        .unwrap();
    let stale = client
        .call_tool(
            "cansim_arxml_watch",
            &args(request(ready.revision, selected.revision)),
        )
        .unwrap();
    assert_eq!(stale["isError"], true);
    let response = client
        .call_tool(
            "cansim_arxml_watch",
            &args(request(after.revision, selected.revision)),
        )
        .unwrap();
    assert_eq!(response["isError"], false);
    let content = &response["structuredContent"];
    let item = content["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["message_name"] == "ServoStatus" && v["signal_name"] == "ModelPosition")
        .unwrap();
    assert_eq!(item["sample"]["raw_value"], "10");
    assert_eq!(item["sample"]["physical_value"]["display"], "1");
    assert_eq!(item["sample"]["physical_value"]["unit"], "%");
    assert_eq!(
        item["sample"]["sequence"],
        after
            .state
            .latest_status
            .as_ref()
            .unwrap()
            .raw_sequence
            .to_string()
    );
    assert_eq!(item["sample"]["capture_point"], "virtual_bus_monitor");
    assert_eq!(item["sample"]["provenance"]["kind"], "virtual_actor");
    assert!(item["sample"]["frame"]["data"].as_array().is_some());
    // Conservative full bridge envelope: 16 signals, maximum escaped names,
    // labels and units, full FD payloads and a rejection per signal, even
    // though several of these maxima cannot coexist in the same definition.
    let mut max_sample = item["sample"].clone();
    max_sample["enum_label"] = json!("\"".repeat(64));
    max_sample["physical_value"] = json!({"numerator":"-65536000000","denominator":"1000000","display":"9".repeat(40),"unit":"\"".repeat(32)});
    max_sample["frame"]["data"] = json!(vec![255; 16]);
    max_sample["frame"]["frame_form"] = json!("fd_data");
    for field in ["sequence", "at_ns", "endpoint", "caused_by_tx"] {
        max_sample[field] = json!(u64::MAX.to_string());
    }
    max_sample["provenance"]["id"] = json!(u64::MAX.to_string());
    let mut max_rejection = max_sample.clone();
    max_rejection["reason"] = json!("r".repeat(128));
    let max_item = json!({"identifier":2047,"frame_form":"fd_data","message_name":"M".repeat(64),"signal_name":"S".repeat(64),"sample":max_sample,"later_rejection":max_rejection});
    let mut max_content = content.clone();
    max_content["items"] = json!(vec![max_item; 16]);
    max_content["channel_path"] = json!("P".repeat(512));
    max_content["session_token"] = json!("T".repeat(128));
    for field in [
        "session_revision",
        "selection_revision",
        "virtual_time_ns",
        "omitted_observations",
    ] {
        max_content[field] = json!(u64::MAX.to_string());
    }
    let max_reply = json!({"content":[{"type":"text","text":max_content.to_string()}],"structuredContent":max_content,"isError":false});
    let max_bytes = serde_json::to_vec(&json!({"kind":"Ok","value":max_reply}))
        .unwrap()
        .len()
        + 1;
    assert!(
        max_bytes <= 262_144,
        "watch reply exceeded private bridge bound: {max_bytes}"
    );
    assert_eq!(owner.lock().unwrap().current().unwrap(), after);
    let mut mcp = McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
    let call = |s: &mut McpServer, v: Value| s.handle_line(&serde_json::to_vec(&v).unwrap());
    call(&mut mcp,json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"watch","version":"1"}}})).unwrap();
    call(
        &mut mcp,
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    );
    let result=call(&mut mcp,json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_arxml_watch","arguments":request(after.revision,selected.revision)}})).unwrap();
    assert_eq!(result["result"], response);
    let flags = result["result"]["structuredContent"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|value| {
            value["message_name"] == "ServoCommand" && value["signal_name"] == "CommandFlags"
        })
        .unwrap();
    let original = after
        .state
        .observations
        .iter()
        .find(|row| row.observation.frame().identifier().raw() == 0x100)
        .unwrap();
    assert_eq!(flags["sample"]["sequence"], original.sequence.to_string());
    assert_eq!(flags["sample"]["raw_value"], "1");
    assert_eq!(flags["sample"]["enum_label"], "Enable command");
    assert_eq!(
        flags["sample"]["frame"]["data"],
        json!(original.observation.frame().payload().unwrap())
    );
    let changed = owner
        .lock()
        .unwrap()
        .install_arxml(
            ready.token,
            after.revision,
            selected.revision,
            prepare_virtual_arxml(&format!("{xml}\n")).unwrap(),
        )
        .unwrap();
    assert_eq!(
        client
            .call_tool(
                "cansim_arxml_watch",
                &args(request(after.revision, selected.revision))
            )
            .unwrap()["isError"],
        true
    );
    assert_ne!(changed.digest, selected.digest);
    assert_eq!(owner.lock().unwrap().current().unwrap(), after);
    bridge.close().unwrap();
    assert!(
        client
            .call_tool(
                "cansim_arxml_watch",
                &args(request(after.revision, changed.revision))
            )
            .is_err()
    );
}

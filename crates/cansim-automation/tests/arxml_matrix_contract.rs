use cansim_application::BackgroundVirtualWorkspace;
use cansim_automation::{DesktopBridge, DesktopClient, McpServer};
use serde_json::{Value, json, value::RawValue};
use std::sync::{Arc, Mutex};

fn raw(value: Value) -> Box<RawValue> {
    RawValue::from_string(value.to_string()).unwrap()
}

#[test]
fn read_only_bridge_inspects_inline_matrix_without_changing_owner() {
    let mut runtime = BackgroundVirtualWorkspace::default();
    let definition = cansim_workspace_local::parse_motor_workspace_json(include_bytes!(
        "../../../examples/motor-workspace/servo.workspace.json"
    ))
    .unwrap();
    let ready = runtime.open(definition, Some(0)).unwrap();
    let owner = Arc::new(Mutex::new(runtime));
    let mut bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let xml = include_str!("../../../examples/arxml/virtual-servo.arxml");
    let reply = client
        .call_tool("cansim_arxml_matrix_inspect", &raw(json!({"document":xml})))
        .unwrap();
    assert_eq!(reply["isError"], false, "{reply}");
    let result = &reply["structuredContent"];
    let matrix = cansim_application::inspect_arxml_matrix(xml).unwrap();
    let expected = json!({"profile":matrix.profile,"source_digest":matrix.source_digest,
        "channel":{"name":matrix.channel.name,"path":matrix.channel.path,
            "messages":matrix.channel.messages.iter().map(|message|json!({
                "name":message.name,"identifier":message.identifier,"payload_length":message.payload_length,
                "signals":message.signals.iter().map(|signal|json!({"name":signal.name,
                    "start_bit":signal.start_bit,"bit_length":signal.bit_length,"encoding":signal.encoding,
                    "raw_minimum":signal.raw_minimum,"raw_maximum":signal.raw_maximum})).collect::<Vec<_>>()
            })).collect::<Vec<_>>()}});
    assert_eq!(*result, expected);
    // A UTF-8 BOM is part of the inspected source identity, even when XML
    // parsing produces the same definitions as the unprefixed document.
    let bom_source = format!("\u{feff}{xml}");
    let bom_matrix = cansim_application::inspect_arxml_matrix(&bom_source).unwrap();
    let bom_reply = client
        .call_tool(
            "cansim_arxml_matrix_inspect",
            &raw(json!({"document":bom_source})),
        )
        .unwrap();
    assert_eq!(bom_reply["isError"], false, "{bom_reply}");
    assert_eq!(
        bom_reply["structuredContent"]["source_digest"],
        bom_matrix.source_digest
    );
    assert_ne!(
        bom_reply["structuredContent"]["source_digest"],
        result["source_digest"]
    );
    assert_eq!(bom_reply["structuredContent"]["channel"], result["channel"]);
    assert_eq!(result["profile"], "cansim-arxml-can-v1");
    assert_eq!(
        result["channel"]["path"],
        "/Clusters/VirtualServo/VirtualCAN"
    );
    assert!(result["channel"]["messages"].as_array().unwrap().len() > 1);
    assert_eq!(
        serde_json::from_str::<Value>(reply["content"][0]["text"].as_str().unwrap()).unwrap(),
        *result
    );
    let malformed = client
        .call_tool(
            "cansim_arxml_matrix_inspect",
            &raw(json!({"document":"<AUTOSAR>"})),
        )
        .unwrap();
    assert_eq!(malformed["isError"], true);
    let unsupported_unit = xml.replacen(
        "<LENGTH>16</LENGTH>",
        "<LENGTH>16</LENGTH><UNIT-REF DEST=\"UNIT\">/Units/Rpm</UNIT-REF>",
        1,
    );
    let unsupported = client
        .call_tool(
            "cansim_arxml_matrix_inspect",
            &raw(json!({"document":unsupported_unit})),
        )
        .unwrap();
    assert_eq!(unsupported["isError"], true);
    let too_large = client
        .call_tool(
            "cansim_arxml_matrix_inspect",
            &raw(json!({"document":"x".repeat(32769)})),
        )
        .unwrap();
    assert_eq!(too_large["isError"], true);
    let too_many_utf8_bytes = client
        .call_tool(
            "cansim_arxml_matrix_inspect",
            &raw(json!({"document":"é".repeat(16385)})),
        )
        .unwrap();
    assert_eq!(too_many_utf8_bytes["isError"], true);
    assert!(
        client
            .call_tool(
                "cansim_arxml_matrix_inspect",
                &raw(json!({"path":"/tmp/matrix.arxml"}))
            )
            .is_err()
    );
    assert!(client.call_tool("cansim_virtual_start", &raw(json!({"session_token":ready.token.to_string(),"expected_revision":ready.revision.to_string()}))).is_err());
    let after = owner.lock().unwrap().current().unwrap();
    assert_eq!(after.revision, ready.revision);
    assert_eq!(after.token, ready.token);
    assert_eq!(owner.lock().unwrap().arxml_selection().unwrap().revision, 0);
    let mut mcp = McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
    let request = |server: &mut McpServer, value: Value| {
        server.handle_line(&serde_json::to_vec(&value).unwrap())
    };
    request(&mut mcp, json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"matrix-composition","version":"1"}}})).unwrap();
    assert!(
        request(
            &mut mcp,
            json!({"jsonrpc":"2.0","method":"notifications/initialized"})
        )
        .is_none()
    );
    let through_mcp = request(&mut mcp, json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_arxml_matrix_inspect","arguments":{"document":xml}}})).unwrap();
    assert_eq!(through_mcp["result"]["structuredContent"], expected);
    bridge.close().unwrap();
    assert!(
        client
            .call_tool("cansim_arxml_matrix_inspect", &raw(json!({"document":xml})))
            .is_err()
    );
}

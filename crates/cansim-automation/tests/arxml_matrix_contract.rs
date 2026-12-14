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
                "name":message.name,"identifier":message.identifier,"payload_length":message.payload_length,"frame_form":message.frame_form,
                "signals":message.signals.iter().map(|signal|json!({"name":signal.name,
                    "start_bit":signal.start_bit,"bit_length":signal.bit_length,"encoding":signal.encoding,
                    "raw_minimum":signal.raw_minimum,"raw_maximum":signal.raw_maximum,
                    "named_values":signal.named_values.iter().map(|value|json!({"raw_value":value.raw_value,"label":value.label})).collect::<Vec<_>>(),
                    "conversion":signal.conversion.as_ref().map(|c|json!({"offset_numerator":c.offset_numerator.to_string(),"factor_numerator":c.factor_numerator.to_string(),"denominator":c.denominator.to_string(),"unit":c.unit}))
                })).collect::<Vec<_>>()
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
    let position = result["channel"]["messages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|message| message["signals"].as_array().unwrap())
        .find(|signal| signal["name"] == "ModelPosition")
        .unwrap();
    assert_eq!(
        position["conversion"],
        json!({"offset_numerator":"0","factor_numerator":"1","denominator":"10","unit":"%"})
    );
    let flags = result["channel"]["messages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|message| message["signals"].as_array().unwrap())
        .find(|signal| signal["name"] == "CommandFlags")
        .unwrap();
    assert_eq!(
        flags["named_values"],
        json!([
            {"raw_value":0,"label":"Disabled command"},
            {"raw_value":1,"label":"Enable command"}
        ])
    );
    assert_eq!(
        result["channel"]["path"],
        "/Clusters/VirtualServo/VirtualCAN"
    );
    assert!(result["channel"]["messages"].as_array().unwrap().len() > 1);
    assert_eq!(
        serde_json::from_str::<Value>(reply["content"][0]["text"].as_str().unwrap()).unwrap(),
        *result
    );
    let wide_xml = include_str!("../../../examples/arxml/wide-fd-matrix.arxml");
    let wide_reply = client
        .call_tool(
            "cansim_arxml_matrix_inspect",
            &raw(json!({"document":wide_xml})),
        )
        .unwrap();
    assert_eq!(wide_reply["isError"], false, "{wide_reply}");
    let wide_message = &wide_reply["structuredContent"]["channel"]["messages"][0];
    assert_eq!(wide_message["payload_length"], 64);
    assert_eq!(wide_message["frame_form"], "fd_data");
    assert_eq!(wide_message["signals"][0]["start_bit"], 496);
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
    let unsupported_interval = xml.replacen(
        "<UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">0</UPPER-LIMIT>",
        "<UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">2</UPPER-LIMIT>",
        1,
    );
    let interval = client
        .call_tool(
            "cansim_arxml_matrix_inspect",
            &raw(json!({"document":unsupported_interval})),
        )
        .unwrap();
    assert_eq!(interval["isError"], true);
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

#[test]
fn maximum_named_value_projection_fits_private_bridge_envelope() {
    // Conservatively maximize message and signal names, channel path, numeric
    // fields, and the total entry/label limits. Quote characters maximize
    // JSON escaping in both structured content and its nested text fallback.
    let signals = (0..16)
        .map(|_| json!({"name":"S".repeat(64),"start_bit":63,"bit_length":16,
            "encoding":"unsigned-little-endian","raw_minimum":0,"raw_maximum":65535,
            "named_values":(0..4).map(|n|json!({"raw_value":65535-n,"label":"\"".repeat(32)})).collect::<Vec<_>>()
        }))
        .collect::<Vec<_>>();
    let messages = signals
        .into_iter()
        .map(|signal| {
            json!({"name":"M".repeat(64),
        "identifier":2047,"payload_length":8,"signals":[signal]})
        })
        .collect::<Vec<_>>();
    let content = json!({"profile":"cansim-arxml-can-v1","source_digest":"f".repeat(64),
        "channel":{"name":"C".repeat(64),"path":"P".repeat(512),"messages":messages}});
    let reply = json!({"content":[{"type":"text","text":content.to_string()}],
        "structuredContent":content,"isError":false});
    let framed = json!({"kind":"Ok","value":reply});
    assert!(serde_json::to_vec(&framed).unwrap().len() < 262_144);
}

#[test]
fn maximum_accepted_named_values_cross_the_real_read_only_bridge() {
    let mut document = include_str!("../../../examples/arxml/virtual-servo.arxml").to_owned();
    let position = document
        .find("<SHORT-NAME>ModelPosition</SHORT-NAME>\n          <PHYSICAL-PROPS>")
        .unwrap();
    let props_start = position + document[position..].find("<PHYSICAL-PROPS>").unwrap();
    let props_end = props_start
        + document[props_start..].find("</PHYSICAL-PROPS>").unwrap()
        + "</PHYSICAL-PROPS>".len();
    document.replace_range(props_start..props_end, "");
    for name in ["LinearMethods", "Units"] {
        let start = document
            .find(&format!(
                "<AR-PACKAGE>\n      <SHORT-NAME>{name}</SHORT-NAME>"
            ))
            .unwrap();
        let end = start + document[start..].find("</AR-PACKAGE>").unwrap() + "</AR-PACKAGE>".len();
        document.replace_range(start..end, "");
    }
    let method_ref = "<PHYSICAL-PROPS><SW-DATA-DEF-PROPS-VARIANTS><SW-DATA-DEF-PROPS-CONDITIONAL><COMPU-METHOD-REF DEST=\"COMPU-METHOD\">/CompuMethods/CommandState</COMPU-METHOD-REF></SW-DATA-DEF-PROPS-CONDITIONAL></SW-DATA-DEF-PROPS-VARIANTS></PHYSICAL-PROPS>";
    for name in [
        "CommandTarget",
        "ModelPosition",
        "ReportedTarget",
        "StatusFlags",
        "Counter",
        "MovementRateTicksPerSecond",
        "CrossByteValue",
    ] {
        let anchor = format!("<SYSTEM-SIGNAL>\n          <SHORT-NAME>{name}</SHORT-NAME>");
        assert!(document.contains(&anchor));
        document = document.replacen(&anchor, &format!("{anchor}{method_ref}"), 1);
    }
    let scales = (0..8).map(|i|format!("<COMPU-SCALE><LOWER-LIMIT INTERVAL-TYPE=\"CLOSED\">{i}</LOWER-LIMIT><UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">{i}</UPPER-LIMIT><COMPU-CONST><VT>{i}{}</VT></COMPU-CONST></COMPU-SCALE>", "x".repeat(31))).collect::<String>();
    let start = document.find("<COMPU-SCALES>").unwrap() + "<COMPU-SCALES>".len();
    let end = document.find("</COMPU-SCALES>").unwrap();
    document.replace_range(start..end, &scales);

    let owner = Arc::new(Mutex::new(BackgroundVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let reply = client
        .call_tool(
            "cansim_arxml_matrix_inspect",
            &raw(json!({"document":document})),
        )
        .unwrap();
    assert_eq!(reply["isError"], false, "{reply}");
    let entries = reply["structuredContent"]["channel"]["messages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|message| message["signals"].as_array().unwrap())
        .flat_map(|signal| signal["named_values"].as_array().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), 64);
    assert_eq!(
        entries
            .iter()
            .map(|entry| entry["label"].as_str().unwrap().len())
            .sum::<usize>(),
        2048
    );
    assert!(
        serde_json::to_vec(&json!({"kind":"Ok","value":reply}))
            .unwrap()
            .len()
            < 262_144
    );
    assert!(owner.lock().unwrap().current().is_err());
    bridge.close().unwrap();
}

use cansim_application::{BackgroundVirtualWorkspace, VirtualAutomationOperation};
use cansim_automation::{DesktopBridge, DesktopClient, McpServer};
use serde_json::{Value, json, value::RawValue};
use std::sync::{Arc, Mutex};

fn raw(value: Value) -> Box<RawValue> {
    RawValue::from_string(value.to_string()).unwrap()
}
fn call(client: &mut DesktopClient, name: &str, args: Value) -> Value {
    let reply = client.call_tool(name, &raw(args)).unwrap();
    assert_eq!(reply["isError"], false, "{reply}");
    assert_eq!(
        serde_json::from_str::<Value>(reply["content"][0]["text"].as_str().unwrap()).unwrap(),
        reply["structuredContent"]
    );
    reply["structuredContent"].clone()
}

#[test]
fn attached_client_selects_and_reads_the_same_original_virtual_observations() {
    let mut runtime = BackgroundVirtualWorkspace::default();
    let definition = cansim_workspace_local::parse_motor_workspace_json(include_bytes!(
        "../../../examples/motor-workspace/servo.workspace.json"
    ))
    .unwrap();
    let ready = runtime.open(definition, Some(0)).unwrap();
    let owner = Arc::new(Mutex::new(runtime));
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let state = call(&mut client, "cansim_session_inspect", json!({}));
    let token = state["session_token"].as_str().unwrap();
    let initial = call(&mut client, "cansim_arxml_inspect", json!({}));
    assert_eq!(initial["selection_revision"], "0");
    let xml = include_str!("../../../examples/arxml/virtual-servo.arxml");
    let selection = call(
        &mut client,
        "cansim_arxml_select",
        json!({"document":xml,"session_token":token,"expected_revision":state["revision"],"expected_selection_revision":"0"}),
    );
    assert_eq!(selection["selection_revision"], "1");
    assert_eq!(
        selection["channel_path"],
        "/Clusters/VirtualServo/VirtualCAN"
    );
    assert_eq!(
        owner
            .lock()
            .unwrap()
            .arxml_selection()
            .unwrap()
            .digest
            .as_deref(),
        selection["digest"].as_str()
    );
    let stale = client.call_tool("cansim_arxml_select", &raw(json!({"document":xml,"session_token":token,"expected_revision":state["revision"],"expected_selection_revision":"0"}))).unwrap();
    assert_eq!(stale["isError"], true);
    let mut engine = owner.lock().unwrap();
    let started = engine
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    let action = engine
        .control(
            ready.token,
            Some(started.revision),
            VirtualAutomationOperation::Action {
                action_id: "high".into(),
            },
        )
        .unwrap();
    let after = engine
        .control(
            ready.token,
            Some(action.revision),
            VirtualAutomationOperation::Advance { delta_ms: 100 },
        )
        .unwrap();
    let desktop = engine.project_arxml().unwrap();
    drop(engine);
    let api = call(&mut client, "cansim_arxml_decode", json!({}));
    assert_eq!(api["instance_id"], desktop.instance_id);
    assert_eq!(api["session_token"], token);
    assert_eq!(api["session_revision"], after.revision.to_string());
    assert_eq!(api["definition_digest"], desktop.definition_digest);
    let seq = after.state.latest_status.unwrap().raw_sequence.to_string();
    let row = api["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["sequence"] == seq)
        .unwrap();
    assert_eq!(row["at_ns"], "100000000");
    let source = desktop
        .rows
        .iter()
        .find(|row| row.source.sequence.to_string() == seq)
        .unwrap();
    assert_eq!(row["capture_point"], "virtual_bus_monitor");
    assert_eq!(row["provenance"]["kind"], "virtual_actor");
    assert_eq!(
        row["caused_by_tx"].as_str(),
        source
            .source
            .observation
            .caused_by_tx()
            .map(|id| id.value().to_string())
            .as_deref()
    );
    assert!(
        row["decode"]["samples"]
            .as_array()
            .unwrap()
            .iter()
            .any(
                |s| api["signal_names"][s["signal_index"].as_u64().unwrap() as usize]
                    == "ReportedTarget"
                    && s["raw_value"] == "600"
            )
    );
    let position = row["decode"]["samples"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| {
            api["signal_names"][s["signal_index"].as_u64().unwrap() as usize] == "ModelPosition"
        })
        .unwrap();
    assert_eq!(position["raw_value"], "10");
    assert_eq!(position["physical_value"]["numerator"], "1");
    assert_eq!(position["physical_value"]["denominator"], "1");
    assert_eq!(position["physical_value"]["display"], "1");
    assert_eq!(
        api["unit_catalog"][position["physical_value"]["unit_index"].as_u64().unwrap() as usize],
        "%"
    );
    assert_eq!(
        owner.lock().unwrap().current().unwrap().revision,
        after.revision
    );
    // Exercise the actual MCP dispatcher attached through the private socket,
    // not just the bridge tool implementation.
    let mut mcp = McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
    let request = |server: &mut McpServer, value: Value| {
        server.handle_line(&serde_json::to_vec(&value).unwrap())
    };
    request(&mut mcp, json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"arxml-composition","version":"1"}}})).unwrap();
    assert!(
        request(
            &mut mcp,
            json!({"jsonrpc":"2.0","method":"notifications/initialized"})
        )
        .is_none()
    );
    let mcp_reply = request(&mut mcp, json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_arxml_decode","arguments":{}}})).unwrap();
    assert_eq!(mcp_reply["result"]["structuredContent"], api);
    bridge.close().unwrap();
    assert!(
        client
            .call_tool("cansim_arxml_decode", &raw(json!({})))
            .is_err()
    );
    assert!(client.call_tool("cansim_arxml_select", &raw(json!({"document":xml,"session_token":token,"expected_revision":after.revision.to_string(),"expected_selection_revision":"1"}))).is_err());
    assert_eq!(
        owner.lock().unwrap().current().unwrap().revision,
        after.revision
    );
    assert_eq!(owner.lock().unwrap().arxml_selection().unwrap().revision, 1);
    drop(client);
    let mut readonly_bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut readonly =
        DesktopClient::connect(&readonly_bridge.endpoint(), readonly_bridge.token()).unwrap();
    assert_eq!(
        call(&mut readonly, "cansim_arxml_inspect", json!({}))["digest"],
        selection["digest"]
    );
    assert!(
        readonly
            .call_tool("cansim_arxml_select", &raw(json!({})))
            .is_err()
    );
    assert!(
        readonly
            .call_tool("cansim_arxml_clear", &raw(json!({})))
            .is_err()
    );
    readonly_bridge.close().unwrap();
}

#[test]
fn maximum_retained_trace_with_maximum_signal_names_fits_bridge_reply() {
    let mut mappings = String::new();
    let mut signals = String::new();
    let mut systems = String::new();
    for bit in 0..16 {
        let name = format!("S{bit:02}{}", "x".repeat(61));
        let start = bit * 4;
        mappings.push_str(&format!("<I-SIGNAL-TO-I-PDU-MAPPING><SHORT-NAME>M{bit}</SHORT-NAME><I-SIGNAL-REF DEST=\"I-SIGNAL\">/Signals/{name}</I-SIGNAL-REF><PACKING-BYTE-ORDER>MOST-SIGNIFICANT-BYTE-LAST</PACKING-BYTE-ORDER><START-POSITION>{start}</START-POSITION></I-SIGNAL-TO-I-PDU-MAPPING>"));
        signals.push_str(&format!("<I-SIGNAL><SHORT-NAME>{name}</SHORT-NAME><LENGTH>4</LENGTH><NETWORK-REPRESENTATION-PROPS><SW-DATA-DEF-PROPS-VARIANTS><SW-DATA-DEF-PROPS-CONDITIONAL><BASE-TYPE-REF DEST=\"SW-BASE-TYPE\">/Types/U8</BASE-TYPE-REF></SW-DATA-DEF-PROPS-CONDITIONAL></SW-DATA-DEF-PROPS-VARIANTS></NETWORK-REPRESENTATION-PROPS><SYSTEM-SIGNAL-REF DEST=\"SYSTEM-SIGNAL\">/SystemSignals/{name}</SYSTEM-SIGNAL-REF></I-SIGNAL>"));
        systems.push_str(&format!(
            "<SYSTEM-SIGNAL><SHORT-NAME>{name}</SHORT-NAME><PHYSICAL-PROPS><SW-DATA-DEF-PROPS-VARIANTS><SW-DATA-DEF-PROPS-CONDITIONAL><COMPU-METHOD-REF DEST=\"COMPU-METHOD\">/Methods/Table</COMPU-METHOD-REF></SW-DATA-DEF-PROPS-CONDITIONAL></SW-DATA-DEF-PROPS-VARIANTS></PHYSICAL-PROPS></SYSTEM-SIGNAL>"
        ));
    }
    // Four 32-byte labels reused by 16 signals reach the parser's limits of
    // 64 projected entries and 2048 label bytes. Quotes stress nested JSON.
    let scales = (0..4).map(|i| format!("<COMPU-SCALE><LOWER-LIMIT INTERVAL-TYPE=\"CLOSED\">{i}</LOWER-LIMIT><UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">{i}</UPPER-LIMIT><COMPU-CONST><VT>{i}{}</VT></COMPU-CONST></COMPU-SCALE>", "\"".repeat(31))).collect::<String>();
    let xml = format!(
        r#"<AUTOSAR xmlns="http://autosar.org/schema/r4.0" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:schemaLocation="http://autosar.org/schema/r4.0 AUTOSAR_00046.xsd"><AR-PACKAGES>
    <AR-PACKAGE><SHORT-NAME>Clusters</SHORT-NAME><ELEMENTS><CAN-CLUSTER><SHORT-NAME>C</SHORT-NAME><CAN-CLUSTER-VARIANTS><CAN-CLUSTER-CONDITIONAL><PHYSICAL-CHANNELS><CAN-PHYSICAL-CHANNEL><SHORT-NAME>Bus</SHORT-NAME><FRAME-TRIGGERINGS><CAN-FRAME-TRIGGERING><SHORT-NAME>T</SHORT-NAME><FRAME-REF DEST="CAN-FRAME">/Frames/Status</FRAME-REF><CAN-ADDRESSING-MODE>STANDARD</CAN-ADDRESSING-MODE><IDENTIFIER>257</IDENTIFIER></CAN-FRAME-TRIGGERING></FRAME-TRIGGERINGS></CAN-PHYSICAL-CHANNEL></PHYSICAL-CHANNELS></CAN-CLUSTER-CONDITIONAL></CAN-CLUSTER-VARIANTS></CAN-CLUSTER></ELEMENTS></AR-PACKAGE>
    <AR-PACKAGE><SHORT-NAME>Frames</SHORT-NAME><ELEMENTS><CAN-FRAME><SHORT-NAME>Status</SHORT-NAME><FRAME-LENGTH>8</FRAME-LENGTH><PDU-TO-FRAME-MAPPINGS><PDU-TO-FRAME-MAPPING><SHORT-NAME>Mapping</SHORT-NAME><PACKING-BYTE-ORDER>MOST-SIGNIFICANT-BYTE-LAST</PACKING-BYTE-ORDER><PDU-REF DEST="I-SIGNAL-I-PDU">/Pdus/P</PDU-REF><START-POSITION>0</START-POSITION></PDU-TO-FRAME-MAPPING></PDU-TO-FRAME-MAPPINGS></CAN-FRAME></ELEMENTS></AR-PACKAGE>
    <AR-PACKAGE><SHORT-NAME>Pdus</SHORT-NAME><ELEMENTS><I-SIGNAL-I-PDU><SHORT-NAME>P</SHORT-NAME><LENGTH>8</LENGTH><I-SIGNAL-TO-PDU-MAPPINGS>{mappings}</I-SIGNAL-TO-PDU-MAPPINGS></I-SIGNAL-I-PDU></ELEMENTS></AR-PACKAGE>
    <AR-PACKAGE><SHORT-NAME>Signals</SHORT-NAME><ELEMENTS>{signals}</ELEMENTS></AR-PACKAGE>
    <AR-PACKAGE><SHORT-NAME>SystemSignals</SHORT-NAME><ELEMENTS>{systems}</ELEMENTS></AR-PACKAGE>
    <AR-PACKAGE><SHORT-NAME>Types</SHORT-NAME><ELEMENTS><SW-BASE-TYPE><SHORT-NAME>U8</SHORT-NAME><CATEGORY>FIXED_LENGTH</CATEGORY><BASE-TYPE-SIZE>8</BASE-TYPE-SIZE><BASE-TYPE-ENCODING>NONE</BASE-TYPE-ENCODING></SW-BASE-TYPE></ELEMENTS></AR-PACKAGE><AR-PACKAGE><SHORT-NAME>Methods</SHORT-NAME><ELEMENTS><COMPU-METHOD><SHORT-NAME>Table</SHORT-NAME><CATEGORY>TEXTTABLE</CATEGORY><COMPU-INTERNAL-TO-PHYS><COMPU-SCALES>{scales}</COMPU-SCALES></COMPU-INTERNAL-TO-PHYS></COMPU-METHOD></ELEMENTS></AR-PACKAGE></AR-PACKAGES></AUTOSAR>"#
    );
    let xml = xml.replace("Status", &"S".repeat(64));
    let prepared = cansim_application::prepare_virtual_arxml(&xml).unwrap();
    let workspace = include_str!("../../../examples/motor-workspace/servo.workspace.json")
        .replace("\"status_period_ms\": 100", "\"status_period_ms\": 10");
    let definition =
        cansim_workspace_local::parse_motor_workspace_json(workspace.as_bytes()).unwrap();
    let mut runtime = BackgroundVirtualWorkspace::default();
    let ready = runtime.open(definition, Some(0)).unwrap();
    runtime
        .install_arxml(ready.token, ready.revision, 0, prepared)
        .unwrap();
    let started = runtime
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    runtime
        .control(
            ready.token,
            Some(started.revision),
            VirtualAutomationOperation::Advance { delta_ms: 910 },
        )
        .unwrap();
    let owner = Arc::new(Mutex::new(runtime));
    let mut bridge = DesktopBridge::start(owner, false).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let reply = client
        .call_tool("cansim_arxml_decode", &raw(json!({})))
        .unwrap();
    assert_eq!(reply["isError"], false);
    let rows = reply["structuredContent"]["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 64);
    let actual_catalog = reply["structuredContent"]["label_catalog"]
        .as_array()
        .unwrap();
    assert!(!actual_catalog.is_empty());
    assert!(
        actual_catalog
            .iter()
            .all(|item| item.as_str().unwrap().len() == 32)
    );
    let decoded = rows
        .iter()
        .find(|row| {
            row["decode"]["samples"]
                .as_array()
                .is_some_and(|samples| samples.len() == 16)
        })
        .unwrap();
    // The motor also emits heartbeats; conservatively synthesize an all-decoded
    // window from a real row to bound the serialized bridge envelope.
    let mut worst = decoded.clone();
    for field in ["sequence", "at_ns", "endpoint", "caused_by_tx"] {
        worst[field] = json!(u64::MAX.to_string());
    }
    worst["provenance"]["id"] = json!(u64::MAX.to_string());
    for sample in worst["decode"]["samples"].as_array_mut().unwrap() {
        // 16-bit is the largest value in the profile; use it even though
        // these 16 non-overlapping signals in this fixture are four-bit.
        sample["raw_value"] = json!("65535");
        sample["label_index"] = json!(63);
        sample["physical_value"] = json!({"numerator":"-65536000000","denominator":"1000000","display":"9".repeat(40),"unit_index":15});
    }
    let mut bounded = reply.clone();
    // Conservative envelope: 64 distinct labels with maximum total escaped
    // bytes, all samples labelled, maximum indices and maximum row identities.
    bounded["structuredContent"]["label_catalog"] = json!(
        (0..64)
            .map(|i| format!("{i:02}{}", "\"".repeat(30)))
            .collect::<Vec<_>>()
    );
    bounded["structuredContent"]["unit_catalog"] =
        json!((0..16).map(|_| "\"".repeat(32)).collect::<Vec<_>>());
    bounded["structuredContent"]["rows"] = json!(vec![worst; 64]);
    bounded["structuredContent"]["channel_path"] = json!("P".repeat(512));
    for field in [
        "session_revision",
        "selection_revision",
        "virtual_time_ns",
        "omitted_observations",
    ] {
        bounded["structuredContent"][field] = json!(u64::MAX.to_string());
    }
    let framed = json!({"kind":"OkCompact", "value":bounded["structuredContent"]});
    // Deliberately overcount: all 64 rows contain 16 converted AND labelled
    // samples, maximum escaped catalogue sizes, maximum row identities, a
    // 40-character display (longer than this profile can produce), and the
    // bridge newline. The private compact wire transmits this object once;
    // DesktopClient reconstructs the normal duplicated public MCP result.
    let conservative_bytes = serde_json::to_vec(&framed).unwrap().len() + 1;
    assert!(
        conservative_bytes <= 262_144,
        "conservative reply was {conservative_bytes} bytes"
    );
    bridge.close().unwrap();

    // Turn the same maximum 16-signal layout into an accepted LINEAR source.
    // A 32-byte quote unit stresses both private and public JSON escaping.
    let linear_scales = "<COMPU-SCALE><COMPU-RATIONAL-COEFFS><COMPU-NUMERATOR><V>-1000000</V><V>1000000</V></COMPU-NUMERATOR><COMPU-DENOMINATOR><V>524288</V></COMPU-DENOMINATOR></COMPU-RATIONAL-COEFFS></COMPU-SCALE>";
    let linear_xml = xml.replace("<CATEGORY>TEXTTABLE</CATEGORY>", "<CATEGORY>LINEAR</CATEGORY><UNIT-REF DEST=\"UNIT\">/Units/U</UNIT-REF>")
        .replace(&scales, linear_scales)
        .replace("</AR-PACKAGES>", &format!("<AR-PACKAGE><SHORT-NAME>Units</SHORT-NAME><ELEMENTS><UNIT><SHORT-NAME>U</SHORT-NAME><DISPLAY-NAME>{}</DISPLAY-NAME></UNIT></ELEMENTS></AR-PACKAGE></AR-PACKAGES>", "&quot;".repeat(32)));
    let prepared = cansim_application::prepare_virtual_arxml(&linear_xml).unwrap();
    let definition =
        cansim_workspace_local::parse_motor_workspace_json(workspace.as_bytes()).unwrap();
    let mut runtime = BackgroundVirtualWorkspace::default();
    let ready = runtime.open(definition, Some(0)).unwrap();
    runtime
        .install_arxml(ready.token, ready.revision, 0, prepared)
        .unwrap();
    let started = runtime
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    runtime
        .control(
            ready.token,
            Some(started.revision),
            VirtualAutomationOperation::Advance { delta_ms: 910 },
        )
        .unwrap();
    let owner = Arc::new(Mutex::new(runtime));
    let mut bridge = DesktopBridge::start(owner, false).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let reply = client
        .call_tool("cansim_arxml_decode", &raw(json!({})))
        .unwrap();
    assert_eq!(reply["isError"], false, "{reply}");
    let content = &reply["structuredContent"];
    assert_eq!(content["rows"].as_array().unwrap().len(), 64);
    assert_eq!(content["unit_catalog"], json!(["\"".repeat(32)]));
    let converted = content["rows"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|row| row["decode"]["samples"].as_array().into_iter().flatten())
        .filter(|sample| sample.get("physical_value").is_some())
        .count();
    assert!(converted >= 1000, "only {converted} converted samples");
    assert_eq!(
        serde_json::from_str::<Value>(reply["content"][0]["text"].as_str().unwrap()).unwrap(),
        *content
    );
    let wire_bytes = serde_json::to_vec(&json!({"kind":"OkCompact","value":content}))
        .unwrap()
        .len()
        + 1;
    eprintln!(
        "conservative compact reply: {conservative_bytes} bytes; accepted fixture compact reply: {wire_bytes} bytes"
    );
    assert!(
        wire_bytes <= 262_144,
        "compact fixture was {wire_bytes} bytes"
    );
    let mut mcp = McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
    let request = |server: &mut McpServer, value: Value| {
        server.handle_line(&serde_json::to_vec(&value).unwrap())
    };
    request(&mut mcp, json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"max-scaling","version":"1"}}})).unwrap();
    request(
        &mut mcp,
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    );
    let through_mcp = request(&mut mcp, json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_arxml_decode","arguments":{}}})).unwrap();
    assert_eq!(through_mcp["result"], reply);
    bridge.close().unwrap();
}

#[test]
fn read_only_trace_exposes_only_selected_definition_labels_for_original_frames() {
    let definition = cansim_workspace_local::parse_motor_workspace_json(include_bytes!(
        "../../../examples/motor-workspace/servo.workspace.json"
    ))
    .unwrap();
    let xml = include_str!("../../../examples/arxml/virtual-servo.arxml");
    let mut runtime = BackgroundVirtualWorkspace::default();
    let ready = runtime.open(definition, Some(0)).unwrap();
    let selection = runtime
        .install_arxml(
            ready.token,
            ready.revision,
            0,
            cansim_application::prepare_virtual_arxml(xml).unwrap(),
        )
        .unwrap();
    let started = runtime
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    let action = runtime
        .control(
            ready.token,
            Some(started.revision),
            VirtualAutomationOperation::Action {
                action_id: "high".into(),
            },
        )
        .unwrap();
    let original = runtime.project_arxml().unwrap();
    let owner = Arc::new(Mutex::new(runtime));
    let mut bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let response = call(&mut client, "cansim_arxml_decode", json!({}));
    assert_eq!(
        response["definition_digest"],
        selection.digest.as_deref().unwrap()
    );
    assert_eq!(response["selection_revision"], "1");
    let row = response["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| {
            row["decode"]["samples"].as_array().is_some_and(|samples| {
                samples.iter().any(|sample| {
                    response["signal_names"][sample["signal_index"].as_u64().unwrap() as usize]
                        == "CommandFlags"
                })
            })
        })
        .expect("real command frame");
    let flag = row["decode"]["samples"]
        .as_array()
        .unwrap()
        .iter()
        .find(|sample| {
            response["signal_names"][sample["signal_index"].as_u64().unwrap() as usize]
                == "CommandFlags"
        })
        .unwrap();
    assert_eq!(flag["raw_value"], "1");
    let label = flag["label_index"].as_u64().expect("label index") as usize;
    assert_eq!(response["label_catalog"][label], "Enable command");
    let sequence = row["sequence"].as_str().unwrap().parse::<u64>().unwrap();
    let source = original
        .rows
        .iter()
        .find(|item| item.source.sequence == sequence)
        .unwrap();
    assert_eq!(row["capture_point"], "virtual_bus_monitor");
    assert_eq!(row["provenance"]["kind"], "virtual_actor");
    assert_eq!(
        row["frame"]["data"],
        json!(source.source.observation.frame().payload().unwrap())
    );

    // Same raw observation under a different selected source: point 1 is unlisted.
    let unlisted = xml
        .replace(
            "<LOWER-LIMIT INTERVAL-TYPE=\"CLOSED\">1</LOWER-LIMIT>",
            "<LOWER-LIMIT INTERVAL-TYPE=\"CLOSED\">2</LOWER-LIMIT>",
        )
        .replace(
            "<UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">1</UPPER-LIMIT>",
            "<UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">2</UPPER-LIMIT>",
        );
    let selected = owner
        .lock()
        .unwrap()
        .install_arxml(
            ready.token,
            action.revision,
            1,
            cansim_application::prepare_virtual_arxml(&unlisted).unwrap(),
        )
        .unwrap();
    let changed = call(&mut client, "cansim_arxml_decode", json!({}));
    assert_ne!(changed["definition_digest"], response["definition_digest"]);
    assert_eq!(
        changed["definition_digest"],
        selected.digest.as_deref().unwrap()
    );
    let changed_row = changed["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["sequence"] == row["sequence"])
        .unwrap();
    assert_eq!(changed_row["frame"], row["frame"]);
    let flag = changed_row["decode"]["samples"]
        .as_array()
        .unwrap()
        .iter()
        .find(|sample| {
            changed["signal_names"][sample["signal_index"].as_u64().unwrap() as usize]
                == "CommandFlags"
        })
        .unwrap();
    assert_eq!(flag["raw_value"], "1");
    assert!(flag.get("label_index").is_none());
    assert!(
        !changed["label_catalog"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "Enable command")
    );

    // Removing both the reference and method is a valid source without a table.
    let mut untabled = xml.to_owned();
    let system_name = untabled
        .find("<SHORT-NAME>CommandFlags</SHORT-NAME>\n          <PHYSICAL-PROPS>")
        .unwrap();
    let props_start = untabled[system_name..].find("<PHYSICAL-PROPS>").unwrap() + system_name;
    let props_end = untabled[props_start..].find("</PHYSICAL-PROPS>").unwrap()
        + props_start
        + "</PHYSICAL-PROPS>".len();
    untabled.replace_range(props_start..props_end, "");
    let package_start = untabled
        .find("<AR-PACKAGE>\n      <SHORT-NAME>CompuMethods</SHORT-NAME>")
        .unwrap();
    let package_end = untabled[package_start..].find("</AR-PACKAGE>").unwrap()
        + package_start
        + "</AR-PACKAGE>".len();
    untabled.replace_range(package_start..package_end, "");
    owner
        .lock()
        .unwrap()
        .install_arxml(
            ready.token,
            action.revision,
            2,
            cansim_application::prepare_virtual_arxml(&untabled).unwrap(),
        )
        .unwrap();
    let without_table = call(&mut client, "cansim_arxml_decode", json!({}));
    assert_eq!(without_table["label_catalog"], json!([]));
    let untabled_row = without_table["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["sequence"] == row["sequence"])
        .unwrap();
    assert_eq!(untabled_row["frame"], row["frame"]);
    assert!(
        untabled_row["decode"]["samples"]
            .as_array()
            .unwrap()
            .iter()
            .all(|sample| sample.get("label_index").is_none())
    );
    owner
        .lock()
        .unwrap()
        .clear_arxml(ready.token, action.revision, 3)
        .unwrap();
    let cleared = client
        .call_tool("cansim_arxml_decode", &raw(json!({})))
        .unwrap();
    assert_eq!(cleared["isError"], true);
    assert_eq!(
        owner.lock().unwrap().current().unwrap().revision,
        action.revision
    );
    bridge.close().unwrap();
}

#[test]
fn read_only_bridge_exposes_exact_fraction_without_inventing_a_unit() {
    let mut xml = include_str!("../../../examples/arxml/virtual-servo.arxml")
        .replace(
            "<COMPU-DENOMINATOR><V>10</V></COMPU-DENOMINATOR>",
            "<COMPU-DENOMINATOR><V>3</V></COMPU-DENOMINATOR>",
        )
        .replace("<UNIT-REF DEST=\"UNIT\">/Units/Percent</UNIT-REF>", "");
    let start = xml
        .find("<AR-PACKAGE>\n      <SHORT-NAME>Units</SHORT-NAME>")
        .unwrap();
    let end = start + xml[start..].find("</AR-PACKAGE>").unwrap() + "</AR-PACKAGE>".len();
    xml.replace_range(start..end, "");
    let definition = cansim_workspace_local::parse_motor_workspace_json(include_bytes!(
        "../../../examples/motor-workspace/servo.workspace.json"
    ))
    .unwrap();
    let mut runtime = BackgroundVirtualWorkspace::default();
    let ready = runtime.open(definition, Some(0)).unwrap();
    let selected = runtime
        .install_arxml(
            ready.token,
            ready.revision,
            0,
            cansim_application::prepare_virtual_arxml(&xml).unwrap(),
        )
        .unwrap();
    let started = runtime
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    let action = runtime
        .control(
            ready.token,
            Some(started.revision),
            VirtualAutomationOperation::Action {
                action_id: "high".into(),
            },
        )
        .unwrap();
    let after = runtime
        .control(
            ready.token,
            Some(action.revision),
            VirtualAutomationOperation::Advance { delta_ms: 100 },
        )
        .unwrap();
    let sequence = after
        .state
        .latest_status
        .as_ref()
        .unwrap()
        .raw_sequence
        .to_string();
    let owner = Arc::new(Mutex::new(runtime));
    let mut bridge = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let response = call(&mut client, "cansim_arxml_decode", json!({}));
    assert_eq!(response["definition_digest"], selected.digest.unwrap());
    assert_eq!(response["unit_catalog"], json!([]));
    let row = response["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["sequence"] == sequence)
        .unwrap();
    let position = row["decode"]["samples"]
        .as_array()
        .unwrap()
        .iter()
        .find(|sample| {
            response["signal_names"][sample["signal_index"].as_u64().unwrap() as usize]
                == "ModelPosition"
        })
        .unwrap();
    assert_eq!(position["raw_value"], "10");
    assert_eq!(
        position["physical_value"],
        json!({"numerator":"10","denominator":"3","display":"10/3","unit_index":null})
    );
    let matrix = call(
        &mut client,
        "cansim_arxml_matrix_inspect",
        json!({"document":xml}),
    );
    let conversion = matrix["channel"]["messages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["signals"].as_array().unwrap())
        .find(|s| s["name"] == "ModelPosition")
        .unwrap();
    assert_eq!(conversion["conversion"]["unit"], Value::Null);
    assert_eq!(
        owner.lock().unwrap().current().unwrap().revision,
        after.revision
    );
    bridge.close().unwrap();
}

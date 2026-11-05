use cansim_application::GuardedWorkspaceActions;
use cansim_workspace_local::{parse_servo_workbench_json, serialize_servo_workbench_json};

const EXAMPLE: &[u8] = include_bytes!("../../../examples/servo-workbench/servo.bench.json");

#[test]
fn imported_panel_replaces_setup_but_preserves_topology_and_never_drops_unsupported_data() {
    use cansim_workspace_local::prepare_servo_workbench_json;
    let mut source: serde_json::Value = serde_json::from_slice(EXAMPLE).unwrap();
    source["gateway"] = serde_json::json!({"provider":"esp32-guarded-v2", "endpoint":"/dev/review-only", "channel":0,"nominal_bitrate_bps":500000});
    source["virtual_cycle_ms"] = 20.into();
    let original = parse_servo_workbench_json(source.to_string().as_bytes()).unwrap();
    let mut workspace = source["workspace"].clone();
    workspace["name"] = "From Python".into();
    workspace["actions"][1]["target_ticks"] = 550.into();
    workspace["status_period_ms"] = 50.into();
    workspace["panel"]["title"] = "Imported controls".into();
    let text = workspace.to_string();
    let imported =
        prepare_servo_workbench_json(source.to_string().as_bytes(), Some(text.as_bytes())).unwrap();
    assert_eq!(imported.spec().name, "From Python");
    assert_eq!(imported.spec().gateway, original.spec().gateway);
    assert_eq!(imported.spec().placement, original.spec().placement);
    assert_eq!(imported.spec().controller, original.spec().controller);
    assert_eq!(imported.spec().ecu, original.spec().ecu);
    assert_eq!(imported.spec().network, original.spec().network);
    assert_eq!(imported.spec().virtual_cycle_ms, None);
    assert_eq!(
        imported.spec().workspace.spec().actions[1].target_ticks,
        550
    );
    assert_eq!(imported.spec().workspace.spec().status_period_ms, 50);
    assert_eq!(
        parse_servo_workbench_json(&serialize_servo_workbench_json(&imported).unwrap()).unwrap(),
        imported
    );
    for invalid in [
        text.replacen("\"version\":2", "\"version\":2,\"version\":2", 1),
        text.replacen("\"version\":2", "\"version\":2,\"armed\":true", 1),
        text.replace("550", "1001"),
        " ".repeat(16385),
        include_str!("../../../examples/motor-workspace/bench.workspace.json").into(),
    ] {
        assert!(prepare_servo_workbench_json(EXAMPLE, Some(invalid.as_bytes())).is_err());
    }
    let cyclic = cansim_workspace_local::servo_workbench_virtual_json(&original).unwrap();
    assert!(
        prepare_servo_workbench_json(EXAMPLE, Some(cyclic.as_bytes()))
            .unwrap_err()
            .contains("version 2")
    );
    assert_eq!(
        prepare_servo_workbench_json(EXAMPLE, None).unwrap(),
        parse_servo_workbench_json(EXAMPLE).unwrap()
    );
}

#[test]
fn one_project_round_trips_panel_and_topology_and_runs_real_virtual_cycle() {
    let source = String::from_utf8(EXAMPLE.to_vec())
        .unwrap()
        .replace("\"virtual_cycle_ms\": null", "\"virtual_cycle_ms\": 100");
    let bench = parse_servo_workbench_json(source.as_bytes()).unwrap();
    let bytes = serialize_servo_workbench_json(&bench).unwrap();
    assert_eq!(bench, parse_servo_workbench_json(&bytes).unwrap());
    let simulation = bench.virtual_workspace().unwrap();
    assert_eq!(
        simulation.spec().cyclic_command.as_ref().unwrap().period_ms,
        100
    );
    let report = simulation.run("high", 200).unwrap();
    assert!(!report.observations.is_empty());
    assert!(GuardedWorkspaceActions::from_definition(&simulation).is_err());
    let guarded = GuardedWorkspaceActions::from_definition(&bench.spec().workspace).unwrap();
    assert_eq!(guarded.actions()[1].target_ticks, 600);
}

#[test]
fn strict_saved_intent_cannot_carry_authority_or_silently_drop_cycle_or_positions() {
    let source = String::from_utf8(EXAMPLE.to_vec()).unwrap();
    for invalid in [
        source.replacen("\"version\": 1", "\"version\": 1, \"armed\": true", 1),
        source.replacen("\"version\": 2", "\"version\": 2, \"version\": 2", 1),
        source.replacen("\"virtual_cycle_ms\": null", "\"virtual_cycle_ms\": 15", 1),
        source.replacen("\"id\": \"ecu\"", "\"id\": \"controller\"", 1),
        source.replacen("\"x\": 72", "\"x\": 101", 1),
        source.replacen("\"network\": \"Motor CAN\"", "\"network\": \" \"", 1),
        source.replacen(
            "\"kind\": \"servo-workbench\"",
            "\"kind\": \"lin-workbench\"",
            1,
        ),
    ] {
        assert!(
            parse_servo_workbench_json(invalid.as_bytes()).is_err(),
            "accepted {invalid}"
        );
    }
    assert!(parse_servo_workbench_json(&vec![b' '; 32_769]).is_err());
}

fn configured_bench() -> serde_json::Value {
    use serde_json::json;
    let mut source: serde_json::Value = serde_json::from_slice(EXAMPLE).unwrap();
    source["version"] = 2.into();
    source["nodes"] = json!([
        {"id":"sender-B","name":"Door ECU","message":{"can_id":2047,"data":[0,1,2,3,4,5,6,255]}},
        {"id":"monitor","name":"Bus monitor","message":null},
        {"id":"sender-A","name":"Motor observer","message":{"can_id":0,"data":[]}}
    ]);
    let placement = source["placement"].as_array_mut().unwrap();
    for id in ["monitor", "sender-A", "sender-B"] {
        placement.push(json!({"id":id,"x":30,"y":80}));
    }
    source
}

#[test]
fn versions_round_trip_nodes_and_placement_through_panel_import() {
    use cansim_workspace_local::prepare_servo_workbench_json;
    let v2 = configured_bench();
    let mut empty = v2.clone();
    empty["nodes"] = serde_json::json!([]);
    empty["placement"].as_array_mut().unwrap().truncate(3);
    let v1: serde_json::Value = serde_json::from_slice(EXAMPLE).unwrap();
    for source in [v1, empty, v2] {
        let bench = parse_servo_workbench_json(source.to_string().as_bytes()).unwrap();
        let saved = serialize_servo_workbench_json(&bench).unwrap();
        let saved_json: serde_json::Value = serde_json::from_slice(&saved).unwrap();
        assert_eq!(saved_json.get("nodes"), source.get("nodes"));
        assert_eq!(saved_json["version"], source["version"]);
        let mut panel = source["workspace"].clone();
        panel["name"] = "Imported".into();
        let imported =
            prepare_servo_workbench_json(&saved, Some(panel.to_string().as_bytes())).unwrap();
        let reopened: serde_json::Value =
            serde_json::from_slice(&serialize_servo_workbench_json(&imported).unwrap()).unwrap();
        assert_eq!(reopened.get("nodes"), source.get("nodes"));
        assert_eq!(reopened["placement"], source["placement"]);
        assert_eq!(reopened["network"], source["network"]);
        assert_eq!(reopened["name"], "Imported");
    }
}

#[test]
fn version_node_placement_and_frame_contracts_are_strict() {
    use serde_json::json;
    let source = configured_bench();
    let check = |path: &str, value| {
        let mut invalid = source.clone();
        *invalid.pointer_mut(path).unwrap() = value;
        assert!(
            parse_servo_workbench_json(invalid.to_string().as_bytes()).is_err(),
            "accepted {} = {}",
            path,
            invalid.pointer(path).unwrap()
        );
    };
    check("/version", json!(1));
    check("/nodes", json!(null));
    check("/nodes/0", json!({"id":"sender-B","name":"Door ECU"}));
    for id in [
        "ecu",
        "controller",
        "gateway",
        "monitor",
        "1node",
        "two nodes",
        &"a".repeat(65),
    ] {
        let mut invalid = source.clone();
        invalid["nodes"][0]["id"] = json!(id);
        invalid["placement"][5]["id"] = json!(id);
        assert!(
            parse_servo_workbench_json(invalid.to_string().as_bytes()).is_err(),
            "accepted node ID {id}"
        );
    }
    for name in ["", " ecu", "ECU\nA"] {
        check("/nodes/0/name", json!(name));
    }
    check("/nodes/0/name", json!("é".repeat(61)));
    for id in [0, 0x100, 0x101, 0x102, 0x800, -1, 65536] {
        check("/nodes/0/message/can_id", json!(id));
    }
    for data in [
        json!(vec![0; 9]),
        json!([256]),
        json!([-1]),
        json!([1.5]),
        json!("00"),
    ] {
        check("/nodes/0/message/data", data);
    }
    check("/placement/3/id", json!("ecu"));
    check("/placement/3/y", json!(101));
    check(
        "/nodes/0/message",
        json!({"can_id":1280,"data":[],"extended":false}),
    );
    let mut missing = source.clone();
    missing.as_object_mut().unwrap().remove("nodes");
    assert!(parse_servo_workbench_json(missing.to_string().as_bytes()).is_err());
    let mut v1: serde_json::Value = serde_json::from_slice(EXAMPLE).unwrap();
    v1["nodes"] = json!(null);
    assert!(parse_servo_workbench_json(v1.to_string().as_bytes()).is_err());

    let duplicate_can_id = source
        .to_string()
        .replace(r#""can_id":2047"#, r#""can_id":1,"can_id":2047"#);
    assert!(parse_servo_workbench_json(duplicate_can_id.as_bytes()).is_err());
    let mut missing_tile = source.clone();
    missing_tile["placement"].as_array_mut().unwrap().pop();
    assert!(parse_servo_workbench_json(missing_tile.to_string().as_bytes()).is_err());

    let mut many = source;
    for index in 3..9 {
        let id = format!("extra{index}");
        many["nodes"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":id,"name":id,"message":null}));
        many["placement"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":id,"x":12,"y":10}));
        let valid = parse_servo_workbench_json(many.to_string().as_bytes()).is_ok();
        assert_eq!(valid, index < 8, "node count {}", index + 1);
    }
}

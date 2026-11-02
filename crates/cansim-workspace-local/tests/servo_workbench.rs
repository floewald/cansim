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

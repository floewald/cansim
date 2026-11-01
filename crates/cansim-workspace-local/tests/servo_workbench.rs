use cansim_application::GuardedWorkspaceActions;
use cansim_workspace_local::{parse_servo_workbench_json, serialize_servo_workbench_json};

const EXAMPLE: &[u8] = include_bytes!("../../../examples/servo-workbench/servo.bench.json");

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

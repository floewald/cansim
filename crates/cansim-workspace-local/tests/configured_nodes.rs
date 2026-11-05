use cansim_application::ConfiguredNodeMeasurement;
use cansim_workspace_local::parse_servo_workbench_json;

#[test]
fn configured_nodes_exchange_and_stop() {
    let mut doc: serde_json::Value = serde_json::from_str(include_str!(
        "../../../examples/servo-workbench/body-can.bench.json"
    ))
    .unwrap();
    doc["version"] = 3.into();
    doc["nodes"][0]["behavior"] = serde_json::json!({"kind":"on_demand"});
    doc["nodes"][1]["behavior"] = serde_json::json!({"kind":"receive","trigger_can_id":769});
    doc["nodes"][2]["behavior"] = serde_json::json!({"kind":"monitor"});
    let bench = parse_servo_workbench_json(doc.to_string().as_bytes()).unwrap();
    let mut run = ConfiguredNodeMeasurement::start(&bench).unwrap();
    assert!(run.report().observations.is_empty());
    let source = bench.spec().nodes[0].id.clone();
    run.send(&source).unwrap();
    let report = run.report();
    assert_eq!(report.observations.len(), 2);
    assert_eq!(report.observations[0].can_id, 769);
    assert_eq!(report.observations[1].can_id, 770);
    assert!(run.send(&bench.spec().nodes[1].id).is_err());
    run.stop();
    assert!(run.advance_ms(1).is_err());
    assert_eq!(run.report().observations.len(), 2);
}

#[test]
fn periodic_delivery_uses_virtual_time_and_rejects_invalid_period() {
    let mut doc: serde_json::Value = serde_json::from_str(include_str!(
        "../../../examples/servo-workbench/body-can.bench.json"
    ))
    .unwrap();
    doc["version"] = 3.into();
    doc["nodes"][0]["behavior"] = serde_json::json!({"kind":"periodic","period_ms":10});
    doc["nodes"][1]["behavior"] = serde_json::json!({"kind":"on_demand"});
    doc["nodes"][2]["behavior"] = serde_json::json!({"kind":"monitor"});
    let bench = parse_servo_workbench_json(doc.to_string().as_bytes()).unwrap();
    let mut run = ConfiguredNodeMeasurement::start(&bench).unwrap();
    run.advance_ms(25).unwrap();
    let report = run.report();
    assert_eq!(
        report
            .observations
            .iter()
            .map(|o| o.time_ns)
            .collect::<Vec<_>>(),
        vec![10_000_000, 20_000_000]
    );
    assert!(run.advance_ms(1001).is_err());
    doc["nodes"][0]["behavior"]["period_ms"] = 0.into();
    assert!(parse_servo_workbench_json(doc.to_string().as_bytes()).is_err());
}

#[test]
fn authenticated_door_accepts_once_and_retains_replay_evidence() {
    let bytes =
        include_bytes!("../../../examples/servo-workbench/body-can-authenticated.bench.json");
    let bench = parse_servo_workbench_json(bytes).unwrap();
    let serialized = cansim_workspace_local::serialize_servo_workbench_json(&bench).unwrap();
    assert_eq!(parse_servo_workbench_json(&serialized).unwrap(), bench);
    let mut run = ConfiguredNodeMeasurement::start(&bench).unwrap();
    run.send("lock_switch").unwrap();
    run.send("lock_switch").unwrap();
    let report = run.report();
    assert_eq!(report.observations.len(), 3);
    assert_eq!(report.decisions.len(), 2);
    assert_eq!(report.decisions[0].verdict, "accepted");
    assert_eq!(report.decisions[1].verdict, "repeated_counter");
    assert_eq!(
        report.decisions[1].last_accepted_sequence,
        Some(report.observations[0].sequence)
    );
}

#[test]
fn invalid_authentication_has_raw_evidence_but_no_reply() {
    let mut doc: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../examples/servo-workbench/body-can-authenticated.bench.json"
    ))
    .unwrap();
    doc["nodes"][0]["message"]["data"][0] = 0.into();
    let bench = parse_servo_workbench_json(doc.to_string().as_bytes()).unwrap();
    let mut run = ConfiguredNodeMeasurement::start(&bench).unwrap();
    run.send("lock_switch").unwrap();
    let report = run.report();
    assert_eq!(report.observations.len(), 1);
    assert_eq!(report.decisions[0].verdict, "invalid_tag");
    assert_eq!(
        report.decisions[0].input_sequence,
        report.observations[0].sequence
    );
    assert_eq!(report.decisions[0].last_accepted_sequence, None);
}

#[test]
fn one_shot_network_check_cannot_impersonate_an_authenticated_response() {
    let bench = parse_servo_workbench_json(include_bytes!(
        "../../../examples/servo-workbench/body-can-authenticated.bench.json"
    ))
    .unwrap();
    assert!(
        bench
            .check_network()
            .unwrap_err()
            .contains("configured measurement")
    );
}

#[test]
fn frame_limit_preserves_completed_receipts_and_stops_periodic_work() {
    let mut doc: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../examples/servo-workbench/body-can.bench.json"
    ))
    .unwrap();
    doc["version"] = 3.into();
    doc["nodes"][0]["behavior"] = serde_json::json!({"kind":"periodic","period_ms":1});
    doc["nodes"][1]["behavior"] = serde_json::json!({"kind":"receive","trigger_can_id":769});
    doc["nodes"][2]["behavior"] = serde_json::json!({"kind":"monitor"});
    let bench = parse_servo_workbench_json(doc.to_string().as_bytes()).unwrap();
    let mut run = ConfiguredNodeMeasurement::start(&bench).unwrap();
    assert!(run.advance_ms(1000).unwrap_err().contains("frame limit"));
    let stopped = run.report();
    assert!(!stopped.running);
    assert_eq!(stopped.observations.len(), 1024);
    assert_eq!(stopped.receivers.last().unwrap().received, 1024);
    assert!(run.advance_ms(1).is_err());
    assert_eq!(run.report(), stopped);
}

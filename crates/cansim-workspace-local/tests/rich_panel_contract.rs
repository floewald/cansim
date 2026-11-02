use cansim_application::{GuardedWorkspaceActions, MotorWorkspaceSession};
use cansim_workspace_local::parse_motor_workspace_json;
use serde_json::{Value, json};
fn document() -> Value {
    let mut doc: Value = serde_json::from_str(include_str!(
        "../../../examples/servo-workbench/servo.bench.json"
    ))
    .unwrap();
    let mut workspace = doc["workspace"].take();
    workspace["panel"]["widgets"] = json!([
     {"kind":"target_input","label":"Target","input_id":"target","minimum":400,"maximum":600,"step":5,"initial":500},
     {"kind":"gauge","label":"Model position","source":"motor.reported_actual_ticks","minimum":0,"maximum":1000}
    ]);
    workspace
}
#[test]
fn rich_panel_input_is_bounded_frozen_and_explicit() {
    let mut doc = document();
    let definition = parse_motor_workspace_json(&serde_json::to_vec(&doc).unwrap()).unwrap();
    let bound = GuardedWorkspaceActions::from_definition(&definition).unwrap();
    let mut run = MotorWorkspaceSession::new(definition);
    assert!(run.apply_input("target", 550).is_err());
    run.start().unwrap();
    let before = run.snapshot().unwrap();
    assert_eq!(before.requested_target_ticks, None);
    for (id, value) in [
        ("unknown", 550),
        ("target", 399),
        ("target", 601),
        ("target", 552),
    ] {
        assert!(run.apply_input(id, value).is_err());
        assert_eq!(run.snapshot().unwrap(), before);
        assert!(bound.input_target_for(id, value).is_err());
    }
    assert_eq!(bound.input_target_for("target", 550).unwrap(), 550);
    doc["panel"]["widgets"][0]["maximum"] = json!(1000);
    assert!(
        bound.input_target_for("target", 700).is_err(),
        "later source edits cannot widen a copied binding"
    );
    run.apply_input("target", 550).unwrap();
    assert_eq!(run.snapshot().unwrap().requested_target_ticks, Some(550));
    run.advance_by_ms(100).unwrap();
    let status = run.snapshot().unwrap().latest_status.unwrap();
    assert_eq!(status.target_ticks, 550);
    assert_eq!(status.actual_ticks, 10);
    run.stop().unwrap();
    assert!(run.apply_input("target", 500).is_err());
}
#[test]
fn rich_panel_rejects_ambiguous_or_invalid_definitions_and_roundtrips() {
    let doc = document();
    let parse = |d: &Value| parse_motor_workspace_json(&serde_json::to_vec(d).unwrap());
    let valid = parse(&doc).unwrap();
    let bytes = cansim_workspace_local::serialize_motor_panel_workspace_json(&valid).unwrap();
    assert_eq!(parse_motor_workspace_json(&bytes).unwrap(), valid);
    for (field, value) in [
        ("step", json!(0)),
        ("step", json!(3)),
        ("initial", json!(5555)),
        ("minimum", json!(601)),
        ("maximum", json!(1001)),
        ("input_id", json!("bad id")),
        ("source", json!("arbitrary.control")),
    ] {
        let mut bad = doc.clone();
        bad["panel"]["widgets"][0][field] = value;
        assert!(parse(&bad).is_err(), "{field}");
    }
    let mut duplicate = doc.clone();
    let w = duplicate["panel"]["widgets"][0].clone();
    duplicate["panel"]["widgets"]
        .as_array_mut()
        .unwrap()
        .push(w);
    assert!(parse(&duplicate).is_err());
    let mut gauge = doc.clone();
    gauge["panel"]["widgets"][1]["source"] = json!("motor.status_available");
    assert!(parse(&gauge).is_err());
}

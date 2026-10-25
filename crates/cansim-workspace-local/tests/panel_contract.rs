use cansim_workspace_local::parse_motor_workspace_json;
use serde_json::{Value, json};

fn document() -> Value {
    json!({"version":2,"profile":"motor-target-v1","mode":"virtual","name":"Panel bench",
        "status_period_ms":100,"actions":[{"id":"low","target_ticks":400},{"id":"high","target_ticks":600}],
        "panel":{"title":"Controls","widgets":[
            {"kind":"button","label":"Low","action_id":"low"},
            {"kind":"value","label":"Model position","source":"motor.reported_actual_ticks"},
            {"kind":"indicator","label":"Received","source":"motor.status_available"}]}})
}

#[test]
fn panel_metadata_cannot_change_execution_and_v1_remains_supported() {
    let input = document();
    let panel = parse_motor_workspace_json(&serde_json::to_vec(&input).unwrap()).unwrap();
    let mut old = input.clone();
    old["version"] = json!(1);
    old.as_object_mut().unwrap().remove("panel");
    let legacy = parse_motor_workspace_json(&serde_json::to_vec(&old).unwrap()).unwrap();
    assert_eq!(
        panel.run("low", 100).unwrap(),
        legacy.run("low", 100).unwrap()
    );
    let mut reordered = input;
    reordered["panel"]["title"] = json!("Other layout");
    reordered["panel"]["widgets"]
        .as_array_mut()
        .unwrap()
        .reverse();
    let other = parse_motor_workspace_json(&serde_json::to_vec(&reordered).unwrap()).unwrap();
    assert_eq!(
        panel.run("high", 100).unwrap(),
        other.run("high", 100).unwrap()
    );
    let mut maximum = document();
    maximum["panel"]["widgets"] = json!(vec![maximum["panel"]["widgets"][1].clone(); 16]);
    maximum["panel"]["title"] = json!("é".repeat(60));
    assert!(parse_motor_workspace_json(&serde_json::to_vec(&maximum).unwrap()).is_ok());
}

#[test]
fn panel_near_misses_reject_the_whole_definition() {
    let mut cases = vec![];
    for (key, value) in [
        ("action_id", json!("missing")),
        ("target_ticks", json!(400)),
        ("label", json!("\n")),
        ("kind", json!("start")),
    ] {
        let mut input = document();
        input["panel"]["widgets"][0][key] = value;
        cases.push(input);
    }
    for source in ["motor.angle_degrees", "motor.status_available"] {
        let mut input = document();
        input["panel"]["widgets"][1]["source"] = json!(source);
        cases.push(input);
    }
    let mut wrong_indicator = document();
    wrong_indicator["panel"]["widgets"][2]["source"] = json!("motor.reported_actual_ticks");
    cases.push(wrong_indicator);
    for version in [0, 3] {
        let mut input = document();
        input["version"] = json!(version);
        cases.push(input);
    }
    for version in [1, 2] {
        let mut input = document();
        input["version"] = json!(version);
        input["panel"] = Value::Null;
        cases.push(input);
    }
    for count in [0, 17] {
        let mut input = document();
        input["panel"]["widgets"] = json!(vec![input["panel"]["widgets"][1].clone(); count]);
        cases.push(input);
    }
    for label in ["".into(), "é".repeat(61)] {
        let mut input = document();
        input["panel"]["title"] = json!(label);
        cases.push(input);
    }
    let mut wrong_version = document();
    wrong_version["version"] = json!(1);
    cases.push(wrong_version);
    let mut missing_panel = document();
    missing_panel.as_object_mut().unwrap().remove("panel");
    cases.push(missing_panel);
    for input in cases {
        assert!(
            parse_motor_workspace_json(&serde_json::to_vec(&input).unwrap()).is_err(),
            "accepted {input}"
        );
    }
    let duplicate = document()
        .to_string()
        .replace("\"title\":", "\"title\":\"Duplicate\",\"title\":");
    assert!(parse_motor_workspace_json(duplicate.as_bytes()).is_err());
    let duplicate = document().to_string().replace(
        "\"kind\":\"value\"",
        "\"kind\":\"value\",\"kind\":\"value\"",
    );
    assert!(parse_motor_workspace_json(duplicate.as_bytes()).is_err());
    assert!(parse_motor_workspace_json(&vec![b' '; 16_385]).is_err());
}

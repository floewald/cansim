use cansim_workspace_local::{run_scenario_json, validate_scenario_json};
const DOC: &str = include_str!("../../../examples/scenarios/missing-door.scenario.json");
#[test]
fn authored_document_roundtrip_strict_parse_and_corrected_stimulus() {
    assert_eq!(validate_scenario_json(DOC).unwrap()["valid"], true);
    let missing = run_scenario_json(DOC).unwrap();
    assert_eq!(missing["verdict"], "fail");
    let mut corrected: serde_json::Value = serde_json::from_str(DOC).unwrap();
    corrected["operations"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"kind":"send","nodeId":"door_ecu"}));
    let text = serde_json::to_string(&corrected).unwrap();
    let result = run_scenario_json(&text).unwrap();
    assert_eq!(result["verdict"], "pass");
    assert_eq!(result, run_scenario_json(&text).unwrap());
    assert_eq!(result["definition_sha256"], missing["definition_sha256"]);
    assert_ne!(result["scenario_sha256"], missing["scenario_sha256"]);
    assert!(
        validate_scenario_json(&DOC.replacen(
            "\"version\": 1",
            "\"version\": 1, \"version\": 1",
            1
        ))
        .is_err()
    );
    corrected["script"] = serde_json::json!("ignored?");
    assert!(validate_scenario_json(&corrected.to_string()).is_err());
    assert!(validate_scenario_json(&" ".repeat(32769)).is_err());
}

#[test]
fn v4_benches_are_explicitly_deferred() {
    let mut scenario: serde_json::Value = serde_json::from_str(DOC).unwrap();
    let mut bench: serde_json::Value =
        serde_json::from_str(scenario["bench_document"].as_str().unwrap()).unwrap();
    bench["version"] = 4.into();
    bench["can_mode"] = "fd".into();
    scenario["bench_document"] = bench.to_string().into();
    assert!(
        validate_scenario_json(&scenario.to_string())
            .unwrap_err()
            .contains("do not yet support v4")
    );
    assert!(run_scenario_json(&scenario.to_string()).is_err());
}

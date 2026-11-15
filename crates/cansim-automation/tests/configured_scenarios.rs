use cansim_application::SharedVirtualWorkspace;
use cansim_automation::{DesktopBridge, DesktopClient};
use serde_json::json;
use std::sync::{Arc, Mutex};
#[test]
fn actual_bridge_scenario_parity_readonly_and_live_owner_isolation() {
    let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let before = {
        let mut o = owner.lock().unwrap();
        let definition = cansim_workspace_local::parse_motor_workspace_json(include_bytes!(
            "../../../examples/motor-workspace/bench.workspace.json"
        ))
        .unwrap();
        let snapshot = o.open(definition, Some(0)).unwrap();
        o.control(
            snapshot.token,
            Some(snapshot.revision),
            cansim_application::VirtualAutomationOperation::Start,
        )
        .unwrap()
    };
    let document = include_str!("../../../examples/scenarios/missing-door.scenario.json");
    let args = serde_json::value::to_raw_value(&json!({"document":document})).unwrap();
    let mut read = DesktopBridge::start(owner.clone(), false).unwrap();
    let mut client = DesktopClient::connect(&read.endpoint(), read.token()).unwrap();
    assert_eq!(
        client.call_tool("cansim_scenario_validate", &args).unwrap()["isError"],
        false
    );
    assert!(client.call_tool("cansim_scenario_run", &args).is_err());
    read.close().unwrap();
    let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let r = client.call_tool("cansim_scenario_run", &args).unwrap();
    assert_eq!(r["isError"], false, "{r}");
    assert_eq!(
        r["structuredContent"],
        cansim_workspace_local::run_scenario_json(document).unwrap()
    );
    assert_eq!(r["structuredContent"]["verdict"], "fail");
    assert_eq!(owner.lock().unwrap().current().unwrap(), before);
    // Exercise the largest retained prefix through the real reply framing limit.
    let mut scenario: serde_json::Value = serde_json::from_str(document).unwrap();
    let mut bench: serde_json::Value =
        serde_json::from_str(scenario["bench_document"].as_str().unwrap()).unwrap();
    for node in bench["nodes"].as_array_mut().unwrap() {
        node["behavior"] = json!({"kind":if node["message"].is_null(){"monitor"}else{"on_demand"}});
    }
    let long_id = "d".repeat(64);
    bench["nodes"][0]["id"] = json!(long_id);
    for placement in bench["placement"].as_array_mut().unwrap() {
        if placement["id"] == "door_ecu" {
            placement["id"] = json!(long_id);
        }
    }
    scenario["assertions"][0]["source"] = json!(long_id);
    bench["version"] = json!(3);
    bench["nodes"][0]["behavior"] = json!({"kind":"periodic","period_ms":1});
    bench["nodes"][0]["message"]["data"] = json!(vec![255; 8]);
    scenario["bench_document"] = json!(bench.to_string());
    scenario["operations"] =
        json!([{"kind":"advance","deltaMs":1000},{"kind":"advance","deltaMs":1000}]);
    scenario["assertions"][0]["to_ms"] = json!(2000);
    let assertion = scenario["assertions"][0].clone();
    scenario["assertions"] = json!(
        (0..32)
            .map(|i| {
                let mut c = assertion.clone();
                c["id"] = json!(format!("check-{i}-{}", "x".repeat(50)));
                c
            })
            .collect::<Vec<_>>()
    );
    let mut maximum_document = scenario.to_string();
    maximum_document.push_str(&"\n".repeat(32768 - maximum_document.len()));
    let max_args = serde_json::value::to_raw_value(&json!({"document":maximum_document})).unwrap();
    let maximum = client.call_tool("cansim_scenario_run", &max_args).unwrap();
    assert_eq!(maximum["isError"], false, "{maximum}");
    assert_eq!(maximum["structuredContent"]["verdict"], "inconclusive");
    assert_eq!(
        maximum["structuredContent"]["observations"]
            .as_array()
            .unwrap()
            .len(),
        1024
    );
    assert!(serde_json::to_vec(&maximum).unwrap().len() < 240000);
    bridge.close().unwrap();
    assert!(client.call_tool("cansim_scenario_run", &args).is_err());
}

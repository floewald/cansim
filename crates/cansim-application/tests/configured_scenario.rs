use cansim_application::{ScenarioAssertion, ScenarioStep, run_configured_scenario};
fn bench() -> cansim_application::ServoWorkbenchDefinition {
    use cansim_application::*;
    ServoWorkbenchDefinition::validate(ServoWorkbenchSpec {
        version: 2,
        can_mode: cansim_application::ServoWorkbenchCanMode::Classic,
        name: "Test".into(),
        network: "Body".into(),
        controller: "Host".into(),
        ecu: "ECU".into(),
        gateway: None,
        virtual_cycle_ms: None,
        placement: ["controller", "gateway", "ecu", "door_ecu"]
            .into_iter()
            .map(|id| BenchPlacement {
                id: id.into(),
                x: 10,
                y: 10,
            })
            .collect(),
        nodes: vec![ServoWorkbenchNode {
            id: "door_ecu".into(),
            name: "Door".into(),
            behavior: ServoNodeBehavior::OnDemand,
            message: Some(ServoWorkbenchMessage {
                can_id: 769,
                data: vec![1],
                fd: None,
            }),
        }],
        workspace: build_servo_panel(&ServoPanelDraft {
            panel_title: "Test".into(),
            low_label: "Low".into(),
            low_target_ticks: 400,
            high_label: "High".into(),
            high_target_ticks: 600,
        })
        .unwrap(),
    })
    .unwrap()
}
#[test]
fn authored_counts_are_deterministic_and_window_boundary_is_inclusive() {
    let bench = bench();
    let check = ScenarioAssertion {
        id: "door-count".into(),
        source: "door_ecu".into(),
        can_id: None,
        data: None,
        from_ms: 0,
        to_ms: 100,
        expected: 1,
    };
    let missing = run_configured_scenario(
        &bench,
        &[ScenarioStep::Advance(100)],
        std::slice::from_ref(&check),
    )
    .unwrap();
    assert_eq!(missing.verdict, "fail");
    let steps = [
        ScenarioStep::Advance(100),
        ScenarioStep::Send("door_ecu".into()),
    ];
    let corrected = run_configured_scenario(&bench, &steps, std::slice::from_ref(&check)).unwrap();
    assert_eq!(corrected.verdict, "pass");
    assert_eq!(
        corrected,
        run_configured_scenario(&bench, &steps, &[check]).unwrap()
    );
    assert_eq!(corrected.observations[0].time_ns, 100_000_000);
}

#[test]
fn invalid_recipe_refuses_and_frame_exhaustion_is_inconclusive_with_original_prefix() {
    use cansim_application::*;
    let bench = bench();
    let check = ScenarioAssertion {
        id: "count".into(),
        source: "door_ecu".into(),
        can_id: None,
        data: None,
        from_ms: 0,
        to_ms: 2000,
        expected: 1,
    };
    assert!(
        run_configured_scenario(
            &bench,
            &[ScenarioStep::Send("unknown".into())],
            std::slice::from_ref(&check)
        )
        .is_err()
    );
    let mut spec = bench.spec().clone();
    spec.version = 3;
    spec.nodes[0].behavior = ServoNodeBehavior::Periodic { period_ms: 1 };
    let periodic = ServoWorkbenchDefinition::validate(spec).unwrap();
    let result = run_configured_scenario(
        &periodic,
        &[ScenarioStep::Advance(1000), ScenarioStep::Advance(1000)],
        &[check],
    )
    .unwrap();
    assert_eq!(result.verdict, "inconclusive");
    assert_eq!(result.completed_operations, 1);
    assert_eq!(result.observations.len(), 1024);
    assert_eq!(result.checks[0].verdict, "inconclusive");
    assert!(result.execution_error.is_some());
}
#[test]
fn outside_window_and_wrong_payload_do_not_count_and_future_windows_refuse() {
    let bench = bench();
    let check = ScenarioAssertion {
        id: "count".into(),
        source: "door_ecu".into(),
        can_id: Some(769),
        data: Some(vec![1]),
        from_ms: 0,
        to_ms: 100,
        expected: 1,
    };
    let r = run_configured_scenario(
        &bench,
        &[
            ScenarioStep::Advance(101),
            ScenarioStep::Send("door_ecu".into()),
        ],
        std::slice::from_ref(&check),
    )
    .unwrap();
    assert_eq!(r.verdict, "fail");
    assert_eq!(r.checks[0].actual, 0);
    let mut wrong = check.clone();
    wrong.data = Some(vec![2]);
    assert_eq!(
        run_configured_scenario(
            &bench,
            &[
                ScenarioStep::Send("door_ecu".into()),
                ScenarioStep::Advance(100)
            ],
            &[wrong]
        )
        .unwrap()
        .verdict,
        "fail"
    );
    assert!(run_configured_scenario(&bench, &[], &[check]).is_err());
}

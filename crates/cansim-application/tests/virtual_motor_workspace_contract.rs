use cansim_application::{MotorWorkspaceAction, MotorWorkspaceDefinition, MotorWorkspaceSpec};

fn spec() -> MotorWorkspaceSpec {
    MotorWorkspaceSpec {
        version: 1,
        panel: None,
        cyclic_command: None,
        profile: "motor-target-v1".into(),
        mode: "virtual".into(),
        name: "Motor bench".into(),
        status_period_ms: 20,
        actions: vec![
            MotorWorkspaceAction {
                id: "direction_1".into(),
                target_ticks: 750,
            },
            MotorWorkspaceAction {
                id: "direction_2".into(),
                target_ticks: 250,
            },
        ],
    }
}

#[test]
fn named_action_runs_real_codec_and_native_model_with_raw_linked_status() {
    let definition = MotorWorkspaceDefinition::validate(spec()).unwrap();
    let report = definition.run("direction_1", 100).unwrap();
    assert_eq!(report.requested_target_ticks, 750);
    assert_eq!(report.elapsed_ms, 100);
    assert_eq!(report.statuses.len(), 5);
    assert_eq!(report.statuses[0].at_ns, 20_000_000);
    assert_eq!(report.statuses[0].actual_ticks, 2);
    assert_eq!(report.statuses[0].target_ticks, 750);
    assert_eq!(report.statuses[4].actual_ticks, 10);
    assert_eq!(
        report.observations.len(),
        6,
        "one command and five statuses"
    );
    assert!(report.statuses.iter().all(|status| {
        report
            .observations
            .iter()
            .any(|raw| raw.sequence == status.raw_sequence)
    }));
    assert_eq!(report, definition.run("direction_1", 100).unwrap());
    assert_eq!(
        definition.run("direction_2", 20).unwrap().statuses[0].actual_ticks,
        2,
        "another run starts at zero, not from the preceding run's position"
    );
}

#[test]
fn application_validates_panel_labels_and_action_identity_before_session_creation() {
    use cansim_application::{MotorWorkspacePanel, MotorWorkspaceWidget};
    let mut input = spec();
    input.version = 2;
    input.panel = Some(MotorWorkspacePanel {
        title: "Controls".into(),
        widgets: vec![MotorWorkspaceWidget::Button {
            label: "Go".into(),
            action_id: "direction_1".into(),
        }],
    });
    assert!(MotorWorkspaceDefinition::validate(input.clone()).is_ok());
    for (label, action_id) in [("Go", "unknown"), ("\n", "direction_1")] {
        let mut invalid = input.clone();
        invalid.panel.as_mut().unwrap().widgets[0] = MotorWorkspaceWidget::Button {
            label: label.into(),
            action_id: action_id.into(),
        };
        assert!(MotorWorkspaceDefinition::validate(invalid).is_err());
    }
    input.version = 1;
    assert!(MotorWorkspaceDefinition::validate(input).is_err());
}

#[test]
fn sampled_input_is_not_applied_before_its_next_strictly_future_tick() {
    let definition = MotorWorkspaceDefinition::validate(spec()).unwrap();
    let before = definition.run("direction_1", 9).unwrap();
    let on_tick = definition.run("direction_1", 10).unwrap();
    assert_eq!(before.final_simulated_position_ticks, 0);
    assert_eq!(on_tick.final_simulated_position_ticks, 1);
    assert!(
        on_tick.statuses.is_empty(),
        "no invented status before publication"
    );
}

#[test]
fn unsupported_scope_and_near_miss_settings_fail_before_a_run() {
    let mut cases = Vec::new();
    let mut value = spec();
    value.version = 2;
    cases.push(value);
    let mut value = spec();
    value.mode = "physical".into();
    cases.push(value);
    let mut value = spec();
    value.profile = "motor-v1".into();
    cases.push(value);
    let mut value = spec();
    value.status_period_ms = 0;
    cases.push(value);
    let mut value = spec();
    value.status_period_ms = 11;
    cases.push(value);
    let mut value = spec();
    value.actions[0].target_ticks = 1001;
    cases.push(value);
    let mut value = spec();
    value.actions[1].id = "direction_1".into();
    cases.push(value);
    let mut value = spec();
    value.actions[0].id = " ".into();
    cases.push(value);
    let mut value = spec();
    value.actions.pop();
    cases.push(value);
    let mut value = spec();
    value.name = "".into();
    cases.push(value);
    for case in cases {
        assert!(MotorWorkspaceDefinition::validate(case).is_err());
    }
    let definition = MotorWorkspaceDefinition::validate(spec()).unwrap();
    assert!(
        definition
            .run("unknown_action", 100)
            .unwrap_err()
            .to_string()
            .contains("unknown_action")
    );
    for duration in [0, 60_001, u64::MAX] {
        assert!(definition.run("direction_1", duration).is_err());
    }
}

#[test]
fn maximum_finite_run_preserves_deadlines_and_reaches_the_bounded_target() {
    let mut settings = spec();
    settings.status_period_ms = 10;
    let report = MotorWorkspaceDefinition::validate(settings)
        .unwrap()
        .run("direction_1", 60_000)
        .unwrap();
    assert_eq!(report.statuses.len(), 6_000);
    assert_eq!(report.statuses.last().unwrap().at_ns, 60_000_000_000);
    assert!(
        report
            .statuses
            .windows(2)
            .all(|pair| pair[1].at_ns - pair[0].at_ns == 10_000_000)
    );
    assert_eq!(report.final_simulated_position_ticks, 750);
    assert_eq!(report.statuses.last().unwrap().actual_ticks, 750);
}

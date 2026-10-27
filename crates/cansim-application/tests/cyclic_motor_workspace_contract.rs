use cansim_application::*;

fn spec() -> MotorWorkspaceSpec {
    MotorWorkspaceSpec {
        version: 3,
        profile: "motor-target-v1".into(),
        mode: "virtual".into(),
        name: "Cyclic bench".into(),
        status_period_ms: 100,
        actions: vec![
            MotorWorkspaceAction {
                id: "low".into(),
                target_ticks: 400,
            },
            MotorWorkspaceAction {
                id: "high".into(),
                target_ticks: 600,
            },
        ],
        panel: Some(MotorWorkspacePanel {
            title: "Cyclic inputs".into(),
            widgets: vec![MotorWorkspaceWidget::Button {
                label: "High".into(),
                action_id: "high".into(),
            }],
        }),
        cyclic_command: Some(MotorWorkspaceCyclicCommand {
            name: "MotorCommand".into(),
            can_id: 0x100,
            extended: false,
            frame_form: "classic_data".into(),
            dlc: 3,
            period_ms: 20,
            signal: MotorWorkspaceSignal {
                name: "Target".into(),
                start_bit: 0,
                bit_length: 16,
                byte_order: "little_endian".into(),
                minimum: 0,
                maximum: 1000,
            },
        }),
    }
}

#[test]
fn panel_actions_stage_latest_input_periodic_frames_and_status_remain_distinct() {
    let definition = MotorWorkspaceDefinition::validate(spec()).unwrap();
    let mut session = MotorWorkspaceSession::new(definition);
    session.start().unwrap();
    assert_eq!(session.snapshot().unwrap().total_observations, 0);
    session.apply_action("low").unwrap();
    session.apply_action("high").unwrap();
    let staged = session.snapshot().unwrap();
    assert_eq!(staged.admitted_commands, 2);
    assert_eq!(staged.requested_target_ticks, Some(600));
    assert_eq!(staged.total_observations, 0);
    assert_eq!(staged, session.snapshot().unwrap());
    session.advance_by_ms(100).unwrap();
    let received = session.snapshot().unwrap();
    let commands: Vec<_> = received
        .observations
        .iter()
        .filter(|raw| raw.observation.frame().identifier().raw() == 0x100)
        .collect();
    assert_eq!(commands.len(), 5);
    assert_eq!(
        commands.iter().map(|raw| raw.at_ns).collect::<Vec<_>>(),
        [20, 40, 60, 80, 100].map(|ms| ms * 1_000_000)
    );
    assert!(
        commands
            .iter()
            .all(|raw| raw.observation.frame().payload().unwrap() == [0x58, 2, 1])
    );
    let status = received.latest_status.unwrap();
    assert_eq!((status.target_ticks, status.actual_ticks), (600, 8));
    assert!(
        received
            .observations
            .iter()
            .any(|raw| raw.sequence == status.raw_sequence)
    );
    assert_eq!(
        received.admitted_commands, 2,
        "input intents are not periodic transmission count"
    );
    session.stop().unwrap();
    let stopped = session.snapshot().unwrap();
    assert!(session.advance_by_ms(100).is_err());
    assert!(session.apply_action("low").is_err());
    assert_eq!(stopped, session.snapshot().unwrap());
    let fresh = MotorWorkspaceSession::new(session.definition().clone())
        .snapshot()
        .unwrap();
    assert_eq!(fresh.requested_target_ticks, None);
    assert_eq!(fresh.total_observations, 0);
}

#[test]
fn cyclic_schema_cross_products_wire_identity_layout_and_physical_copy_are_checked() {
    let good = MotorWorkspaceDefinition::validate(spec()).unwrap();
    assert!(GuardedWorkspaceActions::from_definition(&good).is_err());
    let mut invalid = Vec::new();
    for version in [0, 1, 2, 4] {
        let mut value = spec();
        value.version = version;
        invalid.push(value);
    }
    let mut missing = spec();
    missing.cyclic_command = None;
    invalid.push(missing);
    let mut missing = spec();
    missing.panel = None;
    invalid.push(missing);
    for change in 0..10 {
        let mut value = spec();
        let c = value.cyclic_command.as_mut().unwrap();
        match change {
            0 => c.can_id = 0x101,
            1 => c.extended = true,
            2 => c.frame_form = "fd_data".into(),
            3 => c.dlc = 8,
            4 => c.period_ms = 11,
            5 => c.signal.start_bit = 1,
            6 => c.signal.bit_length = 15,
            7 => c.signal.byte_order = "big_endian".into(),
            8 => c.signal.maximum = 1001,
            _ => c.signal.minimum = 1,
        }
        invalid.push(value);
    }
    for value in invalid {
        assert!(MotorWorkspaceDefinition::validate(value).is_err());
    }
    let mut legacy = spec();
    legacy.version = 2;
    legacy.cyclic_command = None;
    assert!(
        GuardedWorkspaceActions::from_definition(
            &MotorWorkspaceDefinition::validate(legacy).unwrap()
        )
        .is_ok()
    );
}

#[test]
fn finite_cyclic_report_is_reproducible_and_never_fabricates_early_status() {
    let definition = MotorWorkspaceDefinition::validate(spec()).unwrap();
    assert!(definition.run("high", 19).unwrap().observations.is_empty());
    let first = definition.run("high", 100).unwrap();
    assert_eq!(first, definition.run("high", 100).unwrap());
    assert_eq!(first.statuses.len(), 1);
    assert_eq!(first.statuses[0].actual_ticks, 8);
    assert_eq!(first.observations.len(), 6);
}

#[test]
fn maximum_cyclic_run_bounds_display_and_keeps_intent_count_separate() {
    let mut value = spec();
    value.status_period_ms = 10;
    value.cyclic_command.as_mut().unwrap().period_ms = 10;
    let mut session =
        MotorWorkspaceSession::new(MotorWorkspaceDefinition::validate(value).unwrap());
    session.start().unwrap();
    session.apply_action("high").unwrap();
    for _ in 0..60 {
        session.advance_by_ms(1000).unwrap();
    }
    let snapshot = session.snapshot().unwrap();
    assert_eq!(snapshot.phase, MotorWorkspacePhase::Completed);
    assert_eq!(snapshot.transmitted_commands, 6000);
    assert_eq!(snapshot.admitted_commands, 1);
    assert_eq!(snapshot.total_observations, 12120);
    assert_eq!(snapshot.observations.len(), 64);
    assert_eq!(snapshot.omitted_observations, 12056);
    assert!(!snapshot.status_samples.is_empty());
    for sample in &snapshot.status_samples {
        assert!(
            snapshot
                .observations
                .iter()
                .any(|raw| raw.sequence == sample.raw_sequence)
        );
    }
    assert_eq!(snapshot.latest_status.as_ref().unwrap().actual_ticks, 600);
    assert!(session.advance_by_ms(1).is_err());
}

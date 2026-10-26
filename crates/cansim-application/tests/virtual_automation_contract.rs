use cansim_application::*;

fn definition() -> MotorWorkspaceDefinition {
    MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
        version: 1,
        profile: "motor-target-v1".into(),
        mode: "virtual".into(),
        name: "Automation contract".into(),
        status_period_ms: 100,
        actions: vec![
            MotorWorkspaceAction {
                id: "high".into(),
                target_ticks: 600,
            },
            MotorWorkspaceAction {
                id: "low".into(),
                target_ticks: 400,
            },
        ],
        panel: None,
        cyclic_command: None,
    })
    .unwrap()
}

#[test]
fn read_only_inspection_and_refused_controls_do_not_drive_the_engine() {
    let mut api = VirtualAutomationWorkspace::new(definition(), false);
    let before = api.inspect().unwrap();
    assert!(
        api.control(before.token, VirtualAutomationOperation::Start)
            .is_err()
    );
    assert!(api.open(definition()).is_err());
    assert_eq!(before, api.inspect().unwrap());
}

#[test]
fn api_and_bench_engine_sequences_preserve_identical_original_evidence() {
    let mut direct = MotorWorkspaceSession::new(definition());
    let mut api = VirtualAutomationWorkspace::new(definition(), true);
    let token = api.inspect().unwrap().token;
    direct.start().unwrap();
    api.control(token, VirtualAutomationOperation::Start)
        .unwrap();
    direct.apply_action("high").unwrap();
    api.control(
        token,
        VirtualAutomationOperation::Action {
            action_id: "high".into(),
        },
    )
    .unwrap();
    direct.advance_by_ms(100).unwrap();
    api.control(token, VirtualAutomationOperation::Advance { delta_ms: 100 })
        .unwrap();
    direct.stop().unwrap();
    let stopped = api
        .control(token, VirtualAutomationOperation::Stop)
        .unwrap();
    assert_eq!(direct.snapshot().unwrap(), stopped.state);
    assert_eq!(stopped.total_operations, 4);
    assert_eq!(stopped.operations.len(), 4);
    assert_eq!(
        stopped.state.latest_status.as_ref().unwrap().actual_ticks,
        10
    );
    assert_eq!(stopped, api.inspect().unwrap());
    let fresh = api
        .control(token, VirtualAutomationOperation::NewRun)
        .unwrap();
    assert_ne!(fresh.token, token);
    assert!(
        api.control(token, VirtualAutomationOperation::Start)
            .is_err()
    );
    assert_eq!(fresh, api.inspect().unwrap());
}

#[test]
fn replacement_and_invalid_steps_cannot_silently_restart_or_advance() {
    let mut api = VirtualAutomationWorkspace::new(definition(), true);
    let token = api.inspect().unwrap().token;
    assert!(
        api.control(token, VirtualAutomationOperation::Advance { delta_ms: 100 })
            .is_err()
    );
    api.control(token, VirtualAutomationOperation::Start)
        .unwrap();
    let before = api.inspect().unwrap().state;
    assert!(api.open(definition()).is_err());
    assert!(
        api.control(token, VirtualAutomationOperation::NewRun)
            .is_err()
    );
    for delta_ms in [0, 1001, u64::MAX] {
        assert!(
            api.control(token, VirtualAutomationOperation::Advance { delta_ms })
                .is_err()
        );
    }
    assert!(
        api.control(
            token,
            VirtualAutomationOperation::Action {
                action_id: "missing".into()
            }
        )
        .is_err()
    );
    assert_eq!(before, api.inspect().unwrap().state);
    for _ in 0..100 {
        api.control(token, VirtualAutomationOperation::Advance { delta_ms: 1 })
            .unwrap();
    }
    let snapshot = api.inspect().unwrap();
    assert_eq!(snapshot.operations.len(), 64);
    assert_eq!(snapshot.omitted_operations, snapshot.total_operations - 64);
    assert!(snapshot.operations.last().unwrap().succeeded);
}

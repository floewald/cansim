use cansim_application::{
    MotorWorkspaceAction, MotorWorkspaceDefinition, MotorWorkspacePhase, MotorWorkspaceSession,
    MotorWorkspaceSpec,
};

fn definition() -> MotorWorkspaceDefinition {
    MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
        version: 1,
        panel: None,
        cyclic_command: None,
        profile: "motor-target-v1".into(),
        mode: "virtual".into(),
        name: "Panel bench".into(),
        status_period_ms: 20,
        actions: vec![
            MotorWorkspaceAction {
                id: "up".into(),
                target_ticks: 750,
            },
            MotorWorkspaceAction {
                id: "down".into(),
                target_ticks: 0,
            },
        ],
    })
    .unwrap()
}

#[test]
fn interactive_targets_reverse_in_one_real_session_and_snapshots_are_passive() {
    let mut session = MotorWorkspaceSession::new(definition());
    assert_eq!(
        session.snapshot().unwrap().phase,
        MotorWorkspacePhase::Ready
    );
    assert!(session.apply_action("up").is_err());
    session.start().unwrap();
    session.apply_action("up").unwrap();
    let pending = session.snapshot().unwrap();
    assert_eq!(pending.requested_target_ticks, Some(750));
    assert!(
        pending.latest_status.is_none(),
        "intent is not received feedback"
    );
    assert_eq!(pending, session.snapshot().unwrap());
    session.advance_by_ms(100).unwrap();
    let before = session.snapshot().unwrap();
    assert_eq!(before.latest_status.as_ref().unwrap().actual_ticks, 10);
    session.apply_action("down").unwrap();
    assert_eq!(
        session
            .snapshot()
            .unwrap()
            .latest_status
            .unwrap()
            .target_ticks,
        750,
        "new intent must not overwrite old reported status"
    );
    session.advance_by_ms(100).unwrap();
    let after = session.snapshot().unwrap();
    assert_eq!(after.virtual_time_ns, 200_000_000);
    assert_eq!(after.latest_status.unwrap().actual_ticks, 0);
    session.stop().unwrap();
    let stopped = session.snapshot().unwrap();
    assert!(session.apply_action("up").is_err());
    assert!(session.advance_by_ms(10).is_err());
    assert!(
        session.start().is_err(),
        "new run requires a new owner/state"
    );
    assert_eq!(stopped, session.snapshot().unwrap());
    let fresh = MotorWorkspaceSession::new(session.definition().clone());
    assert_eq!(fresh.snapshot().unwrap().virtual_time_ns, 0);
    assert!(fresh.snapshot().unwrap().latest_status.is_none());
}

#[test]
fn rejected_actions_and_steps_do_not_mutate_and_all_intake_is_bounded() {
    let mut session = MotorWorkspaceSession::new(definition());
    session.start().unwrap();
    let unchanged = session.snapshot().unwrap();
    assert!(session.apply_action("unknown").is_err());
    for delta in [0, 1001, u64::MAX] {
        assert!(session.advance_by_ms(delta).is_err());
    }
    assert_eq!(unchanged, session.snapshot().unwrap());
    for _ in 0..256 {
        session.apply_action("up").unwrap();
    }
    let capped = session.snapshot().unwrap();
    assert_eq!(capped.total_observations, 256);
    assert_eq!(capped.observations.len(), 64);
    assert_eq!(capped.omitted_observations, 192);
    assert!(session.apply_action("up").is_err());
    assert_eq!(capped, session.snapshot().unwrap());
    session.advance_by_ms(100).unwrap();
    assert_eq!(
        session
            .snapshot()
            .unwrap()
            .latest_status
            .unwrap()
            .target_ticks,
        750
    );
    session.stop().unwrap();
}

#[test]
fn time_limit_completes_without_silently_overrunning_or_restarting() {
    let mut session = MotorWorkspaceSession::new(definition());
    session.start().unwrap();
    for _ in 0..59 {
        session.advance_by_ms(1000).unwrap();
    }
    let before = session.snapshot().unwrap();
    assert!(session.advance_by_ms(1001).is_err());
    assert_eq!(before, session.snapshot().unwrap());
    session.advance_by_ms(1000).unwrap();
    assert_eq!(
        session.snapshot().unwrap().phase,
        MotorWorkspacePhase::Completed
    );
    assert!(session.advance_by_ms(1).is_err());
    assert!(session.apply_action("up").is_err());
}

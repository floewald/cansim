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
fn shared_owner_has_explicit_identity_no_implicit_session_and_passive_reads() {
    let mut shared = SharedVirtualWorkspace::default();
    let other = SharedVirtualWorkspace::default();
    assert!(!shared.instance_id().is_empty());
    assert_ne!(shared.instance_id(), other.instance_id());
    assert_eq!(shared.revision(), 0);
    assert!(shared.current().is_err());
    assert!(shared.get(1).is_err());
    let opened = shared.open(definition(), Some(0)).unwrap();
    assert_eq!(opened.instance_id, shared.instance_id());
    assert_eq!(opened.revision, 1);
    assert_eq!(opened.token, 1);
    assert_eq!(opened, shared.current().unwrap());
    assert_eq!(opened, shared.get(opened.token).unwrap());
    assert_eq!(shared.revision(), 1);
}

#[test]
fn shared_clients_observe_identical_evidence_and_stale_requests_have_no_effect() {
    let mut shared = SharedVirtualWorkspace::default();
    let opened = shared.open(definition(), Some(0)).unwrap();
    let token = opened.token;
    let started = shared
        .control(
            token,
            Some(opened.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    assert_eq!(started.revision, 2);
    assert!(shared.open(definition(), Some(started.revision)).is_err());
    assert!(
        shared
            .control(
                token,
                Some(opened.revision),
                VirtualAutomationOperation::Stop
            )
            .is_err()
    );
    assert_eq!(started, shared.current().unwrap());
    let staged = shared
        .control(
            token,
            Some(started.revision),
            VirtualAutomationOperation::Action {
                action_id: "high".into(),
            },
        )
        .unwrap();
    let advanced = shared
        .control(
            token,
            Some(staged.revision),
            VirtualAutomationOperation::Advance { delta_ms: 100 },
        )
        .unwrap();
    assert_eq!(advanced, shared.get(token).unwrap());
    assert_eq!(
        advanced.state.latest_status.as_ref().unwrap().actual_ticks,
        10
    );
    assert_eq!(
        advanced.state.latest_status.as_ref().unwrap().target_ticks,
        600
    );
    assert!(shared.open(definition(), Some(staged.revision)).is_err());
    assert_eq!(advanced, shared.current().unwrap());
    let stopped = shared
        .control(
            token,
            Some(advanced.revision),
            VirtualAutomationOperation::Stop,
        )
        .unwrap();
    let fresh = shared
        .control(
            token,
            Some(stopped.revision),
            VirtualAutomationOperation::NewRun,
        )
        .unwrap();
    assert_ne!(fresh.token, token);
    assert_eq!(fresh.revision, stopped.revision + 1);
    assert_eq!(fresh.instance_id, stopped.instance_id);
    assert_eq!(fresh.total_operations, 0);
    assert!(shared.get(token).is_err());
    assert!(
        shared
            .control(
                token,
                Some(fresh.revision),
                VirtualAutomationOperation::Start
            )
            .is_err()
    );
    assert_eq!(fresh, shared.current().unwrap());
}

#[test]
fn admitted_errors_advance_shared_revision_and_keep_bounded_receipts() {
    let mut shared = SharedVirtualWorkspace::default();
    let opened = shared.open(definition(), Some(0)).unwrap();
    assert!(
        shared
            .control(
                opened.token,
                Some(opened.revision),
                VirtualAutomationOperation::Stop
            )
            .is_err()
    );
    let failed = shared.current().unwrap();
    assert_eq!(failed.state, opened.state);
    assert_eq!(failed.revision, 2);
    assert_eq!(failed.total_operations, 1);
    assert!(!failed.operations[0].succeeded);
    assert!(
        shared
            .control(
                opened.token,
                Some(opened.revision),
                VirtualAutomationOperation::Start
            )
            .is_err()
    );
    assert_eq!(failed, shared.current().unwrap());
    for _ in 0..70 {
        assert!(
            shared
                .control(
                    opened.token,
                    Some(shared.revision()),
                    VirtualAutomationOperation::Stop
                )
                .is_err()
        );
    }
    let bounded = shared.current().unwrap();
    assert_eq!(bounded.revision, 72);
    assert_eq!(bounded.operations.len(), 64);
    assert_eq!(bounded.total_operations, 71);
    assert_eq!(bounded.omitted_operations, 7);
}

#[test]
fn two_clients_with_the_same_revision_admit_only_one_mutation() {
    use std::sync::{Arc, Barrier, Mutex};
    let mut owner = SharedVirtualWorkspace::default();
    let opened = owner.open(definition(), Some(0)).unwrap();
    let shared = Arc::new(Mutex::new(owner));
    let barrier = Arc::new(Barrier::new(2));
    let clients: Vec<_> = (0..2)
        .map(|_| {
            let owner = shared.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                owner.lock().unwrap().control(
                    opened.token,
                    Some(opened.revision),
                    VirtualAutomationOperation::Start,
                )
            })
        })
        .collect();
    let replies: Vec<_> = clients
        .into_iter()
        .map(|client| client.join().unwrap())
        .collect();
    assert_eq!(replies.iter().filter(|reply| reply.is_ok()).count(), 1);
    assert!(replies.iter().any(|reply| {
        reply
            .as_ref()
            .is_err_and(|error| error.contains("revision"))
    }));
    let current = shared.lock().unwrap().current().unwrap();
    assert_eq!(current.revision, 2);
    assert_eq!(current.total_operations, 1);
    assert_eq!(current.state.phase, MotorWorkspacePhase::Running);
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

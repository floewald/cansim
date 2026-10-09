use cansim_application::{MotorDemoPreset, MotorDemoWorkspace, MotorDemoWorkspaceError};

#[test]
fn snapshot_does_not_consume_pages_and_uses_its_selected_session() {
    let mut workspace = MotorDemoWorkspace::default();
    let first = workspace.start(MotorDemoPreset::Forward).unwrap();
    let second = workspace
        .start(MotorDemoPreset::ForwardStopReverse)
        .unwrap();
    let page = workspace
        .next_dbc_trace_page(first.session_id(), 4)
        .unwrap();
    assert_eq!(page.observations().len(), 4);
    let snapshot = workspace.latest_messages(first.session_id(), 128).unwrap();
    assert_eq!(snapshot.total_observations(), 11);
    assert_eq!(snapshot.rows()[0].observed_count(), 10);
    assert_eq!(
        workspace
            .latest_messages(second.session_id(), 128)
            .unwrap()
            .total_observations(),
        13
    );
    assert_eq!(
        workspace.latest_messages(first.session_id(), 128).unwrap(),
        snapshot
    );
    assert_eq!(
        workspace
            .next_dbc_trace_page(first.session_id(), 4)
            .unwrap()
            .observations()[0]
            .source()
            .sequence()
            .value(),
        19
    );
    assert_eq!(
        workspace
            .next_trace_page(first.session_id(), 4)
            .unwrap()
            .observations()[0]
            .sequence()
            .value(),
        3
    );
}

#[test]
fn unknown_evicted_sessions_and_invalid_limits_are_not_empty_success() {
    let mut workspace = MotorDemoWorkspace::default();
    let unknown = MotorDemoWorkspace::session_id_from_token(99).unwrap();
    assert!(matches!(
        workspace.latest_messages(unknown, 1),
        Err(MotorDemoWorkspaceError::UnknownSession { .. })
    ));
    let first = workspace.start(MotorDemoPreset::Forward).unwrap();
    assert!(workspace.latest_messages(first.session_id(), 0).is_err());
    for _ in 0..8 {
        workspace.start(MotorDemoPreset::Forward).unwrap();
    }
    assert!(matches!(
        workspace.latest_messages(first.session_id(), 1),
        Err(MotorDemoWorkspaceError::UnknownSession { .. })
    ));
}

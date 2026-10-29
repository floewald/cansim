use cansim_application::{
    MotorWorkspaceAction, MotorWorkspaceDefinition, MotorWorkspaceSpec, SharedVirtualWorkspace,
    VirtualAutomationOperation, prepare_virtual_arxml,
};
use cansim_definition::FrameDecodeOutcome;

const EXAMPLE: &str = include_str!("../../../examples/arxml/virtual-servo.arxml");

fn workspace() -> MotorWorkspaceDefinition {
    MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
        version: 1,
        profile: "motor-target-v1".into(),
        mode: "virtual".into(),
        name: "Servo".into(),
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
        panel: None,
        cyclic_command: None,
    })
    .unwrap()
}

#[test]
fn selected_definition_projects_the_real_run_without_changing_its_evidence() {
    let mut owner = SharedVirtualWorkspace::default();
    let ready = owner.open(workspace(), Some(0)).unwrap();
    assert_eq!(owner.arxml_selection().revision, 0);
    let selected = owner
        .install_arxml(
            ready.token,
            ready.revision,
            0,
            prepare_virtual_arxml(EXAMPLE).unwrap(),
        )
        .unwrap();
    assert_eq!(selected.revision, 1);
    assert_eq!(selected.digest.as_ref().unwrap().len(), 64);
    assert_eq!(
        selected.channel_path.as_deref(),
        Some("/Clusters/VirtualServo/VirtualCAN")
    );
    let started = owner
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    let action = owner
        .control(
            ready.token,
            Some(started.revision),
            VirtualAutomationOperation::Action {
                action_id: "high".into(),
            },
        )
        .unwrap();
    let after = owner
        .control(
            ready.token,
            Some(action.revision),
            VirtualAutomationOperation::Advance { delta_ms: 100 },
        )
        .unwrap();
    let projection = owner.project_arxml().unwrap();
    assert_eq!(projection.instance_id, after.instance_id);
    assert_eq!(projection.session_token, after.token);
    assert_eq!(projection.session_revision, after.revision);
    assert_eq!(projection.selection_revision, 1);
    assert_eq!(
        projection.omitted_observations,
        after.state.omitted_observations
    );
    let status = after.state.latest_status.as_ref().unwrap();
    let row = projection
        .rows
        .iter()
        .find(|row| row.source.sequence == status.raw_sequence)
        .unwrap();
    assert_eq!(row.source.at_ns, status.at_ns);
    assert_eq!(
        row.source.observation.frame().payload().unwrap(),
        &[10, 0, 88, 2, 3, 0, 100, 0]
    );
    let FrameDecodeOutcome::Decoded(decoded) = &row.decode else {
        panic!("status should decode")
    };
    let values: Vec<_> = decoded
        .samples()
        .iter()
        .map(|s| (s.signal_name(), s.raw_value()))
        .collect();
    assert!(values.contains(&("ModelPosition", 10)));
    assert!(values.contains(&("ReportedTarget", 600)));
    assert_eq!(
        owner.current().unwrap(),
        after,
        "passive decoding cannot mutate the run"
    );
}

#[test]
fn stale_selection_or_replaced_run_never_silently_rebinds() {
    let mut owner = SharedVirtualWorkspace::default();
    let first = owner.open(workspace(), Some(0)).unwrap();
    let prepared = prepare_virtual_arxml(EXAMPLE).unwrap();
    owner
        .install_arxml(first.token, first.revision, 0, prepared.clone())
        .unwrap();
    assert!(
        owner
            .install_arxml(first.token, first.revision, 0, prepared.clone())
            .is_err()
    );
    assert_eq!(owner.arxml_selection().revision, 1);
    assert!(prepare_virtual_arxml("not XML").is_err());
    assert_eq!(
        owner.arxml_selection().revision,
        1,
        "invalid input preserves the prior selection"
    );
    let started = owner
        .control(
            first.token,
            Some(first.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    assert!(
        owner
            .install_arxml(first.token, first.revision, 1, prepared.clone())
            .is_err()
    );
    let stopped = owner
        .control(
            first.token,
            Some(started.revision),
            VirtualAutomationOperation::Stop,
        )
        .unwrap();
    let replacement = owner.open(workspace(), Some(stopped.revision)).unwrap();
    assert_ne!(replacement.token, first.token);
    assert_eq!(owner.arxml_selection().digest, None);
    assert_eq!(owner.arxml_selection().revision, 1);
    assert!(owner.project_arxml().is_err());
    assert!(
        owner
            .install_arxml(first.token, first.revision, 1, prepared)
            .is_err()
    );
}

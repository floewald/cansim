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

fn definition_without_text_table() -> String {
    let props_start = EXAMPLE.find("          <PHYSICAL-PROPS>").unwrap();
    let props_end = EXAMPLE[props_start..]
        .find("          </PHYSICAL-PROPS>")
        .unwrap()
        + props_start
        + "          </PHYSICAL-PROPS>\n".len();
    let method_start = EXAMPLE
        .find("    <AR-PACKAGE>\n      <SHORT-NAME>CompuMethods</SHORT-NAME>")
        .unwrap();
    let method_end = EXAMPLE[method_start..].find("    </AR-PACKAGE>").unwrap()
        + method_start
        + "    </AR-PACKAGE>\n".len();
    format!(
        "{}{}{}",
        &EXAMPLE[..props_start],
        &EXAMPLE[props_end..method_start],
        &EXAMPLE[method_end..]
    )
}

fn definition_without_enable_label() -> String {
    let label_at = EXAMPLE.find("<VT>Enable command</VT>").unwrap();
    let scale_start = EXAMPLE[..label_at].rfind("<COMPU-SCALE>").unwrap();
    let scale_end =
        label_at + EXAMPLE[label_at..].find("</COMPU-SCALE>").unwrap() + "</COMPU-SCALE>".len();
    format!("{}{}", &EXAMPLE[..scale_start], &EXAMPLE[scale_end..])
}

#[test]
fn named_trace_projection_tracks_the_selected_definition_and_original_observation() {
    let mut owner = SharedVirtualWorkspace::default();
    let ready = owner.open(workspace(), Some(0)).unwrap();
    let selected = owner
        .install_arxml(
            ready.token,
            ready.revision,
            0,
            prepare_virtual_arxml(EXAMPLE).unwrap(),
        )
        .unwrap();
    let started = owner
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    let after = owner
        .control(
            ready.token,
            Some(started.revision),
            VirtualAutomationOperation::Action {
                action_id: "high".into(),
            },
        )
        .unwrap();
    let projection = owner.project_arxml().unwrap();
    assert_eq!(
        (
            projection.session_token,
            projection.session_revision,
            projection.selection_revision
        ),
        (after.token, after.revision, selected.revision)
    );
    assert_eq!(
        Some(&projection.definition_digest),
        selected.digest.as_ref()
    );
    assert_eq!(
        projection
            .rows
            .iter()
            .map(|row| &row.source)
            .collect::<Vec<_>>(),
        after.state.observations.iter().collect::<Vec<_>>()
    );
    let row = projection
        .rows
        .iter()
        .find(|row| row.source.observation.frame().payload() == Some(&[88, 2, 1][..]))
        .expect("virtual high command observation");
    let raw_sequence = row.source.sequence;
    let raw_time = row.source.at_ns;
    let FrameDecodeOutcome::Decoded(message) = &row.decode else {
        panic!("command should decode")
    };
    let flags = message
        .samples()
        .iter()
        .find(|sample| sample.signal_name() == "CommandFlags")
        .unwrap();
    assert_eq!(flags.raw_value(), 1);
    assert_eq!(flags.enum_label(), Some("Enable command"));
    assert!(flags.warnings().is_empty());
    assert_eq!(
        owner.current().unwrap(),
        after,
        "passive projection must not alter session or original evidence"
    );

    let unlisted = owner
        .install_arxml(
            after.token,
            after.revision,
            selected.revision,
            prepare_virtual_arxml(&definition_without_enable_label()).unwrap(),
        )
        .unwrap();
    let unlisted_projection = owner.project_arxml().unwrap();
    assert_eq!(unlisted_projection.selection_revision, unlisted.revision);
    let same = unlisted_projection
        .rows
        .iter()
        .find(|row| row.source.sequence == raw_sequence)
        .unwrap();
    let FrameDecodeOutcome::Decoded(message) = &same.decode else {
        panic!("command should decode")
    };
    let flags = message
        .samples()
        .iter()
        .find(|sample| sample.signal_name() == "CommandFlags")
        .unwrap();
    assert_eq!((flags.raw_value(), flags.enum_label()), (1, None));
    assert!(
        flags.warnings().is_empty(),
        "an unlisted value is not inferred invalid"
    );
    assert_eq!(owner.current().unwrap(), after);

    let without_labels = prepare_virtual_arxml(&definition_without_text_table()).unwrap();
    let replaced = owner
        .install_arxml(
            after.token,
            after.revision,
            unlisted.revision,
            without_labels,
        )
        .unwrap();
    assert_eq!(replaced.revision, unlisted.revision + 1);
    assert_ne!(replaced.digest, selected.digest);
    assert!(
        owner
            .install_arxml(
                after.token,
                after.revision,
                selected.revision,
                prepare_virtual_arxml(EXAMPLE).unwrap()
            )
            .is_err()
    );
    assert!(
        owner
            .clear_arxml(after.token + 1, after.revision, replaced.revision)
            .is_err()
    );
    assert!(
        owner
            .clear_arxml(after.token, started.revision, replaced.revision)
            .is_err()
    );
    assert_eq!(
        owner.arxml_selection(),
        replaced,
        "stale changes preserve the current selection"
    );

    let numeric = owner.project_arxml().unwrap();
    assert_eq!(numeric.selection_revision, replaced.revision);
    assert_eq!(Some(&numeric.definition_digest), replaced.digest.as_ref());
    let same = numeric
        .rows
        .iter()
        .find(|row| row.source.sequence == raw_sequence)
        .unwrap();
    assert_eq!(same.source.at_ns, raw_time);
    assert_eq!(
        same.source.observation.frame().payload(),
        Some(&[88, 2, 1][..])
    );
    let FrameDecodeOutcome::Decoded(message) = &same.decode else {
        panic!("command should decode")
    };
    let flags = message
        .samples()
        .iter()
        .find(|sample| sample.signal_name() == "CommandFlags")
        .unwrap();
    assert_eq!((flags.raw_value(), flags.enum_label()), (1, None));
    assert_eq!(owner.current().unwrap(), after);
    let cleared = owner
        .clear_arxml(after.token, after.revision, replaced.revision)
        .unwrap();
    assert!(cleared.digest.is_none());
    assert_eq!(cleared.revision, replaced.revision + 1);
    assert!(owner.project_arxml().is_err());
    assert_eq!(owner.current().unwrap(), after);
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

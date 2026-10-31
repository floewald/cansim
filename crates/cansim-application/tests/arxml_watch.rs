use cansim_application::{
    MotorWorkspaceAction, MotorWorkspaceDefinition, MotorWorkspaceSpec, SharedVirtualWorkspace,
    VirtualAutomationOperation, prepare_virtual_arxml,
};
use cansim_core::CanFrameForm;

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
fn bound_catalog_distinguishes_absence_zero_value_and_retention() {
    let mut owner = SharedVirtualWorkspace::default();
    let ready = owner.open(workspace(), Some(0)).unwrap();
    let selected = owner
        .install_arxml(
            ready.token,
            ready.revision,
            0,
            prepare_virtual_arxml(include_str!("../../../examples/arxml/virtual-servo.arxml"))
                .unwrap(),
        )
        .unwrap();
    let initial = owner
        .watch_arxml(
            &ready.instance_id,
            ready.token,
            ready.revision,
            selected.revision,
        )
        .unwrap();
    assert_eq!(initial.definition_digest, selected.digest.unwrap());
    assert_eq!(initial.channel_path, "/Clusters/VirtualServo/VirtualCAN");
    let item = initial
        .items
        .iter()
        .find(|i| i.message_name == "ServoStatus" && i.signal_name == "ModelPosition")
        .unwrap();
    assert_eq!(
        (item.identifier, item.frame_form),
        (0x101, CanFrameForm::ClassicData)
    );
    assert!(item.sample.is_none());
    let started = owner
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    let at_zero = owner
        .control(
            ready.token,
            Some(started.revision),
            VirtualAutomationOperation::Advance { delta_ms: 100 },
        )
        .unwrap();
    let zero = owner
        .watch_arxml(
            &ready.instance_id,
            ready.token,
            at_zero.revision,
            selected.revision,
        )
        .unwrap();
    let position = zero
        .items
        .iter()
        .find(|i| i.signal_name == "ModelPosition")
        .unwrap()
        .sample
        .as_ref()
        .unwrap();
    assert_eq!(position.sample.raw_value(), 0);
    assert_eq!(position.source.at_ns, 100_000_000);
    assert_eq!(position.sample.physical_value().unwrap().display(), "0");
    let action = owner
        .control(
            ready.token,
            Some(at_zero.revision),
            VirtualAutomationOperation::Action {
                action_id: "high".into(),
            },
        )
        .unwrap();
    let advanced = owner
        .control(
            ready.token,
            Some(action.revision),
            VirtualAutomationOperation::Advance { delta_ms: 100 },
        )
        .unwrap();
    let watch = owner
        .watch_arxml(
            &ready.instance_id,
            ready.token,
            advanced.revision,
            selected.revision,
        )
        .unwrap();
    let position = watch
        .items
        .iter()
        .find(|i| i.message_name == "ServoStatus" && i.signal_name == "ModelPosition")
        .unwrap()
        .sample
        .as_ref()
        .unwrap();
    assert_eq!(position.sample.raw_value(), 10);
    assert_eq!(position.sample.physical_value().unwrap().display(), "1");
    assert_eq!(position.sample.physical_value().unwrap().unit(), Some("%"));
    assert_eq!(
        position.source.sequence,
        advanced.state.latest_status.as_ref().unwrap().raw_sequence
    );
    assert!(
        owner
            .watch_arxml(
                "wrong-owner",
                ready.token,
                advanced.revision,
                selected.revision
            )
            .is_err()
    );
    assert!(
        owner
            .watch_arxml(
                &ready.instance_id,
                ready.token + 1,
                advanced.revision,
                selected.revision
            )
            .is_err()
    );
    assert!(
        owner
            .watch_arxml(
                &ready.instance_id,
                ready.token,
                at_zero.revision,
                selected.revision
            )
            .is_err()
    );
    assert!(
        owner
            .watch_arxml(
                &ready.instance_id,
                ready.token,
                advanced.revision,
                selected.revision + 1
            )
            .is_err()
    );
    let mut last = advanced;
    for _ in 0..7 {
        last = owner
            .control(
                ready.token,
                Some(last.revision),
                VirtualAutomationOperation::Advance { delta_ms: 1000 },
            )
            .unwrap();
    }
    let retained = owner
        .watch_arxml(
            &ready.instance_id,
            ready.token,
            last.revision,
            selected.revision,
        )
        .unwrap();
    assert!(retained.omitted_observations > 0);
    assert!(
        retained
            .items
            .iter()
            .find(|i| i.signal_name == "CommandFlags")
            .unwrap()
            .sample
            .is_none(),
        "evicted command must not persist as current"
    );
    assert!(
        retained
            .items
            .iter()
            .find(|i| i.signal_name == "ModelPosition")
            .unwrap()
            .sample
            .is_some()
    );
    assert_eq!(owner.current().unwrap(), last);
    let cleared = owner
        .clear_arxml(ready.token, last.revision, selected.revision)
        .unwrap();
    assert!(
        owner
            .watch_arxml(
                &ready.instance_id,
                ready.token,
                last.revision,
                cleared.revision
            )
            .is_err()
    );
    let stopped = owner
        .control(
            ready.token,
            Some(last.revision),
            VirtualAutomationOperation::Stop,
        )
        .unwrap();
    let replacement = owner.open(workspace(), Some(stopped.revision)).unwrap();
    assert_ne!(replacement.token, ready.token);
    assert!(
        owner
            .watch_arxml(
                &ready.instance_id,
                ready.token,
                replacement.revision,
                cleared.revision
            )
            .is_err()
    );
}

#[test]
fn same_signal_name_on_two_messages_remains_message_scoped() {
    let mut xml = include_str!("../../../examples/arxml/virtual-servo.arxml")
        .replace("/Signals/CommandTarget", "/Signals/ModelPosition");
    for tag in ["I-SIGNAL", "SYSTEM-SIGNAL"] {
        let start = xml
            .find(&format!(
                "<{tag}>\n          <SHORT-NAME>CommandTarget</SHORT-NAME>"
            ))
            .unwrap();
        let close = format!("</{tag}>");
        let end = start + xml[start..].find(&close).unwrap() + close.len();
        xml.replace_range(start..end, "");
    }
    let mut owner = SharedVirtualWorkspace::default();
    let ready = owner.open(workspace(), Some(0)).unwrap();
    let selected = owner
        .install_arxml(
            ready.token,
            ready.revision,
            0,
            prepare_virtual_arxml(&xml).unwrap(),
        )
        .unwrap();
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
    let watch = owner
        .watch_arxml(
            &ready.instance_id,
            ready.token,
            after.revision,
            selected.revision,
        )
        .unwrap();
    let values = watch
        .items
        .iter()
        .filter(|item| item.signal_name == "ModelPosition")
        .map(|item| {
            (
                item.message_name.as_str(),
                item.identifier,
                item.sample.as_ref().unwrap().sample.raw_value(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        values,
        [("ServoCommand", 0x100, 600), ("ServoStatus", 0x101, 10)]
    );
}

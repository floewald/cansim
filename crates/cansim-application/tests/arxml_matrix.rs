use cansim_application::{
    MotorWorkspaceAction, MotorWorkspaceDefinition, MotorWorkspaceSpec, SharedVirtualWorkspace,
    VirtualAutomationOperation, inspect_arxml_matrix,
};

const EXAMPLE: &str = include_str!("../../../examples/arxml/virtual-servo.arxml");

#[test]
fn inspects_real_profile_without_a_run_and_keeps_source_identity() {
    let owner = SharedVirtualWorkspace::default();
    let before = owner.arxml_selection();
    assert!(owner.current().is_err());
    let matrix = inspect_arxml_matrix(EXAMPLE).unwrap();
    assert_eq!(matrix.profile, "cansim-arxml-can-v1");
    assert_eq!(
        matrix.source_digest,
        "97b286c371d06fe124e405d35eba27431a7cecb29a8921f47d66269602f41f02"
    );
    assert_eq!(matrix.channel.name, "VirtualCAN");
    assert_eq!(matrix.channel.path, "/Clusters/VirtualServo/VirtualCAN");
    assert_eq!(matrix.channel.messages.len(), 3);
    let command = matrix
        .channel
        .messages
        .iter()
        .find(|m| m.name == "ServoCommand")
        .unwrap();
    assert_eq!((command.identifier, command.payload_length), (0x100, 3));
    let target = command
        .signals
        .iter()
        .find(|s| s.name == "CommandTarget")
        .unwrap();
    assert_eq!((target.start_bit, target.bit_length), (0, 16));
    assert_eq!(target.encoding, "unsigned-little-endian");
    assert_eq!((target.raw_minimum, target.raw_maximum), (0, 65535));
    assert!(target.named_values.is_empty());
    let flags = command
        .signals
        .iter()
        .find(|s| s.name == "CommandFlags")
        .unwrap();
    assert_eq!(
        flags
            .named_values
            .iter()
            .map(|value| (value.raw_value, value.label.as_str()))
            .collect::<Vec<_>>(),
        [(0, "Disabled command"), (1, "Enable command")]
    );
    let probe = matrix
        .channel
        .messages
        .iter()
        .find(|m| m.name == "OffsetProbe")
        .unwrap();
    let crossing = probe
        .signals
        .iter()
        .find(|s| s.name == "CrossByteValue")
        .unwrap();
    assert_eq!((crossing.start_bit, crossing.bit_length), (13, 9));
    assert_eq!((crossing.raw_minimum, crossing.raw_maximum), (0, 511));
    assert!(owner.current().is_err());
    assert_eq!(owner.arxml_selection(), before);
    let modified = format!("{EXAMPLE}\n");
    assert_ne!(
        matrix.source_digest,
        inspect_arxml_matrix(&modified).unwrap().source_digest
    );
}

#[test]
fn invalid_or_unsupported_semantics_fail_instead_of_being_hidden() {
    let invalid = inspect_arxml_matrix("not XML").unwrap_err();
    assert!(!invalid.is_empty());
    let unsupported = EXAMPLE.replacen(
        "<SHORT-NAME>CommandTarget</SHORT-NAME>",
        "<SHORT-NAME>CommandTarget</SHORT-NAME><COMPU-METHOD-REF>ignored</COMPU-METHOD-REF>",
        1,
    );
    let error = inspect_arxml_matrix(&unsupported).unwrap_err();
    assert!(error.contains("unsupported"), "{error}");
    let too_large = format!("{EXAMPLE}{}", " ".repeat(32769));
    assert!(
        inspect_arxml_matrix(&too_large)
            .unwrap_err()
            .contains("32768")
    );
}

#[test]
fn inspecting_or_rejecting_a_source_does_not_change_an_active_workspace() {
    let mut owner = SharedVirtualWorkspace::default();
    let definition = MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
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
    .unwrap();
    let ready = owner.open(definition, Some(0)).unwrap();
    let before = owner
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    let selection = owner.arxml_selection();
    assert!(inspect_arxml_matrix(EXAMPLE).is_ok());
    assert!(inspect_arxml_matrix("invalid").is_err());
    assert_eq!(owner.current().unwrap(), before);
    assert_eq!(owner.arxml_selection(), selection);
}

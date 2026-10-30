use cansim_core::{
    CanFdFlags, CanFrame, CanFrameForm, CanIdentifier, ClassicDlc, ErrorStateIndicator,
};
use cansim_definition::StructuralRejection;
use cansim_definition::{DbcImportError, FrameDecodeOutcome, SignalValidationWarning, import_dbc};

const MOTOR_V1_DBC: &str = include_str!("../../../fixtures/dbc/motor-v1-command-v0.dbc");

#[test]
fn embedded_profile_parses_its_single_classic_motor_command_message() {
    let definition = import_dbc(MOTOR_V1_DBC).expect("the checked-in profile must parse");

    assert_eq!(definition.messages().len(), 1);
    let message = &definition.messages()[0];
    assert_eq!(message.name(), "MotorCommand");
    assert_eq!(message.identifier(), 0x100);
    assert_eq!(message.payload_length(), 3);
    assert_eq!(
        message
            .signals()
            .iter()
            .map(|signal| signal.name())
            .collect::<Vec<_>>(),
        ["Enabled", "Direction", "SpeedPercent"]
    );
}

#[test]
fn known_classic_bytes_decode_with_enum_labels_and_units() {
    let definition = import_dbc(MOTOR_V1_DBC).unwrap();
    let frame = classic(0x100, &[1, 2, 100]);
    let original_frame = frame.clone();

    let FrameDecodeOutcome::Decoded(message) = definition.decode(&frame) else {
        panic!("expected the profile to decode the known command");
    };

    assert_eq!(message.message_name(), "MotorCommand");
    assert_eq!(message.samples().len(), 3);
    assert_eq!(message.samples()[0].raw_value(), 1);
    assert_eq!(message.samples()[0].enum_label(), Some("Enabled"));
    assert_eq!(message.samples()[0].unit(), "");
    assert_eq!(message.samples()[1].raw_value(), 2);
    assert_eq!(message.samples()[1].enum_label(), Some("Reverse"));
    assert_eq!(message.samples()[2].raw_value(), 100);
    assert_eq!(message.samples()[2].unit(), "%");
    assert!(
        message
            .samples()
            .iter()
            .all(|sample| sample.warnings().is_empty())
    );
    assert_eq!(
        frame, original_frame,
        "decoding must not mutate raw evidence"
    );
}

#[test]
fn out_of_range_values_remain_decoded_samples_with_visible_warnings() {
    let definition = import_dbc(MOTOR_V1_DBC).unwrap();
    let frame = classic(0x100, &[2, 3, 101]);

    let FrameDecodeOutcome::Decoded(message) = definition.decode(&frame) else {
        panic!("a structurally valid frame must remain decodable");
    };

    assert_eq!(message.samples()[0].raw_value(), 2);
    assert_eq!(message.samples()[1].raw_value(), 3);
    assert_eq!(message.samples()[2].raw_value(), 101);
    assert!(message.samples().iter().all(|sample| {
        matches!(
            sample.warnings(),
            [SignalValidationWarning::OutsideDeclaredRange { .. }]
        )
    }));
}

#[test]
fn same_numeric_extended_identifier_does_not_match_the_standard_profile() {
    let definition = import_dbc(MOTOR_V1_DBC).unwrap();
    let frame =
        CanFrame::classic_data(CanIdentifier::extended(0x100).unwrap(), &[1, 0, 50]).unwrap();

    assert_eq!(
        definition.decode(&frame),
        FrameDecodeOutcome::NoMatchingMessage
    );
}

#[test]
fn same_standard_identifier_with_wrong_form_or_length_is_structurally_rejected() {
    let definition = import_dbc(MOTOR_V1_DBC).unwrap();
    let identifier = CanIdentifier::standard(0x100).unwrap();
    let remote = CanFrame::classic_remote(identifier, ClassicDlc::new(3).unwrap());
    let fd = CanFrame::fd_data(
        identifier,
        &[1, 0, 50],
        CanFdFlags::new(false, ErrorStateIndicator::ErrorActive),
    )
    .unwrap();

    assert_eq!(
        definition.decode(&remote).structural_rejection(),
        Some(&StructuralRejection::WrongFrameForm {
            expected: CanFrameForm::ClassicData,
            actual: CanFrameForm::ClassicRemote,
        })
    );
    assert_eq!(
        definition.decode(&fd).structural_rejection(),
        Some(&StructuralRejection::WrongFrameForm {
            expected: CanFrameForm::ClassicData,
            actual: CanFrameForm::FdData,
        })
    );
    assert_eq!(
        definition
            .decode(&classic(0x100, &[1, 0]))
            .structural_rejection(),
        Some(&StructuralRejection::WrongPayloadLength {
            expected: 3,
            actual: 2,
        })
    );
}

#[test]
fn unsupported_profile_syntax_fails_with_a_line_and_reason() {
    let error = import_dbc(
        "BO_ 256 MotorCommand: 3 MotorController\n SG_ Flag : 0|1@0+ (1,0) [0|1] \"\" MotorEcu\n",
    )
    .expect_err("Motorola fields are outside the locked profile");

    assert!(matches!(error, DbcImportError { line: 2, .. }));
    assert!(error.to_string().contains("@1+"));
}

#[test]
fn value_table_entries_must_fit_the_field_and_declared_range() {
    let out_of_range = import_dbc(
        "BO_ 256 MotorCommand: 1 MotorController\n SG_ Flag : 0|8@1+ (1,0) [0|1] \"\" MotorEcu\nVAL_ 256 Flag 2 \"Impossible\";\n",
    )
    .expect_err("a value-table label must not bless an out-of-range raw value");
    assert!(out_of_range.reason.contains("declared range"));

    let too_wide = import_dbc(
        "BO_ 256 MotorCommand: 1 MotorController\n SG_ Flag : 0|1@1+ (1,0) [0|3] \"\" MotorEcu\nVAL_ 256 Flag 2 \"TooWide\";\n",
    )
    .expect_err("a value-table label must fit the signal bit width");
    assert!(too_wide.reason.contains("cannot fit"));
}

fn classic(identifier: u32, payload: &[u8]) -> CanFrame {
    CanFrame::classic_data(CanIdentifier::standard(identifier).unwrap(), payload).unwrap()
}

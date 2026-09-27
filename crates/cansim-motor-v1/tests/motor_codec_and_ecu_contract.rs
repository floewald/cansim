use cansim_core::{
    CanFdFlags, CanFrame, CanFrameForm, CanIdentifier, ClassicDlc, ErrorStateIndicator,
};
use cansim_motor_v1::{
    MOTOR_COMMAND_ID, MOTOR_STATUS_FD_FLAGS, MOTOR_STATUS_FD_ID, MotorCommand,
    MotorCommandFrameDisposition, MotorCommandFrameError, MotorDirection, MotorEcu,
    MotorEcuCommandResult, MotorStatusFrameError, decode_motor_command, decode_motor_status,
    encode_motor_command,
};

#[test]
fn command_codec_uses_the_exact_three_byte_classic_can_contract() {
    let command = MotorCommand::new(true, MotorDirection::Forward, 75).unwrap();

    let frame = encode_motor_command(command);

    assert_eq!(frame.identifier().raw(), MOTOR_COMMAND_ID);
    assert!(frame.identifier().is_standard());
    assert_eq!(frame.form(), CanFrameForm::ClassicData);
    assert_eq!(frame.data_length_code(), 3);
    assert_eq!(frame.payload(), Some(&[1, 1, 75][..]));
    assert_eq!(
        decode_motor_command(&frame),
        MotorCommandFrameDisposition::Accepted(command)
    );
}

#[test]
fn non_motor_traffic_is_ignored_but_malformed_addressed_traffic_is_rejected() {
    let other_id = CanIdentifier::standard(0x102).unwrap();
    let other_frame = CanFrame::classic_data(other_id, &[1, 1, 100]).unwrap();
    assert_eq!(
        decode_motor_command(&other_frame),
        MotorCommandFrameDisposition::Ignored
    );

    let command_id = CanIdentifier::standard(MOTOR_COMMAND_ID).unwrap();
    let wrong_form = CanFrame::classic_remote(command_id, ClassicDlc::new(3).unwrap());
    assert_eq!(
        decode_motor_command(&wrong_form),
        MotorCommandFrameDisposition::Rejected(MotorCommandFrameError::WrongFrameForm {
            actual: CanFrameForm::ClassicRemote,
        })
    );

    let short_payload = CanFrame::classic_data(command_id, &[1, 1]).unwrap();
    assert_eq!(
        decode_motor_command(&short_payload),
        MotorCommandFrameDisposition::Rejected(MotorCommandFrameError::UnexpectedPayloadLength {
            actual: 2
        })
    );

    let invalid_enabled = CanFrame::classic_data(command_id, &[2, 1, 1]).unwrap();
    assert_eq!(
        decode_motor_command(&invalid_enabled),
        MotorCommandFrameDisposition::Rejected(MotorCommandFrameError::InvalidEnabled { value: 2 })
    );

    let invalid_direction = CanFrame::classic_data(command_id, &[1, 3, 1]).unwrap();
    assert_eq!(
        decode_motor_command(&invalid_direction),
        MotorCommandFrameDisposition::Rejected(MotorCommandFrameError::InvalidDirection {
            value: 3
        })
    );

    let invalid_speed = CanFrame::classic_data(command_id, &[1, 1, 101]).unwrap();
    assert_eq!(
        decode_motor_command(&invalid_speed),
        MotorCommandFrameDisposition::Rejected(MotorCommandFrameError::SpeedPercentOutOfRange {
            value: 101
        })
    );
}

#[test]
fn identifier_format_is_part_of_the_fixture_message_identity() {
    let extended_command = CanFrame::classic_data(
        CanIdentifier::extended(MOTOR_COMMAND_ID).unwrap(),
        &[1, 1, 100],
    )
    .unwrap();
    assert_eq!(
        decode_motor_command(&extended_command),
        MotorCommandFrameDisposition::Ignored
    );

    let extended_status_identifier = CanIdentifier::extended(MOTOR_STATUS_FD_ID).unwrap();
    let extended_status =
        CanFrame::fd_data(extended_status_identifier, &[0; 16], MOTOR_STATUS_FD_FLAGS).unwrap();
    assert_eq!(
        decode_motor_status(&extended_status),
        Err(MotorStatusFrameError::UnexpectedIdentifier {
            actual: extended_status_identifier,
        })
    );
}

#[test]
fn ecu_only_changes_its_pending_command_after_an_exact_valid_command() {
    let mut ecu = MotorEcu::new();
    let valid =
        encode_motor_command(MotorCommand::new(true, MotorDirection::Forward, 100).unwrap());
    assert_eq!(
        ecu.receive_command_frame(&valid),
        MotorEcuCommandResult::Accepted
    );

    let invalid = CanFrame::classic_data(
        CanIdentifier::standard(MOTOR_COMMAND_ID).unwrap(),
        &[1, 3, 100],
    )
    .unwrap();
    assert_eq!(
        ecu.receive_command_frame(&invalid),
        MotorEcuCommandResult::Rejected(MotorCommandFrameError::InvalidDirection { value: 3 })
    );

    let ignored =
        CanFrame::classic_data(CanIdentifier::standard(0x102).unwrap(), &[0, 0, 0]).unwrap();
    assert_eq!(
        ecu.receive_command_frame(&ignored),
        MotorEcuCommandResult::Ignored
    );

    let state = ecu.tick_10ms();
    assert_eq!(state.position_centi_ticks(), 100);
    assert!(state.moving());
    assert_eq!(state.direction(), MotorDirection::Forward);
}

#[test]
fn ecu_publishes_exact_fd_status_and_advances_a_full_width_rolling_counter() {
    let mut ecu = MotorEcu::new();
    let command =
        encode_motor_command(MotorCommand::new(true, MotorDirection::Forward, 100).unwrap());
    assert_eq!(
        ecu.receive_command_frame(&command),
        MotorEcuCommandResult::Accepted
    );
    for _ in 0..10 {
        ecu.tick_10ms();
    }

    let first = ecu.next_status_frame();
    assert_eq!(first.identifier().raw(), MOTOR_STATUS_FD_ID);
    assert!(first.identifier().is_standard());
    assert_eq!(first.form(), CanFrameForm::FdData);
    assert_eq!(first.data_length_code(), 10);
    assert_eq!(first.fd_flags(), Some(MOTOR_STATUS_FD_FLAGS));
    assert_eq!(first.payload().unwrap().len(), 16);
    assert_eq!(
        first.payload().unwrap(),
        &[10, 0, 0b0000_0011, 100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );

    let decoded = decode_motor_status(&first).unwrap();
    assert_eq!(decoded.position_ticks(), 10);
    assert!(decoded.moving());
    assert_eq!(decoded.direction(), MotorDirection::Forward);
    assert_eq!(decoded.speed_percent(), 100);
    assert!(!decoded.at_min_end_stop());
    assert!(!decoded.at_max_end_stop());
    assert_eq!(decoded.rolling_counter(), 0);

    let second = ecu.next_status_frame();
    assert_eq!(decode_motor_status(&second).unwrap().rolling_counter(), 1);
}

#[test]
fn status_rolling_counter_wraps_after_its_full_eight_bit_range() {
    let mut ecu = MotorEcu::new();

    for expected_counter in 0..=u8::MAX {
        let status = decode_motor_status(&ecu.next_status_frame()).unwrap();
        assert_eq!(status.rolling_counter(), expected_counter);
    }

    assert_eq!(
        decode_motor_status(&ecu.next_status_frame())
            .unwrap()
            .rolling_counter(),
        0
    );
}

#[test]
fn stopped_endpoint_status_reports_effective_stop_and_zero_speed() {
    let mut ecu = MotorEcu::new();
    let command =
        encode_motor_command(MotorCommand::new(true, MotorDirection::Reverse, 100).unwrap());
    assert_eq!(
        ecu.receive_command_frame(&command),
        MotorEcuCommandResult::Accepted
    );
    ecu.tick_10ms();

    let status = decode_motor_status(&ecu.next_status_frame()).unwrap();
    assert_eq!(status.position_ticks(), 0);
    assert!(!status.moving());
    assert_eq!(status.direction(), MotorDirection::Stop);
    assert_eq!(status.speed_percent(), 0);
    assert!(status.at_min_end_stop());
    assert!(!status.at_max_end_stop());
}

#[test]
fn status_decoder_rejects_wrong_fd_flags_and_non_zero_reserved_bytes() {
    let status_id = CanIdentifier::standard(MOTOR_STATUS_FD_ID).unwrap();
    let unexpected_flags = CanFrame::fd_data(
        status_id,
        &[0; 16],
        CanFdFlags::new(true, ErrorStateIndicator::ErrorActive),
    )
    .unwrap();
    assert_eq!(
        decode_motor_status(&unexpected_flags),
        Err(MotorStatusFrameError::UnexpectedFdFlags {
            actual: CanFdFlags::new(true, ErrorStateIndicator::ErrorActive),
        })
    );

    let non_zero_reserved = CanFrame::fd_data(
        status_id,
        &[0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        MOTOR_STATUS_FD_FLAGS,
    )
    .unwrap();
    assert_eq!(
        decode_motor_status(&non_zero_reserved),
        Err(MotorStatusFrameError::ReservedPayloadBytesNonZero)
    );
}

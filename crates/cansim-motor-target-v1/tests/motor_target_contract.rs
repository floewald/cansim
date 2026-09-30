use cansim_core::{CanFrame, CanFrameForm, CanIdentifier, ClassicDlc};
use cansim_motor_target_v1::{
    MOTOR_COMMAND_ID, MOTOR_HEARTBEAT_ID, MOTOR_STATUS_CLASSIC_ID, MotorCommandFrameDisposition,
    MotorCommandFrameError, MotorEcu, MotorEcuCommandResult, MotorHeartbeat, MotorPlant,
    MotorPlantError, MotorStatusFrameError, TargetCommand, decode_motor_command,
    decode_motor_heartbeat, decode_motor_status, encode_motor_command,
};

#[test]
fn command_codec_uses_the_exact_target_position_classic_can_contract() {
    let command = TargetCommand::move_to(725).unwrap();

    let frame = encode_motor_command(command);

    assert_eq!(frame.identifier().raw(), MOTOR_COMMAND_ID);
    assert!(frame.identifier().is_standard());
    assert_eq!(frame.form(), CanFrameForm::ClassicData);
    assert_eq!(frame.payload(), Some(&[0xd5, 0x02, 0x01][..]));
    assert_eq!(
        decode_motor_command(&frame),
        MotorCommandFrameDisposition::Accepted(command)
    );
}

#[test]
fn malformed_or_near_miss_command_never_decodes_as_target_fixture_input() {
    let extended = CanFrame::classic_data(
        CanIdentifier::extended(MOTOR_COMMAND_ID).unwrap(),
        &[0xd5, 0x02, 0x01],
    )
    .unwrap();
    assert_eq!(
        decode_motor_command(&extended),
        MotorCommandFrameDisposition::Ignored
    );

    let command_id = CanIdentifier::standard(MOTOR_COMMAND_ID).unwrap();
    let remote = CanFrame::classic_remote(command_id, ClassicDlc::new(3).unwrap());
    assert_eq!(
        decode_motor_command(&remote),
        MotorCommandFrameDisposition::Rejected(MotorCommandFrameError::WrongFrameForm {
            actual: CanFrameForm::ClassicRemote,
        })
    );
    let reserved_flag = CanFrame::classic_data(command_id, &[0xd5, 0x02, 0x81]).unwrap();
    assert_eq!(
        decode_motor_command(&reserved_flag),
        MotorCommandFrameDisposition::Rejected(MotorCommandFrameError::ReservedControlBits {
            value: 0x81,
        })
    );
    let impossible_target = CanFrame::classic_data(command_id, &[0xe9, 0x03, 0x01]).unwrap();
    assert_eq!(
        decode_motor_command(&impossible_target),
        MotorCommandFrameDisposition::Rejected(MotorCommandFrameError::TargetOutOfRange {
            value: 1001,
        })
    );
    let disabled_nonzero = CanFrame::classic_data(command_id, &[1, 0, 0]).unwrap();
    assert_eq!(
        decode_motor_command(&disabled_nonzero),
        MotorCommandFrameDisposition::Rejected(MotorCommandFrameError::DisabledTargetMustBeZero {
            value: 1,
        })
    );
}

#[test]
fn ecu_moves_toward_target_without_overshoot_and_stop_holds_current_position() {
    let mut ecu = MotorEcu::new();
    assert_eq!(
        ecu.receive_command_frame(&encode_motor_command(TargetCommand::move_to(3).unwrap())),
        MotorEcuCommandResult::Accepted
    );

    for _ in 0..3 {
        ecu.tick_10ms();
    }
    assert_eq!(ecu.plant_state().position_ticks(), 3);
    assert!(!ecu.plant_state().moving());

    assert_eq!(
        ecu.receive_command_frame(&encode_motor_command(TargetCommand::stop())),
        MotorEcuCommandResult::Accepted
    );
    ecu.tick_10ms();
    assert_eq!(ecu.plant_state().position_ticks(), 3);
    assert!(!ecu.plant_state().moving());
}

#[test]
fn stop_immediately_publishes_a_nonmoving_hold_status_between_plant_ticks() {
    let mut ecu = MotorEcu::new();
    ecu.receive_command_frame(&encode_motor_command(TargetCommand::move_to(25).unwrap()));
    ecu.tick_10ms();
    assert!(ecu.plant_state().moving());

    ecu.receive_command_frame(&encode_motor_command(TargetCommand::stop()));
    let status = ecu.next_status_frame();

    assert_eq!(
        status.payload(),
        Some(&[1, 0, 1, 0, 0b0000_0000, 0, 100, 0][..])
    );
    let decoded = decode_motor_status(&status).unwrap();
    assert!(!decoded.enabled());
    assert!(!decoded.moving());
    assert_eq!(
        decoded.actual_position_ticks(),
        decoded.target_position_ticks()
    );
}

#[test]
fn direct_plant_target_validation_preserves_the_last_valid_state() {
    let mut plant = MotorPlant::new();

    assert_eq!(
        plant.tick_toward(true, 1001),
        Err(MotorPlantError::TargetOutOfRange { target_ticks: 1001 })
    );
    assert_eq!(plant.state().position_ticks(), 0);
    assert!(!plant.state().moving());
}

#[test]
fn exact_status_and_heartbeat_bytes_are_stable_and_decodable() {
    let mut ecu = MotorEcu::new();
    ecu.receive_command_frame(&encode_motor_command(TargetCommand::move_to(725).unwrap()));
    for _ in 0..10 {
        ecu.tick_10ms();
    }

    let status = ecu.next_status_frame();
    assert_eq!(status.identifier().raw(), MOTOR_STATUS_CLASSIC_ID);
    assert_eq!(status.form(), CanFrameForm::ClassicData);
    assert_eq!(
        status.payload(),
        Some(&[10, 0, 0xd5, 0x02, 0b0000_0011, 0, 100, 0][..])
    );
    let decoded_status = decode_motor_status(&status).unwrap();
    assert_eq!(decoded_status.actual_position_ticks(), 10);
    assert_eq!(decoded_status.target_position_ticks(), 725);
    assert!(decoded_status.enabled());
    assert!(decoded_status.moving());
    assert_eq!(decoded_status.rolling_counter(), 0);

    let heartbeat = ecu.next_heartbeat_frame();
    assert_eq!(heartbeat.identifier().raw(), MOTOR_HEARTBEAT_ID);
    assert_eq!(heartbeat.payload(), Some(&[0x01, 0][..]));
    assert_eq!(
        decode_motor_heartbeat(&heartbeat).unwrap(),
        MotorHeartbeat::ready(0)
    );
}

#[test]
fn malformed_command_cannot_change_a_stored_target() {
    let mut ecu = MotorEcu::new();
    ecu.receive_command_frame(&encode_motor_command(TargetCommand::move_to(25).unwrap()));
    let invalid = CanFrame::classic_data(
        CanIdentifier::standard(MOTOR_COMMAND_ID).unwrap(),
        &[0, 0, 0x02],
    )
    .unwrap();
    assert_eq!(
        ecu.receive_command_frame(&invalid),
        MotorEcuCommandResult::Rejected(MotorCommandFrameError::ReservedControlBits {
            value: 0x02
        })
    );

    for _ in 0..10 {
        ecu.tick_10ms();
    }
    assert_eq!(ecu.plant_state().position_ticks(), 10);
}

#[test]
fn status_decoder_rejects_nonzero_reserved_fields() {
    let status = CanFrame::classic_data(
        CanIdentifier::standard(MOTOR_STATUS_CLASSIC_ID).unwrap(),
        &[0, 0, 0, 0, 0xf0, 0, 100, 0],
    )
    .unwrap();
    assert_eq!(
        decode_motor_status(&status),
        Err(MotorStatusFrameError::ReservedFlagsNonZero { value: 0xf0 })
    );
}

#[test]
fn status_and_heartbeat_counters_wrap_and_endpoint_flags_have_exact_bytes() {
    let mut ecu = MotorEcu::new();
    assert_eq!(
        ecu.next_status_frame().payload(),
        Some(&[0, 0, 0, 0, 0b0000_0100, 0, 100, 0][..])
    );

    for expected in 1..=u8::MAX {
        assert_eq!(
            decode_motor_status(&ecu.next_status_frame())
                .unwrap()
                .rolling_counter(),
            expected
        );
    }
    assert_eq!(
        decode_motor_status(&ecu.next_status_frame())
            .unwrap()
            .rolling_counter(),
        0
    );

    for expected in 0..=u8::MAX {
        assert_eq!(
            decode_motor_heartbeat(&ecu.next_heartbeat_frame())
                .unwrap()
                .counter(),
            expected
        );
    }
    assert_eq!(
        decode_motor_heartbeat(&ecu.next_heartbeat_frame())
            .unwrap()
            .counter(),
        0
    );

    ecu.receive_command_frame(&encode_motor_command(TargetCommand::move_to(1000).unwrap()));
    for _ in 0..1000 {
        ecu.tick_10ms();
    }
    assert_eq!(
        ecu.next_status_frame().payload(),
        Some(&[0xe8, 0x03, 0xe8, 0x03, 0b0000_1001, 1, 100, 0][..])
    );
}

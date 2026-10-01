use cansim_application::StagedMotorTarget;
use cansim_motor_target_v1::{MOTOR_COMMAND_ID, decode_motor_command};

#[test]
fn staging_creates_only_the_exact_enabled_motor_target_fixture_frame() {
    let staged = StagedMotorTarget::move_to(725).unwrap();
    let frame = staged.frame();

    assert_eq!(staged.target_ticks(), 725);
    assert_eq!(frame.identifier().raw(), MOTOR_COMMAND_ID);
    assert_eq!(frame.payload(), Some(&[0xd5, 0x02, 0x01][..]));
    assert!(matches!(
        decode_motor_command(&frame),
        cansim_motor_target_v1::MotorCommandFrameDisposition::Accepted(_)
    ));
}

#[test]
fn staging_rejects_out_of_range_target_before_any_future_adapter_boundary() {
    assert!(StagedMotorTarget::move_to(1001).is_err());
}

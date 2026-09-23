use cansim_application::{
    MOTOR_DEMO_DURATION_NANOS, MotorDemoRawFrameForm, MotorDemoTraceKind, run_motor_demo,
};
use cansim_motor_v1::MotorDirection;

#[test]
fn built_in_demo_produces_one_second_of_deterministic_motor_trace_data() {
    let report = run_motor_demo().unwrap();

    assert_eq!(report.duration_nanos(), MOTOR_DEMO_DURATION_NANOS);
    let state = report.final_state();
    assert_eq!(state.position_ticks(), 100);
    assert!(state.moving());
    assert_eq!(state.direction(), MotorDirection::Forward);
    assert!(!state.at_min_end_stop());
    assert!(!state.at_max_end_stop());

    let rows = report.trace_rows();
    assert_eq!(rows.len(), 11);
    assert_eq!(rows[0].at_nanos(), 0);
    assert_eq!(rows[0].identifier(), 0x100);
    assert_eq!(rows[0].raw_form(), MotorDemoRawFrameForm::ClassicCanData);
    assert_eq!(rows[0].raw_payload(), [1, 1, 100]);
    assert!(
        matches!(rows[0].kind(), MotorDemoTraceKind::Command(command)
        if command.enabled() && command.direction() == MotorDirection::Forward && command.speed_percent() == 100)
    );

    for (index, row) in rows[1..].iter().enumerate() {
        let expected_position = u16::try_from((index + 1) * 10).unwrap();
        let expected_counter = u8::try_from(index).unwrap();
        assert_eq!(
            row.at_nanos(),
            u64::try_from(index + 1).unwrap() * 100_000_000
        );
        assert_eq!(row.identifier(), 0x101);
        assert_eq!(row.raw_form(), MotorDemoRawFrameForm::CanFdData);
        assert!(matches!(row.kind(), MotorDemoTraceKind::Status(status)
            if status.position_ticks() == expected_position
                && status.moving()
                && status.direction() == MotorDirection::Forward
                && status.speed_percent() == 100
                && status.rolling_counter() == expected_counter));
    }
}

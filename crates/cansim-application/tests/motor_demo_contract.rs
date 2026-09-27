use cansim_application::{
    MOTOR_DEMO_DURATION_NANOS, MotorDemoPreset, MotorDemoRawFrameForm, MotorDemoSession,
    MotorDemoTraceKind, MotorTraceQuery, run_motor_demo, run_motor_demo_preset,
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

#[test]
fn forward_stop_reverse_preset_is_a_deterministic_virtual_panel_target() {
    let report = run_motor_demo_preset(MotorDemoPreset::ForwardStopReverse).unwrap();

    assert_eq!(report.preset(), MotorDemoPreset::ForwardStopReverse);
    let state = report.final_state();
    assert_eq!(state.position_ticks(), 10);
    assert!(state.moving());
    assert_eq!(state.direction(), MotorDirection::Reverse);

    let commands: Vec<_> = report
        .trace_rows()
        .iter()
        .filter(|row| matches!(row.kind(), MotorDemoTraceKind::Command(_)))
        .collect();
    assert_eq!(commands.len(), 3);
    assert_eq!(commands[0].at_nanos(), 0);
    assert!(
        matches!(commands[0].kind(), MotorDemoTraceKind::Command(command)
        if command.enabled() && command.direction() == MotorDirection::Forward && command.speed_percent() == 100)
    );
    assert_eq!(commands[1].at_nanos(), 400_000_000);
    assert!(
        matches!(commands[1].kind(), MotorDemoTraceKind::Command(command)
        if !command.enabled() && command.direction() == MotorDirection::Stop && command.speed_percent() == 0)
    );
    assert_eq!(commands[2].at_nanos(), 700_000_000);
    assert!(
        matches!(commands[2].kind(), MotorDemoTraceKind::Command(command)
        if command.enabled() && command.direction() == MotorDirection::Reverse && command.speed_percent() == 100)
    );

    let statuses: Vec<_> = report
        .trace_rows()
        .iter()
        .filter_map(|row| match row.kind() {
            MotorDemoTraceKind::Status(status) => Some((row.at_nanos(), status)),
            MotorDemoTraceKind::Command(_) => None,
        })
        .collect();
    assert_eq!(statuses.len(), 10);
    assert!(matches!(statuses[3].1, status
        if status.position_ticks() == 40 && status.moving()));
    assert!(matches!(statuses[4].1, status
        if status.position_ticks() == 40 && !status.moving() && status.direction() == MotorDirection::Stop));
    assert!(matches!(statuses[9].1, status
        if status.position_ticks() == 10 && status.moving() && status.direction() == MotorDirection::Reverse));
}

#[test]
fn completed_demo_session_pages_the_same_raw_trace_without_mutating_it() {
    let session = MotorDemoSession::start(MotorDemoPreset::ForwardStopReverse).unwrap();
    let report = session.report().unwrap();
    let mut cursor = None;
    let mut observed_rows = 0;

    loop {
        let request = match cursor {
            Some(cursor) => MotorTraceQuery::after(cursor, 4).unwrap(),
            None => MotorTraceQuery::first(4).unwrap(),
        };
        let page = session.query_trace(request);
        observed_rows += page.observations().len();

        if !page.has_more() {
            assert_eq!(
                page.observations().last().unwrap().at().as_nanos(),
                1_000_000_000
            );
            break;
        }
        cursor = Some(page.next_cursor());
    }

    assert_eq!(observed_rows, report.trace_rows().len());
    assert_eq!(session.report().unwrap(), report);
}

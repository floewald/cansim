use cansim_application::{
    MAX_MOTOR_TRACE_PAGE_ROWS, MotorTraceQuery, MotorTraceQueryError, MotorV1TraceDecode,
    query_motor_v1_trace,
};
use cansim_core::{
    CanCapturePoint, CanFrame, CanFrameForm, CanIdentifier, CanObservationProvenance,
    VirtualInstant,
};
use cansim_motor_v1::{
    MOTOR_COMMAND_ID, MOTOR_STATUS_FD_ID, MOTOR_V1_CONTROLLER_ACTOR, MOTOR_V1_ENDPOINT,
    MOTOR_V1_MOTOR_ACTOR, MotorCommand, MotorDirection,
};

const ONE_SECOND: u64 = 1_000_000_000;

#[test]
fn bounded_pages_return_every_raw_observation_once_in_source_append_order() {
    let scenario = completed_forward_scenario();
    let expected_head = scenario.journal().entries().last().unwrap().sequence();
    let mut cursor = None;
    let mut sequences = Vec::new();
    let mut page_count = 0;

    loop {
        let query = match cursor {
            Some(cursor) => MotorTraceQuery::after(cursor, 4).unwrap(),
            None => MotorTraceQuery::first(4).unwrap(),
        };
        let page = query_motor_v1_trace(&scenario, query);
        page_count += 1;

        assert_eq!(page.journal_head(), Some(expected_head));
        assert!(page.observations().len() <= 4);
        for observation in page.observations() {
            sequences.push(observation.sequence().value());
        }

        if !page.has_more() {
            assert_eq!(page.next_cursor().sequence().unwrap().value(), 43);
            break;
        }
        cursor = Some(page.next_cursor());
    }

    assert_eq!(page_count, 3);
    assert_eq!(sequences, [3, 7, 11, 15, 19, 23, 27, 31, 35, 39, 43]);
}

#[test]
fn a_trace_query_is_passive_and_repeated_pages_are_identical() {
    let scenario = completed_forward_scenario();
    let now_before = scenario.now();
    let state_before = scenario.motor_state();
    let journal_before = scenario.journal().entries().to_vec();

    let query = MotorTraceQuery::first(5).unwrap();
    let first = query_motor_v1_trace(&scenario, query);
    let second = query_motor_v1_trace(&scenario, query);

    assert_eq!(first, second);
    assert_eq!(scenario.now(), now_before);
    assert_eq!(scenario.motor_state(), state_before);
    assert_eq!(scenario.journal().entries(), journal_before);
}

#[test]
fn trace_preserves_raw_observation_envelopes_and_adds_optional_motor_decoding() {
    let scenario = completed_forward_scenario();
    let page = query_motor_v1_trace(&scenario, MotorTraceQuery::first(2).unwrap());
    let command = &page.observations()[0];
    let status = &page.observations()[1];

    assert_eq!(command.sequence().value(), 3);
    assert_eq!(command.at(), VirtualInstant::ZERO);
    assert_eq!(command.raw().endpoint(), MOTOR_V1_ENDPOINT);
    assert_eq!(
        command.raw().capture_point(),
        CanCapturePoint::VirtualBusMonitor
    );
    assert_eq!(
        command.raw().provenance(),
        CanObservationProvenance::VirtualActor(MOTOR_V1_CONTROLLER_ACTOR)
    );
    assert_eq!(command.raw().caused_by_tx().unwrap().value(), 1);
    assert_eq!(command.frame().form(), CanFrameForm::ClassicData);
    assert_eq!(command.frame().payload().unwrap(), [1, 1, 100]);
    assert!(
        matches!(command.decode(), MotorV1TraceDecode::Command(value)
        if value.enabled() && value.direction() == MotorDirection::Forward && value.speed_percent() == 100)
    );

    assert_eq!(status.sequence().value(), 7);
    assert_eq!(status.at(), VirtualInstant::from_nanos(100_000_000));
    assert_eq!(
        status.raw().provenance(),
        CanObservationProvenance::VirtualActor(MOTOR_V1_MOTOR_ACTOR)
    );
    assert_eq!(status.raw().caused_by_tx().unwrap().value(), 2);
    assert_eq!(status.frame().form(), CanFrameForm::FdData);
    assert!(matches!(status.decode(), MotorV1TraceDecode::Status(value)
        if value.position_ticks() == 10 && value.rolling_counter() == 0));
}

#[test]
fn a_polling_cursor_returns_only_new_observations() {
    let mut scenario = cansim_motor_v1::MotorScenario::new();
    scenario
        .send_controller_command(MotorCommand::new(true, MotorDirection::Forward, 100).unwrap())
        .unwrap();
    let first = query_motor_v1_trace(&scenario, MotorTraceQuery::first(4).unwrap());
    assert_eq!(first.observations().len(), 1);

    let empty = query_motor_v1_trace(
        &scenario,
        MotorTraceQuery::after(first.next_cursor(), 4).unwrap(),
    );
    assert!(empty.observations().is_empty());
    assert_eq!(empty.next_cursor(), first.next_cursor());

    let later = CanFrame::classic_data(CanIdentifier::standard(0x555).unwrap(), &[0xaa]).unwrap();
    scenario.send_controller_frame(later).unwrap();
    let new_rows = query_motor_v1_trace(
        &scenario,
        MotorTraceQuery::after(first.next_cursor(), 4).unwrap(),
    );

    assert_eq!(new_rows.observations().len(), 1);
    assert_eq!(new_rows.observations()[0].sequence().value(), 7);
    assert_eq!(new_rows.observations()[0].frame().identifier().raw(), 0x555);
}

#[test]
fn repeated_trace_reads_do_not_change_a_deterministic_virtual_result() {
    let mut read_while_running = cansim_motor_v1::MotorScenario::new();
    let mut unread = cansim_motor_v1::MotorScenario::new();
    for scenario in [&mut read_while_running, &mut unread] {
        scenario
            .send_controller_command(MotorCommand::new(true, MotorDirection::Forward, 100).unwrap())
            .unwrap();
    }

    for target in [100_000_000, 400_000_000, ONE_SECOND] {
        read_while_running
            .advance_to(VirtualInstant::from_nanos(target))
            .unwrap();
        let _ = query_motor_v1_trace(&read_while_running, MotorTraceQuery::first(2).unwrap());
        unread
            .advance_to(VirtualInstant::from_nanos(target))
            .unwrap();
    }

    assert_eq!(read_while_running.motor_state(), unread.motor_state());
    assert_eq!(
        read_while_running.journal().entries(),
        unread.journal().entries()
    );
}

#[test]
fn unknown_and_malformed_motor_traffic_remain_raw_trace_evidence() {
    let mut scenario = cansim_motor_v1::MotorScenario::new();
    let unknown = CanFrame::classic_data(CanIdentifier::standard(0x555).unwrap(), &[0xaa]).unwrap();
    let malformed_motor = CanFrame::classic_data(
        CanIdentifier::standard(MOTOR_COMMAND_ID).unwrap(),
        &[1, 3, 100],
    )
    .unwrap();
    scenario.send_controller_frame(unknown).unwrap();
    scenario.send_controller_frame(malformed_motor).unwrap();

    let page = query_motor_v1_trace(&scenario, MotorTraceQuery::first(16).unwrap());
    let observed_identifiers: Vec<_> = page
        .observations()
        .iter()
        .map(|observation| observation.frame().identifier().raw())
        .collect();

    assert_eq!(observed_identifiers, [0x555, MOTOR_COMMAND_ID]);
    assert!(matches!(
        page.observations()[0].decode(),
        MotorV1TraceDecode::Other
    ));
    assert!(matches!(
        page.observations()[1].decode(),
        MotorV1TraceDecode::RejectedCommand(_)
    ));
    assert_eq!(scenario.motor_state().position_ticks(), 0);
}

#[test]
fn extended_identifiers_with_motor_numeric_values_are_unrelated_raw_traffic() {
    let mut scenario = cansim_motor_v1::MotorScenario::new();
    let extended_command = CanFrame::classic_data(
        CanIdentifier::extended(MOTOR_COMMAND_ID).unwrap(),
        &[1, 1, 100],
    )
    .unwrap();
    let extended_status = CanFrame::classic_data(
        CanIdentifier::extended(MOTOR_STATUS_FD_ID).unwrap(),
        &[0, 0, 0],
    )
    .unwrap();
    scenario.send_controller_frame(extended_command).unwrap();
    scenario.send_controller_frame(extended_status).unwrap();

    let page = query_motor_v1_trace(&scenario, MotorTraceQuery::first(16).unwrap());

    assert_eq!(page.observations().len(), 2);
    assert!(
        page.observations()
            .iter()
            .all(|observation| matches!(observation.decode(), MotorV1TraceDecode::Other))
    );
    assert!(
        page.observations()
            .iter()
            .all(|observation| observation.frame().identifier().is_extended())
    );
}

#[test]
fn invalid_page_limits_are_explicit_errors() {
    assert_eq!(
        MotorTraceQuery::first(0),
        Err(MotorTraceQueryError::InvalidPageLimit {
            requested: 0,
            maximum: MAX_MOTOR_TRACE_PAGE_ROWS,
        })
    );
    assert_eq!(
        MotorTraceQuery::first(MAX_MOTOR_TRACE_PAGE_ROWS + 1),
        Err(MotorTraceQueryError::InvalidPageLimit {
            requested: MAX_MOTOR_TRACE_PAGE_ROWS + 1,
            maximum: MAX_MOTOR_TRACE_PAGE_ROWS,
        })
    );
}

fn completed_forward_scenario() -> cansim_motor_v1::MotorScenario {
    let mut scenario = cansim_motor_v1::MotorScenario::new();
    let command = MotorCommand::new(true, MotorDirection::Forward, 100).unwrap();
    scenario.send_controller_command(command).unwrap();
    scenario
        .advance_to(VirtualInstant::from_nanos(ONE_SECOND))
        .unwrap();
    scenario
}

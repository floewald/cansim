use cansim_application::{
    MOTOR_V1_COMMAND_DBC_REVISION, MotorDbcTraceDecode, MotorDemoPreset, MotorDemoWorkspace,
    MotorTraceQuery, query_motor_v1_dbc_trace,
};
use cansim_core::{CanFrame, CanIdentifier, VirtualInstant};
use cansim_motor_v1::{MotorCommand, MotorDirection, MotorScenario};

#[test]
fn bounded_dbc_projection_keeps_source_sequence_time_and_signal_identity() {
    let scenario = completed_forward_stop_reverse_scenario();
    let page = query_motor_v1_dbc_trace(&scenario, MotorTraceQuery::first(16).unwrap()).unwrap();

    assert_eq!(page.definition_revision(), MOTOR_V1_COMMAND_DBC_REVISION);
    assert_eq!(page.signal_catalog().len(), 3);
    assert_eq!(page.signal_catalog()[2].message_name(), "MotorCommand");
    assert_eq!(page.signal_catalog()[2].signal_name(), "SpeedPercent");
    assert_eq!(page.signal_catalog()[2].unit(), "%");

    let command = &page.observations()[0];
    assert_eq!(command.source().sequence().value(), 3);
    assert_eq!(command.source().at(), VirtualInstant::ZERO);
    assert_eq!(command.definition_revision(), MOTOR_V1_COMMAND_DBC_REVISION);
    let MotorDbcTraceDecode::Decoded(message) = command.decode() else {
        panic!("the first raw command observation must decode through the included profile");
    };
    assert_eq!(message.message_name(), "MotorCommand");
    assert_eq!(message.samples()[0].signal_name(), "Enabled");
    assert_eq!(message.samples()[0].raw_value(), 1);
    assert_eq!(message.samples()[0].enum_label(), Some("Enabled"));
    assert_eq!(message.samples()[2].signal_name(), "SpeedPercent");
    assert_eq!(message.samples()[2].raw_value(), 100);
    assert!(message.samples()[2].warnings().is_empty());

    assert!(matches!(
        page.observations()[1].decode(),
        MotorDbcTraceDecode::NoMatchingMessage
    ));
    assert_eq!(page.observations()[1].source().sequence().value(), 7);
    assert_eq!(
        page.observations()[1].source().at(),
        VirtualInstant::from_nanos(100_000_000)
    );
}

#[test]
fn malformed_commands_remain_raw_and_receive_structural_or_value_diagnostics() {
    let mut scenario = MotorScenario::new();
    let out_of_range =
        CanFrame::classic_data(CanIdentifier::standard(0x100).unwrap(), &[2, 3, 101]).unwrap();
    let wrong_length =
        CanFrame::classic_data(CanIdentifier::standard(0x100).unwrap(), &[1, 1]).unwrap();
    scenario
        .send_controller_frame(out_of_range.clone())
        .unwrap();
    scenario
        .send_controller_frame(wrong_length.clone())
        .unwrap();

    let page = query_motor_v1_dbc_trace(&scenario, MotorTraceQuery::first(16).unwrap()).unwrap();

    assert_eq!(page.observations()[0].source().frame(), &out_of_range);
    let MotorDbcTraceDecode::Decoded(out_of_range_message) = page.observations()[0].decode() else {
        panic!("structurally valid bytes must remain visible as decoded samples");
    };
    assert!(
        out_of_range_message
            .samples()
            .iter()
            .all(|sample| !sample.warnings().is_empty())
    );
    assert_eq!(page.observations()[1].source().frame(), &wrong_length);
    assert!(matches!(
        page.observations()[1].decode(),
        MotorDbcTraceDecode::StructuralRejection { .. }
    ));
    assert_eq!(scenario.motor_state().position_ticks(), 0);
}

#[test]
fn raw_and_dbc_projection_paging_do_not_consume_each_others_read_cursor() {
    let mut workspace = MotorDemoWorkspace::default();
    let started = workspace.start(MotorDemoPreset::Forward).unwrap();

    let raw_first = workspace.next_trace_page(started.session_id(), 4).unwrap();
    let dbc_first = workspace
        .next_dbc_trace_page(started.session_id(), 4)
        .unwrap();
    assert_eq!(raw_first.observations()[0].sequence().value(), 3);
    assert_eq!(dbc_first.observations()[0].source().sequence().value(), 3);

    let raw_second = workspace.next_trace_page(started.session_id(), 4).unwrap();
    let dbc_second = workspace
        .next_dbc_trace_page(started.session_id(), 4)
        .unwrap();
    assert_eq!(raw_second.observations()[0].sequence().value(), 19);
    assert_eq!(dbc_second.observations()[0].source().sequence().value(), 19);
}

fn completed_forward_stop_reverse_scenario() -> MotorScenario {
    let mut scenario = MotorScenario::new();
    scenario
        .send_controller_command(MotorCommand::new(true, MotorDirection::Forward, 100).unwrap())
        .unwrap();
    scenario
        .advance_to(VirtualInstant::from_nanos(400_000_000))
        .unwrap();
    scenario
        .send_controller_command(MotorCommand::new(false, MotorDirection::Stop, 0).unwrap())
        .unwrap();
    scenario
        .advance_to(VirtualInstant::from_nanos(700_000_000))
        .unwrap();
    scenario
        .send_controller_command(MotorCommand::new(true, MotorDirection::Reverse, 100).unwrap())
        .unwrap();
    scenario
        .advance_to(VirtualInstant::from_nanos(1_000_000_000))
        .unwrap();
    scenario
}

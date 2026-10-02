use cansim_application::{
    PhysicalMotorH2AuditKind, PhysicalMotorH2ControlState, PhysicalMotorH2Session,
    PhysicalMotorH2SessionError,
};
use cansim_core::AdapterId;
use cansim_motor_target_v1::TargetCommand;
use cansim_physical::{
    BenchGrantId, GatewayPacket, GatewayPacketType, GatewayProtocolVersion, GatewayRequestId,
    GatewayTxRejectionReason, GatewayTxResponse, GatewayTxSession, HostReceiptTimeUs,
    PhysicalChannelId, PhysicalGatewayEvent,
};

const ADAPTER: AdapterId = AdapterId::new(7);
const CHANNEL: PhysicalChannelId = PhysicalChannelId::new(0);
const GRANT: BenchGrantId = BenchGrantId::from_bytes([7; 16]);

#[test]
fn h2_application_session_retains_complete_audit_and_links_controller_evidence() {
    let mut application =
        PhysicalMotorH2Session::live_esp32_gateway(ADAPTER, CHANNEL, 8, 8).unwrap();
    let responses = full_h2_responses(ADAPTER, CHANNEL);

    let armed = application.ingest_control_response(responses[0]).unwrap();
    assert_eq!(armed.append_sequence(), 1);
    assert_eq!(armed.physical_history_sequence(), None);
    assert!(matches!(
        application.control_state(),
        PhysicalMotorH2ControlState::Armed { expires_at } if expires_at.value() == 99
    ));

    let accepted = application.ingest_control_response(responses[1]).unwrap();
    assert_eq!(accepted.physical_history_sequence().unwrap().value(), 1);
    assert!(matches!(
        application.control_state(),
        PhysicalMotorH2ControlState::AwaitingControllerResult { tx_id } if tx_id.value() == 99
    ));

    let terminal = application.ingest_control_response(responses[2]).unwrap();
    assert_eq!(terminal.physical_history_sequence().unwrap().value(), 2);
    assert_eq!(
        application.control_state(),
        PhysicalMotorH2ControlState::CommandSettled
    );

    let disarmed = application.ingest_control_response(responses[3]).unwrap();
    assert_eq!(disarmed.physical_history_sequence(), None);
    assert_eq!(
        application.control_state(),
        PhysicalMotorH2ControlState::Disarmed
    );
    assert_eq!(application.audit().len(), 4);
    assert!(matches!(
        application.audit()[0].kind(),
        PhysicalMotorH2AuditKind::ArmGranted { .. }
    ));
    assert!(matches!(
        application.audit()[1].kind(),
        PhysicalMotorH2AuditKind::ControllerAccepted { tx_id } if tx_id.value() == 99
    ));
    assert!(matches!(
        application.audit()[2].kind(),
        PhysicalMotorH2AuditKind::ControllerTerminal { tx_id, .. } if tx_id.value() == 99
    ));
    assert_eq!(
        application.audit()[3].kind(),
        PhysicalMotorH2AuditKind::Disarmed
    );

    let trace = application.inspection().page(None, 8).unwrap();
    assert_eq!(trace.facts().len(), 2);
    assert!(matches!(
        trace.facts()[0].event(),
        PhysicalGatewayEvent::TxAccepted(_)
    ));
    assert!(matches!(
        trace.facts()[1].event(),
        PhysicalGatewayEvent::TxTerminalResult(_)
    ));
}

#[test]
fn h2_rejection_is_audited_without_fabricating_controller_acceptance() {
    let mut application =
        PhysicalMotorH2Session::live_esp32_gateway(ADAPTER, CHANNEL, 8, 8).unwrap();
    let (armed, rejected) = rejected_h2_responses(ADAPTER, CHANNEL);
    application.ingest_control_response(armed).unwrap();

    let rejection = application.ingest_control_response(rejected).unwrap();
    assert_eq!(
        application.control_state(),
        PhysicalMotorH2ControlState::CommandSettled
    );
    assert_eq!(rejection.physical_history_sequence(), None);
    assert_eq!(
        application
            .inspection()
            .page(None, 8)
            .unwrap()
            .facts()
            .len(),
        0
    );
    assert!(matches!(
        rejection.kind(),
        PhysicalMotorH2AuditKind::TargetRejected {
            reason: GatewayTxRejectionReason::ControllerQueueUnavailable
        }
    ));
}

#[test]
fn foreign_or_out_of_order_h2_results_do_not_mutate_the_audit_or_state() {
    let mut application =
        PhysicalMotorH2Session::live_esp32_gateway(ADAPTER, CHANNEL, 8, 8).unwrap();
    let foreign = full_h2_responses(AdapterId::new(8), CHANNEL)[0];
    assert!(matches!(
        application.ingest_control_response(foreign),
        Err(PhysicalMotorH2SessionError::ForeignGatewayScope { .. })
    ));
    assert_eq!(application.audit().len(), 0);
    assert_eq!(
        application.control_state(),
        PhysicalMotorH2ControlState::Disarmed
    );

    let accepted = full_h2_responses(ADAPTER, CHANNEL)[1];
    assert!(matches!(
        application.ingest_control_response(accepted),
        Err(PhysicalMotorH2SessionError::UnexpectedResponse {
            state: PhysicalMotorH2ControlState::Disarmed
        })
    ));
    assert_eq!(application.audit().len(), 0);
    assert_eq!(
        application
            .inspection()
            .page(None, 8)
            .unwrap()
            .facts()
            .len(),
        0
    );
}

fn full_h2_responses(adapter: AdapterId, channel: PhysicalChannelId) -> [GatewayTxResponse; 4] {
    let mut session = GatewayTxSession::new(adapter, channel);
    session.begin_arm(GatewayRequestId::new(1)).unwrap();
    let armed = session
        .accept_result(
            &result_packet(
                1,
                GatewayRequestId::new(1),
                [
                    vec![1],
                    GRANT.bytes().to_vec(),
                    99_u64.to_le_bytes().to_vec(),
                ]
                .concat(),
            ),
            HostReceiptTimeUs::new(50),
        )
        .unwrap();
    session
        .move_to(
            GatewayRequestId::new(2),
            TargetCommand::move_to(725).unwrap(),
        )
        .unwrap();
    let accepted = session
        .accept_result(
            &result_packet(
                2,
                GatewayRequestId::new(2),
                [vec![2], 99_u64.to_le_bytes().to_vec()].concat(),
            ),
            HostReceiptTimeUs::new(51),
        )
        .unwrap();
    let terminal = session
        .accept_result(
            &result_packet(
                3,
                GatewayRequestId::new(2),
                [vec![3], 99_u64.to_le_bytes().to_vec(), vec![0]].concat(),
            ),
            HostReceiptTimeUs::new(52),
        )
        .unwrap();
    session.begin_disarm(GatewayRequestId::new(3)).unwrap();
    let disarmed = session
        .accept_result(
            &result_packet(4, GatewayRequestId::new(3), vec![4]),
            HostReceiptTimeUs::new(53),
        )
        .unwrap();
    [armed, accepted, terminal, disarmed]
}

fn rejected_h2_responses(
    adapter: AdapterId,
    channel: PhysicalChannelId,
) -> (GatewayTxResponse, GatewayTxResponse) {
    let mut session = GatewayTxSession::new(adapter, channel);
    session.begin_arm(GatewayRequestId::new(1)).unwrap();
    let armed = session
        .accept_result(
            &result_packet(
                1,
                GatewayRequestId::new(1),
                [
                    vec![1],
                    GRANT.bytes().to_vec(),
                    99_u64.to_le_bytes().to_vec(),
                ]
                .concat(),
            ),
            HostReceiptTimeUs::new(50),
        )
        .unwrap();
    session
        .move_to(
            GatewayRequestId::new(2),
            TargetCommand::move_to(725).unwrap(),
        )
        .unwrap();
    let rejected = session
        .accept_result(
            &result_packet(2, GatewayRequestId::new(2), vec![5, 6]),
            HostReceiptTimeUs::new(51),
        )
        .unwrap();
    (armed, rejected)
}

fn result_packet(
    stream_sequence: u64,
    request_id: GatewayRequestId,
    body: Vec<u8>,
) -> GatewayPacket {
    let mut payload = Vec::new();
    payload.extend_from_slice(&11_u64.to_le_bytes());
    payload.extend_from_slice(&12_u64.to_le_bytes());
    payload.extend_from_slice(&stream_sequence.to_le_bytes());
    payload.extend_from_slice(&(20 + stream_sequence).to_le_bytes());
    payload.push(0);
    payload.extend(body);
    GatewayPacket::new(
        GatewayProtocolVersion::V1,
        GatewayPacketType::TxResult,
        0,
        request_id,
        payload,
    )
    .unwrap()
}

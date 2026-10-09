use cansim_application::{
    PhysicalMotorH2AuditKind, PhysicalMotorH2CommandError, PhysicalMotorH2ControlPort,
    PhysicalMotorH2ControlState, PhysicalMotorH2DiagnosticConcern,
    PhysicalMotorH2EcuEffectEvidence, PhysicalMotorH2Session, PhysicalMotorH2SessionError,
    StagedMotorTarget,
};
use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanIdentifier};
use cansim_motor_target_v1::TargetCommand;
use cansim_physical::{
    BenchGrantId, DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayPacket,
    GatewayPacketType, GatewayProtocolVersion, GatewayRequestId, GatewayStreamSequence,
    GatewayTxRejectionReason, GatewayTxResponse, GatewayTxSession, HostDataLoss,
    HostDataLossReason, HostEventMetadata, HostGatewayDisconnected, HostProtocolFault,
    HostProtocolFaultKind, HostReceiptTimeUs, PhysicalCanFrameObserved, PhysicalChannelId,
    PhysicalConfigEpoch, PhysicalDataLossQuantity, PhysicalEventMetadata, PhysicalGatewayEvent,
    PhysicalTimeUs,
};

const ADAPTER: AdapterId = AdapterId::new(7);
const CHANNEL: PhysicalChannelId = PhysicalChannelId::new(0);
const GRANT: BenchGrantId = BenchGrantId::from_bytes([7; 16]);

#[test]
fn h2_application_session_retains_complete_audit_and_links_controller_evidence() {
    let mut application =
        PhysicalMotorH2Session::live_esp32_gateway(ADAPTER, CHANNEL, 8, 8).unwrap();
    let responses = full_h2_responses(ADAPTER, CHANNEL);
    let mut port = RecordingPort::default();

    assert_eq!(application.request_arm(&mut port).unwrap().value(), 1);
    assert!(matches!(
        application.control_state(),
        PhysicalMotorH2ControlState::ArmPending { request_id } if request_id.value() == 1
    ));
    let armed = application.ingest_control_response(responses[0]).unwrap();
    assert_eq!(armed.append_sequence(), 1);
    assert_eq!(armed.physical_history_sequence(), None);
    assert!(matches!(
        application.control_state(),
        PhysicalMotorH2ControlState::Armed { expires_at } if expires_at.value() == 99
    ));

    assert_eq!(
        application
            .request_move_to(&mut port, StagedMotorTarget::move_to(725).unwrap())
            .unwrap()
            .value(),
        2
    );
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

    assert_eq!(application.request_disarm(&mut port).unwrap().value(), 3);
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
    assert_eq!(port.calls, ["arm:1", "move:2:725", "disarm:3"]);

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
    let mut port = RecordingPort::default();
    application.request_arm(&mut port).unwrap();
    application.ingest_control_response(armed).unwrap();
    application
        .request_move_to(&mut port, StagedMotorTarget::move_to(725).unwrap())
        .unwrap();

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
fn h2_diagnostic_summary_does_not_claim_ecu_effect_until_later_status_arrives() {
    let mut application =
        PhysicalMotorH2Session::live_esp32_gateway(ADAPTER, CHANNEL, 8, 8).unwrap();
    let responses = full_h2_responses(ADAPTER, CHANNEL);
    let mut port = RecordingPort::default();
    application.request_arm(&mut port).unwrap();
    application.ingest_control_response(responses[0]).unwrap();
    application
        .request_move_to(&mut port, StagedMotorTarget::move_to(725).unwrap())
        .unwrap();
    application.ingest_control_response(responses[1]).unwrap();
    application.ingest_control_response(responses[2]).unwrap();

    let before_status = application.diagnostic_summary();
    assert!(matches!(
        before_status.ecu_effect(),
        PhysicalMotorH2EcuEffectEvidence::ControllerSuccessButNoLaterStatus { tx_id }
            if tx_id.value() == 99
    ));
    assert!(before_status.latest_status().is_none());

    application
        .ingest_gateway_event(PhysicalGatewayEvent::CanFrameObserved(
            PhysicalCanFrameObserved::new(
                metadata(4),
                CanCapturePoint::AdapterBusCapture,
                CanFrame::classic_data(
                    CanIdentifier::standard(0x101).unwrap(),
                    &[10, 0, 0xd5, 0x02, 0x03, 0, 100, 0],
                )
                .unwrap(),
            )
            .unwrap(),
        ))
        .unwrap();

    let after_status = application.diagnostic_summary();
    assert!(matches!(
        after_status.ecu_effect(),
        PhysicalMotorH2EcuEffectEvidence::ControllerSuccessWithLaterStatus { tx_id, status }
            if tx_id.value() == 99
                && status.actual_position_ticks() == 10
                && status.target_position_ticks() == 725
    ));
    assert_eq!(
        after_status
            .latest_status()
            .unwrap()
            .raw_history_sequence()
            .value(),
        3
    );
}

#[test]
fn h2_current_status_clears_without_discarding_historical_chart_evidence() {
    let mut application =
        PhysicalMotorH2Session::live_esp32_gateway(ADAPTER, CHANNEL, 8, 8).unwrap();
    let status = |sequence| {
        PhysicalGatewayEvent::CanFrameObserved(
            PhysicalCanFrameObserved::new(
                metadata(sequence),
                CanCapturePoint::AdapterBusCapture,
                CanFrame::classic_data(
                    CanIdentifier::standard(0x101).unwrap(),
                    &[10, 0, 0xd5, 0x02, 0x03, 0, 100, 0],
                )
                .unwrap(),
            )
            .unwrap(),
        )
    };
    let host = HostEventMetadata::new(Some(metadata(1).scope()), HostReceiptTimeUs::new(55));
    application.ingest_gateway_event(status(1)).unwrap();
    assert!(application.diagnostic_summary().current_status().is_some());
    application
        .ingest_gateway_event(PhysicalGatewayEvent::HostDataLoss(
            HostDataLoss::new(
                host,
                PhysicalDataLossQuantity::Exact(2),
                HostDataLossReason::GatewaySequenceGap,
            )
            .unwrap(),
        ))
        .unwrap();
    assert!(application.diagnostic_summary().current_status().is_none());
    assert!(application.diagnostic_summary().latest_status().is_some());
    application.ingest_gateway_event(status(2)).unwrap();
    assert!(application.diagnostic_summary().current_status().is_some());
    assert_eq!(application.inspection().samples().len(), 2);
    assert_ne!(
        application.inspection().samples()[0].segment(),
        application.inspection().samples()[1].segment()
    );
    application
        .ingest_gateway_event(PhysicalGatewayEvent::HostGatewayDisconnected(
            HostGatewayDisconnected::new(host),
        ))
        .unwrap();
    assert!(application.diagnostic_summary().current_status().is_none());
    assert_eq!(application.inspection().samples().len(), 2);

    let mut bounded = PhysicalMotorH2Session::live_esp32_gateway(ADAPTER, CHANNEL, 1, 8).unwrap();
    bounded.ingest_gateway_event(status(1)).unwrap();
    assert!(bounded.ingest_gateway_event(status(2)).is_err());
    let summary = bounded.diagnostic_summary();
    assert!(summary.history_exhausted());
    assert!(summary.current_status().is_none());
    assert!(summary.latest_status().is_some());
}

#[test]
fn h2_diagnostic_summary_keeps_loss_protocol_and_disconnect_concerns_visible() {
    let mut application =
        PhysicalMotorH2Session::live_esp32_gateway(ADAPTER, CHANNEL, 8, 8).unwrap();
    let scope = metadata(1).scope();
    let host_metadata = HostEventMetadata::new(Some(scope), HostReceiptTimeUs::new(55));

    application
        .ingest_gateway_event(PhysicalGatewayEvent::HostDataLoss(
            HostDataLoss::new(
                host_metadata,
                PhysicalDataLossQuantity::Exact(2),
                HostDataLossReason::GatewaySequenceGap,
            )
            .unwrap(),
        ))
        .unwrap();
    application
        .ingest_gateway_event(PhysicalGatewayEvent::HostProtocolFault(
            HostProtocolFault::new(host_metadata, HostProtocolFaultKind::CorruptPacket),
        ))
        .unwrap();
    application
        .ingest_gateway_event(PhysicalGatewayEvent::HostGatewayDisconnected(
            HostGatewayDisconnected::new(host_metadata),
        ))
        .unwrap();

    assert_eq!(
        application.diagnostic_summary().concerns(),
        [
            PhysicalMotorH2DiagnosticConcern::HostDataLoss {
                raw_history_sequence: cansim_physical::PhysicalHistorySequence::from_recorded(1)
                    .unwrap(),
            },
            PhysicalMotorH2DiagnosticConcern::HostProtocolFault {
                raw_history_sequence: cansim_physical::PhysicalHistorySequence::from_recorded(2)
                    .unwrap(),
            },
            PhysicalMotorH2DiagnosticConcern::GatewayDisconnected {
                raw_history_sequence: cansim_physical::PhysicalHistorySequence::from_recorded(3)
                    .unwrap(),
            },
        ]
    );
}

#[test]
fn foreign_or_out_of_order_h2_results_do_not_mutate_the_audit_or_state() {
    let mut application =
        PhysicalMotorH2Session::live_esp32_gateway(ADAPTER, CHANNEL, 8, 8).unwrap();
    let mut port = RecordingPort::default();
    application.request_arm(&mut port).unwrap();
    let foreign = full_h2_responses(AdapterId::new(8), CHANNEL)[0];
    assert!(matches!(
        application.ingest_control_response(foreign),
        Err(PhysicalMotorH2SessionError::ForeignGatewayScope { .. })
    ));
    assert_eq!(application.audit().len(), 0);
    assert!(matches!(
        application.control_state(),
        PhysicalMotorH2ControlState::ArmPending { .. }
    ));

    let accepted = full_h2_responses(ADAPTER, CHANNEL)[1];
    assert!(matches!(
        application.ingest_control_response(accepted),
        Err(PhysicalMotorH2SessionError::UnexpectedResponse {
            state: PhysicalMotorH2ControlState::ArmPending { .. }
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

#[test]
fn h2_port_failure_neither_changes_state_nor_consumes_a_request_id() {
    let mut application =
        PhysicalMotorH2Session::live_esp32_gateway(ADAPTER, CHANNEL, 8, 8).unwrap();
    let mut port = RecordingPort::failing("USB write failed");

    assert_eq!(
        application.request_arm(&mut port),
        Err(PhysicalMotorH2CommandError::Port("USB write failed"))
    );
    assert_eq!(
        application.control_state(),
        PhysicalMotorH2ControlState::Disarmed
    );

    port.failure = None;
    assert_eq!(application.request_arm(&mut port).unwrap().value(), 1);
    assert_eq!(port.calls, ["arm:1", "arm:1"]);
}

#[derive(Debug, Default)]
struct RecordingPort {
    calls: Vec<String>,
    failure: Option<&'static str>,
}

impl RecordingPort {
    fn failing(failure: &'static str) -> Self {
        Self {
            calls: Vec::new(),
            failure: Some(failure),
        }
    }

    fn dispatch(&mut self, call: String) -> Result<(), &'static str> {
        self.calls.push(call);
        self.failure.map_or(Ok(()), Err)
    }
}

impl PhysicalMotorH2ControlPort for RecordingPort {
    type Error = &'static str;

    fn begin_arm(&mut self, request_id: GatewayRequestId) -> Result<(), Self::Error> {
        self.dispatch(format!("arm:{}", request_id.value()))
    }

    fn move_to(
        &mut self,
        request_id: GatewayRequestId,
        target: StagedMotorTarget,
    ) -> Result<(), Self::Error> {
        self.dispatch(format!(
            "move:{}:{}",
            request_id.value(),
            target.target_ticks()
        ))
    }

    fn begin_disarm(&mut self, request_id: GatewayRequestId) -> Result<(), Self::Error> {
        self.dispatch(format!("disarm:{}", request_id.value()))
    }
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

fn metadata(stream_sequence: u64) -> PhysicalEventMetadata {
    PhysicalEventMetadata::new(
        ADAPTER,
        CHANNEL,
        GatewayBootId::new(11),
        PhysicalConfigEpoch::new(12),
        GatewayStreamSequence::new(stream_sequence),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(20 + stream_sequence),
            DeviceTimestampProvenance::SoftwareReceive,
        ),
        HostReceiptTimeUs::new(50 + stream_sequence),
    )
}

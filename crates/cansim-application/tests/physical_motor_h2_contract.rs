use cansim_application::{
    LiveMotorH2CommandError, LiveMotorH2Fault, LiveMotorH2State, LiveMotorH2StateError,
    MAX_LIVE_MOTOR_H2_RESPONSES, PhysicalMotorH2AuditKind, PhysicalMotorH2CommandError,
    PhysicalMotorH2ControlPort, PhysicalMotorH2ControlState, PhysicalMotorH2DiagnosticConcern,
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
    HostProtocolFaultKind, HostReceiptTimeUs, PhysicalAdapterCapabilities,
    PhysicalCanFrameObserved, PhysicalChannelId, PhysicalConfigEpoch, PhysicalDataLossQuantity,
    PhysicalEventMetadata, PhysicalGatewayEvent, PhysicalHistorySource, PhysicalTimeUs,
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

fn live_state(raw: usize, responses: usize) -> LiveMotorH2State {
    LiveMotorH2State::new(
        PhysicalHistorySource::FakeGatewayTest {
            adapter: ADAPTER,
            channel: CHANNEL,
        },
        raw,
        responses,
    )
    .unwrap()
}

#[test]
fn live_h2_gateway_faults_and_unknown_terminal_survive_later_success() {
    use cansim_core::CanTxId;
    use cansim_physical::{
        CanControllerState, GatewayHealthState, PhysicalControllerStateChanged,
        PhysicalGatewayHealth, PhysicalTxTerminalOutcome, PhysicalTxTerminalResult,
    };
    for event in [
        PhysicalGatewayEvent::Health(PhysicalGatewayHealth::new(
            metadata(2),
            GatewayHealthState::Faulted,
        )),
        PhysicalGatewayEvent::ControllerStateChanged(PhysicalControllerStateChanged::new(
            metadata(2),
            CanControllerState::BusOff,
        )),
        PhysicalGatewayEvent::TxTerminalResult(PhysicalTxTerminalResult::new(
            metadata(2),
            CanTxId::new(99),
            PhysicalTxTerminalOutcome::Unknown,
        )),
    ] {
        let mut state = live_state(1, 1);
        state
            .ingest_gateway_event(live_capability(500_000))
            .unwrap();
        state.ingest_gateway_event(live_status(1, false)).unwrap();
        let mut port = RecordingPort::default();
        state.request_arm(&mut port).unwrap();
        state
            .ingest_control_response(full_h2_responses(ADAPTER, CHANNEL)[0])
            .unwrap();
        state.ingest_gateway_event(event).unwrap();
        state.ingest_gateway_event(live_status(3, false)).unwrap();
        assert!(state.snapshot().fault.is_some());
        assert_eq!(state.snapshot().current_status, None);
        assert!(state.snapshot().latest_status.is_some());
        assert_eq!(
            state.request_move_to(&mut port, StagedMotorTarget::move_to(725).unwrap()),
            Err(LiveMotorH2CommandError::FaultLatched)
        );
        state.request_disarm(&mut port).unwrap();
    }
    let mut state = live_state(1, 1);
    let mut port = RecordingPort::default();
    let responses = full_h2_responses(ADAPTER, CHANNEL);
    state
        .ingest_gateway_event(live_capability(500_000))
        .unwrap();
    state.request_arm(&mut port).unwrap();
    state.ingest_control_response(responses[0]).unwrap();
    state
        .request_move_to(&mut port, StagedMotorTarget::move_to(725).unwrap())
        .unwrap();
    state.ingest_control_response(responses[1]).unwrap();
    state
        .ingest_control_response(GatewayTxResponse::Terminal(PhysicalTxTerminalResult::new(
            metadata(3),
            CanTxId::new(99),
            PhysicalTxTerminalOutcome::Unknown,
        )))
        .unwrap();
    state.ingest_gateway_event(live_status(4, false)).unwrap();
    assert!(state.snapshot().fault.is_some());
    assert_eq!(state.snapshot().current_status, None);
    state.request_disarm(&mut port).unwrap();
    state.ingest_control_response(responses[3]).unwrap();
    assert_eq!(
        state.request_arm(&mut port),
        Err(LiveMotorH2CommandError::FaultLatched)
    );
}

#[test]
fn live_h2_healthy_reports_do_not_fabricate_a_fault() {
    use cansim_physical::{
        CanControllerState, GatewayHealthState, PhysicalControllerStateChanged,
        PhysicalGatewayHealth,
    };
    let mut state = live_state(1, 1);
    state
        .ingest_gateway_event(live_capability(500_000))
        .unwrap();
    state
        .ingest_gateway_event(PhysicalGatewayEvent::Health(PhysicalGatewayHealth::new(
            metadata(1),
            GatewayHealthState::Ready,
        )))
        .unwrap();
    state
        .ingest_gateway_event(PhysicalGatewayEvent::ControllerStateChanged(
            PhysicalControllerStateChanged::new(metadata(2), CanControllerState::Running),
        ))
        .unwrap();
    state.ingest_gateway_event(live_status(3, false)).unwrap();
    assert_eq!(state.snapshot().fault, None);
    assert!(state.snapshot().current_status.is_some());
    state.request_arm(&mut RecordingPort::default()).unwrap();
}

#[test]
fn finite_h2_exhaustion_does_not_partially_apply_response() {
    for (raw_capacity, audit_capacity) in [(1, 8), (8, 1)] {
        let mut state = PhysicalMotorH2Session::live_esp32_gateway(
            ADAPTER,
            CHANNEL,
            raw_capacity,
            audit_capacity,
        )
        .unwrap();
        let mut port = RecordingPort::default();
        let responses = full_h2_responses(ADAPTER, CHANNEL);
        state
            .ingest_gateway_event(live_capability(500_000))
            .unwrap();
        state.request_arm(&mut port).unwrap();
        state.ingest_control_response(responses[0]).unwrap();
        state
            .request_move_to(&mut port, StagedMotorTarget::move_to(725).unwrap())
            .unwrap();
        let before = state.diagnostic_summary();
        assert!(state.ingest_control_response(responses[1]).is_err());
        assert_eq!(state.control_state(), before.control_state());
        assert_eq!(state.audit().len(), 1);
        assert_eq!(state.inspection().snapshot().facts().len(), 1);
    }
}

#[test]
fn live_h2_dispatch_failure_latches_without_retry_or_consuming_state() {
    let mut state = live_state(1, 1);
    state
        .ingest_gateway_event(live_capability(500_000))
        .unwrap();
    let mut port = RecordingPort {
        failure: Some("write uncertain"),
        ..Default::default()
    };
    assert!(matches!(
        state.request_arm(&mut port),
        Err(LiveMotorH2CommandError::Command(
            PhysicalMotorH2CommandError::Port(_)
        ))
    ));
    assert_eq!(
        state.snapshot().control_state,
        PhysicalMotorH2ControlState::Disarmed
    );
    assert_eq!(
        state.snapshot().fault,
        Some(LiveMotorH2Fault::DispatchFailed)
    );
    port.failure = None;
    assert_eq!(
        state.request_arm(&mut port),
        Err(LiveMotorH2CommandError::FaultLatched)
    );
    assert_eq!(port.calls.len(), 1);
}

#[test]
fn live_h2_foreign_adapter_and_channel_refuse_without_replacing_state() {
    for (adapter, channel) in [
        (AdapterId::new(8), CHANNEL),
        (ADAPTER, PhysicalChannelId::new(1)),
    ] {
        let mut state = live_state(1, 1);
        state
            .ingest_gateway_event(live_capability(500_000))
            .unwrap();
        let mut port = RecordingPort::default();
        state.request_arm(&mut port).unwrap();
        let grant = full_h2_responses(adapter, channel)[0];
        assert_eq!(
            state.ingest_control_response(grant),
            Err(LiveMotorH2StateError::ScopeMismatch)
        );
        assert!(matches!(
            state.snapshot().control_state,
            PhysicalMotorH2ControlState::ArmPending { .. }
        ));
        assert!(state.snapshot().responses.is_empty());
        assert_eq!(state.page(None, 1).unwrap().rows.len(), 1);
    }
}
fn live_capability(bitrate: u32) -> PhysicalGatewayEvent {
    PhysicalGatewayEvent::Capabilities(
        PhysicalAdapterCapabilities::new(metadata(0), bitrate, true, false).unwrap(),
    )
}
fn live_status(sequence: u64, extended: bool) -> PhysicalGatewayEvent {
    let id = if extended {
        CanIdentifier::extended(0x101).unwrap()
    } else {
        CanIdentifier::standard(0x101).unwrap()
    };
    PhysicalGatewayEvent::CanFrameObserved(
        PhysicalCanFrameObserved::new(
            metadata(sequence),
            CanCapturePoint::AdapterBusCapture,
            CanFrame::classic_data(id, &[10, 0, 0xd5, 0x02, 0x03, 0, 100, 0]).unwrap(),
        )
        .unwrap(),
    )
}

#[test]
fn live_h2_intake_outlives_cache_and_keeps_incremental_capability_and_status() {
    let mut live = live_state(1, 1);
    let capability = live.ingest_gateway_event(live_capability(500_000)).unwrap();
    for sequence in 1..=10_000 {
        live.ingest_gateway_event(live_status(sequence, false))
            .unwrap();
    }
    let snapshot = live.snapshot();
    assert_eq!(snapshot.capability.unwrap().0, capability);
    assert_eq!(
        snapshot
            .current_status
            .unwrap()
            .reference
            .sequence()
            .value(),
        10_001
    );
    assert!(snapshot.fault.is_none());
    let page = live.page(None, 1).unwrap();
    assert_eq!(page.rows.len(), 1);
    assert_eq!(page.omitted.unwrap().count(), 10_000);
    assert_eq!(
        snapshot,
        live.snapshot(),
        "queries cannot mutate control or intake"
    );
    let mut port = RecordingPort::default();
    assert_eq!(live.request_arm(&mut port).unwrap().value(), 1);
}

#[test]
fn live_h2_response_eviction_keeps_stable_links_and_control_state() {
    let mut live = live_state(1, 1);
    live.ingest_gateway_event(live_capability(500_000)).unwrap();
    let responses = full_h2_responses(ADAPTER, CHANNEL);
    let mut port = RecordingPort::default();
    live.request_arm(&mut port).unwrap();
    let grant = live.ingest_control_response(responses[0]).unwrap();
    live.request_move_to(&mut port, StagedMotorTarget::move_to(725).unwrap())
        .unwrap();
    let accepted = live.ingest_control_response(responses[1]).unwrap();
    let terminal = live.ingest_control_response(responses[2]).unwrap();
    assert_eq!(accepted.raw_reference.unwrap().sequence().value(), 2);
    assert_eq!(terminal.raw_reference.unwrap().sequence().value(), 3);
    assert!(
        live.snapshot().latest_status.is_none(),
        "controller success is not ECU status"
    );
    live.ingest_gateway_event(live_status(4, false)).unwrap();
    assert_eq!(
        live.snapshot().latest_terminal.unwrap().reference,
        terminal.raw_reference.unwrap()
    );
    live.request_disarm(&mut port).unwrap();
    live.ingest_control_response(responses[3]).unwrap();
    let snapshot = live.snapshot();
    assert_eq!(
        snapshot.control_state,
        PhysicalMotorH2ControlState::Disarmed
    );
    assert_eq!(snapshot.responses.len(), 1);
    assert_eq!(snapshot.responses[0].sequence, 4);
    assert_eq!(snapshot.omitted_responses, 3);
    assert_eq!(grant.sequence, 1);
    assert_eq!(port.calls, ["arm:1", "move:2:725", "disarm:3"]);
}

#[test]
fn live_h2_fault_survives_successful_tail_blocks_move_but_not_valid_disarm() {
    let mut live = live_state(1, 1);
    live.ingest_gateway_event(live_capability(500_000)).unwrap();
    let responses = full_h2_responses(ADAPTER, CHANNEL);
    let mut port = RecordingPort::default();
    live.request_arm(&mut port).unwrap();
    live.ingest_control_response(responses[0]).unwrap();
    live.ingest_gateway_event(live_status(2, false)).unwrap();
    live.note_transport_failure("first fault");
    live.note_transport_failure("second fault");
    live.ingest_gateway_event(live_status(3, false)).unwrap();
    assert_eq!(
        live.snapshot().fault,
        Some(LiveMotorH2Fault::Transport("first fault".into()))
    );
    assert!(live.snapshot().latest_status.is_some());
    assert!(live.snapshot().current_status.is_none());
    assert_eq!(
        live.request_move_to(&mut port, StagedMotorTarget::move_to(725).unwrap()),
        Err(LiveMotorH2CommandError::FaultLatched)
    );
    assert_eq!(port.calls, ["arm:1"]);
    assert_eq!(live.request_disarm(&mut port).unwrap().value(), 2);
    live.ingest_control_response(responses[3]).unwrap();
    assert!(live.snapshot().fault.is_some());
    assert_eq!(
        live.request_arm(&mut port),
        Err(LiveMotorH2CommandError::FaultLatched)
    );
}

#[test]
fn live_h2_full_scope_near_miss_does_not_apply_a_grant_or_create_audit() {
    let mut live = live_state(1, 1);
    // Capability has the same adapter/channel, but a different boot than the
    // already validated fake grant: never transfer its authority across boots.
    let cap = PhysicalEventMetadata::new(
        ADAPTER,
        CHANNEL,
        GatewayBootId::new(22),
        PhysicalConfigEpoch::new(12),
        GatewayStreamSequence::new(0),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(20),
            DeviceTimestampProvenance::SoftwareReceive,
        ),
        HostReceiptTimeUs::new(50),
    );
    live.ingest_gateway_event(PhysicalGatewayEvent::Capabilities(
        PhysicalAdapterCapabilities::new(cap, 500_000, true, false).unwrap(),
    ))
    .unwrap();
    let mut port = RecordingPort::default();
    live.request_arm(&mut port).unwrap();
    assert_eq!(
        live.ingest_control_response(full_h2_responses(ADAPTER, CHANNEL)[0]),
        Err(LiveMotorH2StateError::ScopeMismatch)
    );
    let snapshot = live.snapshot();
    assert!(matches!(
        snapshot.control_state,
        PhysicalMotorH2ControlState::ArmPending { .. }
    ));
    assert!(snapshot.responses.is_empty());
    assert!(snapshot.fault.is_some());
    assert_eq!(live.page(None, 1).unwrap().rows.len(), 1);
}

#[test]
fn live_h2_capability_gate_status_near_miss_and_metadata_bounds() {
    for response_capacity in [0, MAX_LIVE_MOTOR_H2_RESPONSES + 1] {
        assert!(matches!(
            LiveMotorH2State::new(
                PhysicalHistorySource::FakeGatewayTest {
                    adapter: ADAPTER,
                    channel: CHANNEL
                },
                1,
                response_capacity
            ),
            Err(LiveMotorH2StateError::InvalidResponseCapacity)
        ));
    }
    let mut live = live_state(1, 1);
    let mut port = RecordingPort::default();
    assert_eq!(
        live.request_arm(&mut port),
        Err(LiveMotorH2CommandError::MissingCapability)
    );
    live.ingest_gateway_event(live_capability(250_000)).unwrap();
    assert_eq!(
        live.request_arm(&mut port),
        Err(LiveMotorH2CommandError::UnsupportedCapability)
    );
    assert!(port.calls.is_empty());
    live.ingest_gateway_event(live_status(1, true)).unwrap();
    assert!(live.snapshot().latest_status.is_none());
    assert!(matches!(
        live.page(None, 1).unwrap().rows[0].event(),
        PhysicalGatewayEvent::CanFrameObserved(_)
    ));
    live.note_transport_failure(&"é".repeat(1000));
    let Some(LiveMotorH2Fault::Transport(detail)) = live.snapshot().fault else {
        panic!("expected transport fault");
    };
    assert_eq!(detail.len(), 1024);
}

#[test]
fn live_h2_scope_transition_and_explicit_loss_remain_latched_after_eviction() {
    for changed_scope in [false, true] {
        let mut live = live_state(1, 1);
        live.ingest_gateway_event(live_capability(500_000)).unwrap();
        if changed_scope {
            let cap = PhysicalEventMetadata::new(
                ADAPTER,
                CHANNEL,
                GatewayBootId::new(11),
                PhysicalConfigEpoch::new(13),
                GatewayStreamSequence::new(1),
                DeviceTimestamp::new(
                    PhysicalTimeUs::new(21),
                    DeviceTimestampProvenance::SoftwareReceive,
                ),
                HostReceiptTimeUs::new(51),
            );
            live.ingest_gateway_event(PhysicalGatewayEvent::Capabilities(
                PhysicalAdapterCapabilities::new(cap, 500_000, true, false).unwrap(),
            ))
            .unwrap();
            assert_eq!(live.snapshot().fault, Some(LiveMotorH2Fault::ScopeChanged));
        } else {
            let host =
                HostEventMetadata::new(Some(metadata(1).scope()), HostReceiptTimeUs::new(51));
            live.ingest_gateway_event(PhysicalGatewayEvent::HostDataLoss(
                HostDataLoss::new(
                    host,
                    PhysicalDataLossQuantity::Exact(2),
                    HostDataLossReason::GatewaySequenceGap,
                )
                .unwrap(),
            ))
            .unwrap();
            assert_eq!(
                live.snapshot().fault,
                Some(LiveMotorH2Fault::SourceDiscontinuity)
            );
        }
        live.ingest_gateway_event(live_status(2, false)).unwrap();
        assert_eq!(
            live.request_arm(&mut RecordingPort::default()),
            Err(LiveMotorH2CommandError::FaultLatched)
        );
        assert!(live.snapshot().current_status.is_none());
    }
}

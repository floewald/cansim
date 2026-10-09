use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanIdentifier, CanTxId};
use cansim_physical::{
    CanControllerState, DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId,
    GatewayHealthState, GatewayProtocolFault, GatewayProtocolFaultKind, GatewayStreamSequence,
    HostDataLoss, HostDataLossReason, HostEventMetadata, HostProtocolFault, HostProtocolFaultKind,
    HostReceiptTimeUs, HostTxTerminalResultUnknown, PhysicalAdapterCapabilities,
    PhysicalAdapterCapabilitiesError, PhysicalCanFrameObserved, PhysicalChannelId,
    PhysicalConfigEpoch, PhysicalControllerStateChanged, PhysicalDataLoss, PhysicalDataLossError,
    PhysicalDataLossQuantity, PhysicalDataLossReason, PhysicalEventMetadata, PhysicalGatewayEvent,
    PhysicalGatewayHealth, PhysicalObservationError, PhysicalTimeUs, PhysicalTxAccepted,
    PhysicalTxControllerFailure, PhysicalTxTerminalOutcome, PhysicalTxTerminalResult,
};

const ADAPTER: AdapterId = AdapterId::new(1);
const CHANNEL: PhysicalChannelId = PhysicalChannelId::new(0);
const BOOT: GatewayBootId = GatewayBootId::new(9);
const CONFIG: PhysicalConfigEpoch = PhysicalConfigEpoch::new(3);

#[test]
fn physical_observation_rejects_virtual_capture_point() {
    let frame = status_frame();
    assert_eq!(
        PhysicalCanFrameObserved::new(metadata(7), CanCapturePoint::VirtualBusMonitor, frame),
        Err(PhysicalObservationError::VirtualCapturePoint)
    );

    let observed = PhysicalCanFrameObserved::new(
        metadata(8),
        CanCapturePoint::AdapterBusCapture,
        status_frame(),
    )
    .unwrap();
    assert_eq!(observed.metadata(), metadata(8));
    assert_eq!(
        observed.metadata().device_timestamp().time(),
        PhysicalTimeUs::new(80)
    );
    assert_eq!(
        observed.metadata().device_timestamp().provenance(),
        DeviceTimestampProvenance::HardwareCapture
    );
    assert_eq!(
        observed.metadata().host_received_at(),
        HostReceiptTimeUs::new(800)
    );
    assert_eq!(observed.capture_point(), CanCapturePoint::AdapterBusCapture);
    assert_eq!(observed.frame(), &status_frame());
}

#[test]
fn capabilities_reject_invalid_can_combinations() {
    assert_eq!(
        PhysicalAdapterCapabilities::new(metadata(1), 0, true, false),
        Err(PhysicalAdapterCapabilitiesError::ZeroNominalBitrate)
    );
    assert_eq!(
        PhysicalAdapterCapabilities::new(metadata(1), 500_000, false, true),
        Err(PhysicalAdapterCapabilitiesError::CanFdRequiresClassicCan)
    );

    let capabilities = PhysicalAdapterCapabilities::new(metadata(2), 500_000, true, false).unwrap();
    assert_eq!(capabilities.nominal_bitrate(), 500_000);
    assert!(capabilities.supports_classic_can());
    assert!(!capabilities.supports_can_fd());
}

#[test]
fn typed_gateway_events_preserve_scope_time_and_correlation() {
    let tx_id = CanTxId::new(44);
    let accepted = PhysicalTxAccepted::new(metadata(10), tx_id);
    let terminal = PhysicalTxTerminalResult::new(
        metadata(11),
        tx_id,
        PhysicalTxTerminalOutcome::ControllerReportedFailure(
            PhysicalTxControllerFailure::NoAcknowledgement,
        ),
    );
    let loss = PhysicalDataLoss::new(
        metadata(12),
        PhysicalDataLossQuantity::Exact(3),
        PhysicalDataLossReason::ReceiveOverflow,
    )
    .unwrap();
    let controller = PhysicalControllerStateChanged::new(metadata(13), CanControllerState::BusOff);
    let fault = GatewayProtocolFault::new(metadata(14), GatewayProtocolFaultKind::CrcMismatch);
    let health = PhysicalGatewayHealth::new(metadata(15), GatewayHealthState::Degraded);

    assert_eq!(accepted.metadata(), metadata(10));
    assert_eq!(accepted.tx_id(), tx_id);
    assert_eq!(terminal.metadata(), metadata(11));
    assert_eq!(terminal.tx_id(), tx_id);
    assert_eq!(
        terminal.outcome(),
        PhysicalTxTerminalOutcome::ControllerReportedFailure(
            PhysicalTxControllerFailure::NoAcknowledgement
        )
    );
    assert_eq!(loss.quantity(), PhysicalDataLossQuantity::Exact(3));
    assert_eq!(controller.state(), CanControllerState::BusOff);
    assert_eq!(fault.kind(), GatewayProtocolFaultKind::CrcMismatch);
    assert_eq!(health.state(), GatewayHealthState::Degraded);

    let events = [
        PhysicalGatewayEvent::TxAccepted(accepted),
        PhysicalGatewayEvent::TxTerminalResult(terminal),
        PhysicalGatewayEvent::DataLoss(loss),
        PhysicalGatewayEvent::ControllerStateChanged(controller),
        PhysicalGatewayEvent::ProtocolFault(fault),
        PhysicalGatewayEvent::Health(health),
    ];
    assert!(
        events
            .iter()
            .all(|event| event.gateway_metadata().unwrap().scope().adapter() == ADAPTER)
    );
}

#[test]
fn data_loss_requires_a_positive_count() {
    assert_eq!(
        PhysicalDataLoss::new(
            metadata(16),
            PhysicalDataLossQuantity::Exact(0),
            PhysicalDataLossReason::ReceiveOverflow,
        ),
        Err(PhysicalDataLossError::ZeroDroppedEventCount)
    );
}

#[test]
fn data_loss_keeps_unknown_quantities_honest_and_never_counts_can_frames() {
    let loss = HostDataLoss::new(
        HostEventMetadata::new(Some(metadata(17).scope()), HostReceiptTimeUs::new(1_700)),
        PhysicalDataLossQuantity::Unknown,
        HostDataLossReason::GatewaySequenceGap,
    )
    .unwrap();

    assert_eq!(loss.quantity(), PhysicalDataLossQuantity::Unknown);
    assert_eq!(loss.reason(), HostDataLossReason::GatewaySequenceGap);
    assert_eq!(
        loss.counted_unit(),
        "unavailable gateway event-stream facts, not CAN frames"
    );

    let exact_gap = HostDataLoss::new(
        HostEventMetadata::new(Some(metadata(18).scope()), HostReceiptTimeUs::new(1_800)),
        PhysicalDataLossQuantity::Exact(2),
        HostDataLossReason::GatewaySequenceGap,
    )
    .unwrap();
    assert_eq!(exact_gap.quantity(), PhysicalDataLossQuantity::Exact(2));
    assert_eq!(
        exact_gap.counted_unit(),
        "unavailable gateway event-stream facts, not CAN frames"
    );
}

#[test]
fn device_timestamp_provenance_distinguishes_software_and_hardware_capture() {
    let software_receive = PhysicalEventMetadata::new(
        ADAPTER,
        CHANNEL,
        BOOT,
        CONFIG,
        GatewayStreamSequence::new(19),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(190),
            DeviceTimestampProvenance::SoftwareReceive,
        ),
        HostReceiptTimeUs::new(1_900),
    );
    let hardware_capture = metadata(20);

    assert_eq!(
        software_receive.device_timestamp().provenance(),
        DeviceTimestampProvenance::SoftwareReceive
    );
    assert_eq!(
        hardware_capture.device_timestamp().provenance(),
        DeviceTimestampProvenance::HardwareCapture
    );
    assert_eq!(
        hardware_capture.host_received_at(),
        HostReceiptTimeUs::new(2_000)
    );
}

#[test]
fn host_originated_faults_do_not_fabricate_gateway_metadata() {
    let before_handshake = HostEventMetadata::new(None, HostReceiptTimeUs::new(2_100));
    let corrupt_packet =
        HostProtocolFault::new(before_handshake, HostProtocolFaultKind::CorruptPacket);
    let backpressure = HostDataLoss::new(
        HostEventMetadata::new(Some(metadata(21).scope()), HostReceiptTimeUs::new(2_200)),
        PhysicalDataLossQuantity::Unknown,
        HostDataLossReason::HostBackpressure,
    )
    .unwrap();
    let unknown_after_disconnect = HostTxTerminalResultUnknown::new(
        HostEventMetadata::new(Some(metadata(22).scope()), HostReceiptTimeUs::new(2_300)),
        CanTxId::new(45),
    );

    assert_eq!(corrupt_packet.metadata().last_known_scope(), None);
    let corrupt_packet_after_handshake = HostProtocolFault::new(
        HostEventMetadata::new(Some(metadata(21).scope()), HostReceiptTimeUs::new(2_150)),
        HostProtocolFaultKind::CorruptPacket,
    );
    assert_eq!(
        corrupt_packet_after_handshake.metadata().last_known_scope(),
        Some(metadata(21).scope()),
        "a host-detected corrupt packet may retain scope without fabricating gateway metadata"
    );
    assert_eq!(
        corrupt_packet.metadata().host_observed_at(),
        HostReceiptTimeUs::new(2_100)
    );
    assert_eq!(backpressure.quantity(), PhysicalDataLossQuantity::Unknown);
    assert_eq!(
        backpressure.counted_unit(),
        "gateway facts dropped by the host adapter, not CAN frames"
    );
    assert_eq!(unknown_after_disconnect.tx_id(), CanTxId::new(45));
    assert_eq!(
        unknown_after_disconnect.outcome(),
        PhysicalTxTerminalOutcome::Unknown
    );

    let events = [
        PhysicalGatewayEvent::HostProtocolFault(corrupt_packet),
        PhysicalGatewayEvent::HostDataLoss(backpressure),
        PhysicalGatewayEvent::HostTxTerminalResultUnknown(unknown_after_disconnect),
    ];
    assert!(
        events
            .iter()
            .all(|event| event.gateway_metadata().is_none())
    );
    assert!(events.iter().all(|event| event.host_metadata().is_some()));
}

fn metadata(sequence: u64) -> PhysicalEventMetadata {
    PhysicalEventMetadata::new(
        ADAPTER,
        CHANNEL,
        BOOT,
        CONFIG,
        GatewayStreamSequence::new(sequence),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(sequence * 10),
            DeviceTimestampProvenance::HardwareCapture,
        ),
        HostReceiptTimeUs::new(sequence * 100),
    )
}

fn status_frame() -> CanFrame {
    CanFrame::classic_data(CanIdentifier::standard(0x101).unwrap(), &[0; 8]).unwrap()
}

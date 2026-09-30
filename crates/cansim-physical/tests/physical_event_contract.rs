use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanIdentifier, CanTxId};
use cansim_physical::{
    CanControllerState, GatewayBootId, GatewayHealthState, GatewayProtocolFault,
    GatewayProtocolFaultKind, GatewayStreamSequence, HostReceiptTimeUs,
    PhysicalAdapterCapabilities, PhysicalAdapterCapabilitiesError, PhysicalCanFrameObserved,
    PhysicalChannelId, PhysicalConfigEpoch, PhysicalControllerStateChanged, PhysicalDataLoss,
    PhysicalDataLossError, PhysicalDataLossReason, PhysicalEventMetadata, PhysicalGatewayEvent,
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
    assert_eq!(observed.metadata().device_time(), PhysicalTimeUs::new(80));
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
    let loss =
        PhysicalDataLoss::new(metadata(12), 3, PhysicalDataLossReason::ReceiveOverflow).unwrap();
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
    assert_eq!(loss.dropped_event_count(), 3);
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
            .all(|event| event.metadata().scope().adapter() == ADAPTER)
    );
}

#[test]
fn data_loss_requires_a_positive_count() {
    assert_eq!(
        PhysicalDataLoss::new(metadata(16), 0, PhysicalDataLossReason::ReceiveOverflow),
        Err(PhysicalDataLossError::ZeroDroppedEventCount)
    );
}

fn metadata(sequence: u64) -> PhysicalEventMetadata {
    PhysicalEventMetadata::new(
        ADAPTER,
        CHANNEL,
        BOOT,
        CONFIG,
        GatewayStreamSequence::new(sequence),
        PhysicalTimeUs::new(sequence * 10),
        HostReceiptTimeUs::new(sequence * 100),
    )
}

fn status_frame() -> CanFrame {
    CanFrame::classic_data(CanIdentifier::standard(0x101).unwrap(), &[0; 8]).unwrap()
}

use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanIdentifier, CanTxId};
use cansim_physical::{
    BenchGrant, BenchGrantId, BenchGrantScope, BenchLease, BenchLeaseInvalidation, BenchRateLimit,
    CanFrameRule, DeviceTimestampProvenance, FakeGateway, FakeGatewayHost, GatewayBootId,
    GatewayHealthState, GatewayPacket, GatewayPacketCodec, GatewayPacketType,
    GatewayProtocolVersion, GatewayRequestId, HostDataLossReason, HostProtocolFaultKind,
    HostReceiptTimeUs, PhysicalChannelId, PhysicalConfigEpoch, PhysicalDataLossQuantity,
    PhysicalGatewayEvent,
};

const ADAPTER: AdapterId = AdapterId::new(7);
const CHANNEL: PhysicalChannelId = PhysicalChannelId::new(0);
const BOOT_ONE: GatewayBootId = GatewayBootId::new(100);
const BOOT_TWO: GatewayBootId = GatewayBootId::new(101);
const CONFIG: PhysicalConfigEpoch = PhysicalConfigEpoch::new(4);
const CONFIG_TWO: PhysicalConfigEpoch = PhysicalConfigEpoch::new(5);
const CONFIG_OLDER: PhysicalConfigEpoch = PhysicalConfigEpoch::new(3);

#[test]
fn fake_gateway_accepts_fragmented_and_concatenated_codec_packets_in_order() {
    let mut gateway = FakeGateway::new(BOOT_ONE, CONFIG);
    let capabilities = gateway.capabilities(10);
    let observation = gateway
        .observe_classic(
            20,
            DeviceTimestampProvenance::HardwareCapture,
            CanCapturePoint::AdapterBusCapture,
            status_frame(),
        )
        .unwrap();
    let mut host = FakeGatewayHost::new(ADAPTER, CHANNEL);

    assert!(
        host.receive_bytes(HostReceiptTimeUs::new(1_000), &capabilities[..4])
            .is_empty()
    );

    let mut remainder = capabilities[4..].to_vec();
    remainder.extend(observation);
    let events = host.receive_bytes(HostReceiptTimeUs::new(1_001), &remainder);

    assert_eq!(events.len(), 2);
    let PhysicalGatewayEvent::Capabilities(capabilities) = &events[0] else {
        panic!("first valid packet must establish capabilities");
    };
    assert_eq!(capabilities.metadata().scope().adapter(), ADAPTER);
    assert_eq!(capabilities.metadata().scope().channel(), CHANNEL);
    assert_eq!(capabilities.metadata().scope().boot(), BOOT_ONE);
    assert_eq!(capabilities.metadata().stream_sequence().value(), 0);
    assert_eq!(
        capabilities.metadata().host_received_at(),
        HostReceiptTimeUs::new(1_001)
    );

    let PhysicalGatewayEvent::CanFrameObserved(observed) = &events[1] else {
        panic!("second packet must become one physical observation");
    };
    assert_eq!(observed.metadata().stream_sequence().value(), 1);
    assert_eq!(
        observed.metadata().device_timestamp().provenance(),
        DeviceTimestampProvenance::HardwareCapture
    );
    assert_eq!(observed.capture_point(), CanCapturePoint::AdapterBusCapture);
    assert_eq!(observed.frame(), &status_frame());
}

#[test]
fn stream_gap_becomes_host_loss_before_the_later_gateway_fact() {
    let mut gateway = FakeGateway::new(BOOT_ONE, CONFIG);
    let capabilities = gateway.capabilities(10);
    gateway.drop_next_event_positions(2);
    let health = gateway.health(20, GatewayHealthState::Ready);
    let mut host = FakeGatewayHost::new(ADAPTER, CHANNEL);

    assert_eq!(
        host.receive_bytes(HostReceiptTimeUs::new(1_000), &capabilities)
            .len(),
        1
    );
    let events = host.receive_bytes(HostReceiptTimeUs::new(1_010), &health);

    assert_eq!(events.len(), 2);
    let PhysicalGatewayEvent::HostDataLoss(loss) = events[0] else {
        panic!("a sequence gap must remain host-originated loss evidence");
    };
    assert_eq!(loss.reason(), HostDataLossReason::GatewaySequenceGap);
    assert_eq!(loss.quantity(), PhysicalDataLossQuantity::Exact(2));
    assert!(events[0].gateway_metadata().is_none());
    let PhysicalGatewayEvent::Health(health) = events[1] else {
        panic!("the later packet remains usable after explicit loss evidence");
    };
    assert_eq!(health.metadata().stream_sequence().value(), 3);
}

#[test]
fn disconnect_marks_accepted_tx_unknown_and_invalidates_the_attached_lease() {
    let mut gateway = FakeGateway::new(BOOT_ONE, CONFIG);
    let capabilities = gateway.capabilities(10);
    let accepted = gateway.tx_accepted(11, CanTxId::new(55));
    let mut host = FakeGatewayHost::with_lease(ADAPTER, CHANNEL, lease());

    let _ = host.receive_bytes(HostReceiptTimeUs::new(1_000), &capabilities);
    let accepted_events = host.receive_bytes(HostReceiptTimeUs::new(1_001), &accepted);
    assert!(matches!(
        accepted_events.as_slice(),
        [PhysicalGatewayEvent::TxAccepted(_)]
    ));

    let disconnect = host.disconnect(HostReceiptTimeUs::new(1_002));
    assert!(matches!(
        disconnect.as_slice(),
        [
            PhysicalGatewayEvent::HostGatewayDisconnected(disconnected),
            PhysicalGatewayEvent::HostTxTerminalResultUnknown(unknown),
        ] if disconnected.metadata().last_known_scope().unwrap().boot() == BOOT_ONE
            && unknown.tx_id() == CanTxId::new(55)
    ));
    assert_eq!(
        host.lease_invalidation(),
        Some(BenchLeaseInvalidation::Disconnect)
    );
    assert!(host.disconnect(HostReceiptTimeUs::new(1_003)).is_empty());
}

#[test]
fn new_boot_marks_pending_tx_unknown_then_establishes_the_new_scope() {
    let mut first_boot = FakeGateway::new(BOOT_ONE, CONFIG);
    let first_capabilities = first_boot.capabilities(10);
    let accepted = first_boot.tx_accepted(11, CanTxId::new(56));
    let mut second_boot = FakeGateway::new(BOOT_TWO, CONFIG);
    let second_capabilities = second_boot.capabilities(5);
    let mut host = FakeGatewayHost::with_lease(ADAPTER, CHANNEL, lease());

    let _ = host.receive_bytes(HostReceiptTimeUs::new(1_000), &first_capabilities);
    let _ = host.receive_bytes(HostReceiptTimeUs::new(1_001), &accepted);
    let events = host.receive_bytes(HostReceiptTimeUs::new(1_100), &second_capabilities);

    assert!(matches!(
        events.as_slice(),
        [
            PhysicalGatewayEvent::HostTxTerminalResultUnknown(unknown),
            PhysicalGatewayEvent::Capabilities(capabilities),
        ] if unknown.tx_id() == CanTxId::new(56)
            && capabilities.metadata().scope().boot() == BOOT_TWO
            && capabilities.metadata().stream_sequence().value() == 0
    ));
    assert_eq!(
        host.lease_invalidation(),
        Some(BenchLeaseInvalidation::GatewayReboot)
    );
}

#[test]
fn same_boot_configuration_reset_is_a_host_fault_without_lifecycle_side_effects() {
    let mut first_configuration = FakeGateway::new(BOOT_ONE, CONFIG);
    let capabilities = first_configuration.capabilities(10);
    let accepted = first_configuration.tx_accepted(11, CanTxId::new(57));
    let mut reset_configuration = FakeGateway::new(BOOT_ONE, CONFIG_TWO);
    let reset_capabilities = reset_configuration.capabilities(1);
    let mut host = FakeGatewayHost::with_lease(ADAPTER, CHANNEL, lease());

    let _ = host.receive_bytes(HostReceiptTimeUs::new(1_000), &capabilities);
    let _ = host.receive_bytes(HostReceiptTimeUs::new(1_001), &accepted);
    let events = host.receive_bytes(HostReceiptTimeUs::new(1_002), &reset_capabilities);

    assert!(matches!(
        events.as_slice(),
        [PhysicalGatewayEvent::HostProtocolFault(fault)]
            if fault.kind() == HostProtocolFaultKind::CorruptPacket
    ));
    assert_eq!(host.lease_invalidation(), None);
    let disconnect = host.disconnect(HostReceiptTimeUs::new(1_003));
    assert!(matches!(
        disconnect.as_slice(),
        [
            PhysicalGatewayEvent::HostGatewayDisconnected(_),
            PhysicalGatewayEvent::HostTxTerminalResultUnknown(unknown),
        ]
            if unknown.tx_id() == CanTxId::new(57)
    ));
}

#[test]
fn same_boot_forward_configuration_transition_closes_pending_tx_then_establishes_scope() {
    let mut first_configuration = FakeGateway::new(BOOT_ONE, CONFIG);
    let capabilities = first_configuration.capabilities(10);
    let accepted = first_configuration.tx_accepted(11, CanTxId::new(58));
    let mut next_configuration = FakeGateway::new(BOOT_ONE, CONFIG_TWO);
    next_configuration.drop_next_event_positions(2);
    let next_capabilities = next_configuration.capabilities(12);
    let mut host = FakeGatewayHost::with_lease(ADAPTER, CHANNEL, lease());

    let _ = host.receive_bytes(HostReceiptTimeUs::new(1_000), &capabilities);
    let _ = host.receive_bytes(HostReceiptTimeUs::new(1_001), &accepted);
    let events = host.receive_bytes(HostReceiptTimeUs::new(1_002), &next_capabilities);

    assert!(matches!(
        events.as_slice(),
        [
            PhysicalGatewayEvent::HostTxTerminalResultUnknown(unknown),
            PhysicalGatewayEvent::Capabilities(capabilities),
        ] if unknown.tx_id() == CanTxId::new(58)
            && capabilities.metadata().scope().boot() == BOOT_ONE
            && capabilities.metadata().scope().configuration() == CONFIG_TWO
            && capabilities.metadata().stream_sequence().value() == 2
    ));
    assert_eq!(
        host.lease_invalidation(),
        Some(BenchLeaseInvalidation::ConfigurationChanged)
    );
}

#[test]
fn lower_same_boot_configuration_epoch_is_rejected_before_lifecycle_side_effects() {
    let mut first_configuration = FakeGateway::new(BOOT_ONE, CONFIG);
    let capabilities = first_configuration.capabilities(10);
    let accepted = first_configuration.tx_accepted(11, CanTxId::new(59));
    let mut older_configuration = FakeGateway::new(BOOT_ONE, CONFIG_OLDER);
    older_configuration.drop_next_event_positions(2);
    let older_capabilities = older_configuration.capabilities(12);
    let mut host = FakeGatewayHost::with_lease(ADAPTER, CHANNEL, lease());

    let _ = host.receive_bytes(HostReceiptTimeUs::new(1_000), &capabilities);
    let _ = host.receive_bytes(HostReceiptTimeUs::new(1_001), &accepted);
    let events = host.receive_bytes(HostReceiptTimeUs::new(1_002), &older_capabilities);

    assert!(matches!(
        events.as_slice(),
        [PhysicalGatewayEvent::HostProtocolFault(fault)]
            if fault.kind() == HostProtocolFaultKind::CorruptPacket
    ));
    assert_eq!(host.lease_invalidation(), None);
    assert!(matches!(
        host.disconnect(HostReceiptTimeUs::new(1_003)).as_slice(),
        [
            PhysicalGatewayEvent::HostGatewayDisconnected(_),
            PhysicalGatewayEvent::HostTxTerminalResultUnknown(unknown),
        ] if unknown.tx_id() == CanTxId::new(59)
    ));
}

#[test]
fn disconnect_resets_partial_and_oversize_decoder_state_before_a_valid_reconnect() {
    let mut first_gateway = FakeGateway::new(BOOT_ONE, CONFIG);
    let first_capabilities = first_gateway.capabilities(10);
    let mut host = FakeGatewayHost::new(ADAPTER, CHANNEL);

    assert!(
        host.receive_bytes(HostReceiptTimeUs::new(1_000), &first_capabilities[..4])
            .is_empty()
    );
    assert!(host.disconnect(HostReceiptTimeUs::new(1_001)).is_empty());
    assert!(matches!(
        host.receive_bytes(HostReceiptTimeUs::new(1_002), &first_capabilities)
            .as_slice(),
        [PhysicalGatewayEvent::Capabilities(_)]
    ));

    let oversize = vec![0x11; GatewayPacketCodec::MAX_ENCODED_PACKET_BYTES + 1];
    assert!(matches!(
        host.receive_bytes(HostReceiptTimeUs::new(1_003), &oversize)
            .as_slice(),
        [PhysicalGatewayEvent::HostProtocolFault(_)]
    ));
    assert!(matches!(
        host.disconnect(HostReceiptTimeUs::new(1_004)).as_slice(),
        [PhysicalGatewayEvent::HostGatewayDisconnected(_)]
    ));
    let mut reconnected_gateway = FakeGateway::new(BOOT_TWO, CONFIG);
    assert!(matches!(
        host.receive_bytes(
            HostReceiptTimeUs::new(1_005),
            &reconnected_gateway.capabilities(5),
        )
        .as_slice(),
        [PhysicalGatewayEvent::Capabilities(capabilities)]
            if capabilities.metadata().scope().boot() == BOOT_TWO
    ));
}

#[test]
fn bus_off_or_faulted_health_closes_authority_without_inventing_tx_outcomes() {
    let mut gateway = FakeGateway::new(BOOT_ONE, CONFIG);
    let capabilities = gateway.capabilities(10);
    let accepted = gateway.tx_accepted(11, CanTxId::new(60));
    let bus_off = gateway.controller_state(12, cansim_physical::CanControllerState::BusOff);
    let running = gateway.controller_state(13, cansim_physical::CanControllerState::Running);
    let ready = gateway.health(14, GatewayHealthState::Ready);
    let faulted = gateway.health(15, GatewayHealthState::Faulted);
    let mut host = FakeGatewayHost::with_lease(ADAPTER, CHANNEL, lease());

    let _ = host.receive_bytes(HostReceiptTimeUs::new(1_000), &capabilities);
    let _ = host.receive_bytes(HostReceiptTimeUs::new(1_001), &accepted);
    let bus_off_events = host.receive_bytes(HostReceiptTimeUs::new(1_002), &bus_off);
    assert!(matches!(
        bus_off_events.as_slice(),
        [PhysicalGatewayEvent::ControllerStateChanged(controller)]
            if controller.state() == cansim_physical::CanControllerState::BusOff
    ));
    assert_eq!(
        host.lease_invalidation(),
        Some(BenchLeaseInvalidation::ControllerFault)
    );
    assert!(matches!(
        host.receive_bytes(HostReceiptTimeUs::new(1_003), &running)
            .as_slice(),
        [PhysicalGatewayEvent::ControllerStateChanged(controller)]
            if controller.state() == cansim_physical::CanControllerState::Running
    ));
    assert!(matches!(
        host.receive_bytes(HostReceiptTimeUs::new(1_004), &ready)
            .as_slice(),
        [PhysicalGatewayEvent::Health(health)] if health.state() == GatewayHealthState::Ready
    ));
    assert_eq!(
        host.lease_invalidation(),
        Some(BenchLeaseInvalidation::ControllerFault),
        "healthy reports do not restore a fault-invalidated lease"
    );
    assert!(matches!(
        host.receive_bytes(HostReceiptTimeUs::new(1_005), &faulted)
            .as_slice(),
        [PhysicalGatewayEvent::Health(health)] if health.state() == GatewayHealthState::Faulted
    ));
    assert_eq!(
        host.lease_invalidation(),
        Some(BenchLeaseInvalidation::ControllerFault)
    );
    assert!(matches!(
        host.disconnect(HostReceiptTimeUs::new(1_006)).as_slice(),
        [
            PhysicalGatewayEvent::HostGatewayDisconnected(_),
            PhysicalGatewayEvent::HostTxTerminalResultUnknown(unknown),
        ] if unknown.tx_id() == CanTxId::new(60)
    ));
}

#[test]
fn corrupt_or_semantically_malformed_packets_create_host_faults_not_can_effects() {
    let mut gateway = FakeGateway::new(BOOT_ONE, CONFIG);
    let capabilities = gateway.capabilities(10);
    let valid_observation = gateway
        .observe_classic(
            20,
            DeviceTimestampProvenance::SoftwareReceive,
            CanCapturePoint::AdapterBusCapture,
            status_frame(),
        )
        .unwrap();
    let malformed_event = GatewayPacketCodec::encode(
        &GatewayPacket::new(
            GatewayProtocolVersion::V1,
            GatewayPacketType::GatewayEvent,
            0,
            GatewayRequestId::new(0),
            vec![0xFF],
        )
        .unwrap(),
    );
    let mut host = FakeGatewayHost::new(ADAPTER, CHANNEL);

    let _ = host.receive_bytes(HostReceiptTimeUs::new(1_000), &capabilities);
    let malformed = host.receive_bytes(HostReceiptTimeUs::new(1_001), &malformed_event);
    assert!(matches!(
        malformed.as_slice(),
        [PhysicalGatewayEvent::HostProtocolFault(fault)]
            if fault.kind() == HostProtocolFaultKind::CorruptPacket
    ));
    assert!(malformed.iter().all(|event| !matches!(
        event,
        PhysicalGatewayEvent::CanFrameObserved(_) | PhysicalGatewayEvent::TxAccepted(_)
    )));

    let mut crc_bad = valid_observation;
    let last_encoded_data = crc_bad.len() - 2;
    crc_bad[last_encoded_data] ^= 0x01;
    let corrupt = host.receive_bytes(HostReceiptTimeUs::new(1_002), &crc_bad);
    assert!(matches!(
        corrupt.as_slice(),
        [PhysicalGatewayEvent::HostProtocolFault(fault)]
            if fault.kind() == HostProtocolFaultKind::CorruptPacket
    ));

    let recovered_observation = gateway
        .observe_classic(
            30,
            DeviceTimestampProvenance::SoftwareReceive,
            CanCapturePoint::AdapterBusCapture,
            status_frame(),
        )
        .unwrap();
    let recovered = host.receive_bytes(HostReceiptTimeUs::new(1_003), &recovered_observation);
    assert!(matches!(
        recovered.as_slice(),
        [
            PhysicalGatewayEvent::HostDataLoss(_),
            PhysicalGatewayEvent::CanFrameObserved(_)
        ]
    ));
}

fn lease() -> BenchLease {
    let scope = BenchGrantScope::new(ADAPTER, CHANNEL, BOOT_ONE, CONFIG);
    BenchLease::new(BenchGrant::new(
        BenchGrantId::from_bytes([7; 16]),
        scope,
        cansim_physical::PhysicalTimeUs::new(10_000),
        CanFrameRule::classic_data(CanIdentifier::standard(0x100).unwrap(), 3, |_| true),
        BenchRateLimit::new(1, 1_000).unwrap(),
    ))
}

fn status_frame() -> CanFrame {
    CanFrame::classic_data(CanIdentifier::standard(0x101).unwrap(), &[0; 8]).unwrap()
}

use cansim_application::{
    MAX_PHYSICAL_HISTORY_PAGE_FACTS, PhysicalSessionError, PhysicalSessionInspection,
    PhysicalSessionSource,
};
use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanIdentifier};
use cansim_physical::{
    DeviceTimestamp, DeviceTimestampProvenance, FakeGateway, FakeGatewayHost, GatewayBootId,
    GatewayStreamSequence, HostReceiptTimeUs, PhysicalCanFrameObserved, PhysicalChannelId,
    PhysicalConfigEpoch, PhysicalEventMetadata, PhysicalGatewayEvent, PhysicalTimeUs,
};

const ADAPTER: AdapterId = AdapterId::new(7);
const FOREIGN_ADAPTER: AdapterId = AdapterId::new(8);
const CHANNEL: PhysicalChannelId = PhysicalChannelId::new(0);
const FOREIGN_CHANNEL: PhysicalChannelId = PhysicalChannelId::new(1);
const BOOT_ONE: GatewayBootId = GatewayBootId::new(100);
const BOOT_TWO: GatewayBootId = GatewayBootId::new(101);
const CONFIG_ONE: PhysicalConfigEpoch = PhysicalConfigEpoch::new(4);
const CONFIG_TWO: PhysicalConfigEpoch = PhysicalConfigEpoch::new(5);

fn status_frame(actual: u16, target: u16) -> CanFrame {
    let [actual_low, actual_high] = actual.to_le_bytes();
    let [target_low, target_high] = target.to_le_bytes();
    CanFrame::classic_data(
        CanIdentifier::standard(0x101).unwrap(),
        &[
            actual_low,
            actual_high,
            target_low,
            target_high,
            0b11,
            1,
            100,
            0,
        ],
    )
    .unwrap()
}

fn near_miss_extended_status() -> CanFrame {
    CanFrame::classic_data(
        CanIdentifier::extended(0x101).unwrap(),
        &[0, 0, 1, 0, 0, 0, 100, 0],
    )
    .unwrap()
}

fn near_miss_wrong_length() -> CanFrame {
    CanFrame::classic_data(CanIdentifier::standard(0x101).unwrap(), &[0; 7]).unwrap()
}

fn near_miss_reserved_byte() -> CanFrame {
    CanFrame::classic_data(
        CanIdentifier::standard(0x101).unwrap(),
        &[0, 0, 1, 0, 0, 0, 100, 1],
    )
    .unwrap()
}

fn observed_event(frame: CanFrame, sequence: u64) -> PhysicalGatewayEvent {
    let metadata = PhysicalEventMetadata::new(
        ADAPTER,
        CHANNEL,
        BOOT_ONE,
        CONFIG_ONE,
        GatewayStreamSequence::new(sequence),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(20 + sequence),
            DeviceTimestampProvenance::HardwareCapture,
        ),
        HostReceiptTimeUs::new(1_000 + sequence),
    );
    PhysicalGatewayEvent::CanFrameObserved(
        PhysicalCanFrameObserved::new(metadata, CanCapturePoint::AdapterBusCapture, frame).unwrap(),
    )
}

fn fake_events(
    adapter: AdapterId,
    channel: PhysicalChannelId,
    boot: GatewayBootId,
    configuration: PhysicalConfigEpoch,
    frames: &[CanFrame],
) -> Vec<cansim_physical::PhysicalGatewayEvent> {
    let mut gateway = FakeGateway::new(boot, configuration);
    let capabilities = gateway.capabilities(10);
    let packets = frames
        .iter()
        .enumerate()
        .map(|(index, frame)| {
            gateway
                .observe_classic(
                    20 + index as u64 * 10,
                    DeviceTimestampProvenance::HardwareCapture,
                    CanCapturePoint::AdapterBusCapture,
                    frame.clone(),
                )
                .unwrap()
        })
        .collect::<Vec<_>>();
    let mut host = FakeGatewayHost::new(adapter, channel);
    assert!(
        host.receive_bytes(HostReceiptTimeUs::new(1_000), &capabilities[..4])
            .is_empty()
    );
    let mut remaining = capabilities[4..].to_vec();
    for packet in packets {
        remaining.extend(packet);
    }
    host.receive_bytes(HostReceiptTimeUs::new(1_001), &remaining)
}

#[test]
fn fragmented_and_concatenated_fake_packets_become_immutable_source_aware_history() {
    let events = fake_events(
        ADAPTER,
        CHANNEL,
        BOOT_ONE,
        CONFIG_ONE,
        &[status_frame(210, 725)],
    );
    let mut session = PhysicalSessionInspection::fake_gateway(ADAPTER, CHANNEL, 8).unwrap();
    for event in events {
        session.ingest(event).unwrap();
    }

    let page = session.page(None, 8).unwrap();
    assert_eq!(
        page.source(),
        PhysicalSessionSource::FakeGatewayTest {
            adapter: ADAPTER,
            channel: CHANNEL,
        }
    );
    assert_eq!(page.facts().len(), 2);
    assert_eq!(page.facts()[0].append_sequence().value(), 1);
    assert_eq!(page.facts()[1].append_sequence().value(), 2);
    let raw = page.facts()[1].event().gateway_metadata().unwrap();
    assert_eq!(raw.scope().adapter(), ADAPTER);
    assert_eq!(raw.scope().channel(), CHANNEL);
    assert_eq!(raw.scope().boot(), BOOT_ONE);
    assert_eq!(raw.stream_sequence().value(), 1);
    assert_eq!(
        raw.device_timestamp().provenance(),
        DeviceTimestampProvenance::HardwareCapture
    );
    assert_eq!(raw.host_received_at(), HostReceiptTimeUs::new(1_001));
    assert_eq!(session.samples().len(), 1);
    assert_eq!(
        session.current_values().unwrap().actual_position_ticks(),
        210
    );
    assert_eq!(
        session.current_values().unwrap().target_position_ticks(),
        725
    );
}

#[test]
fn live_esp32_history_is_distinct_from_fake_input_and_stays_receive_only() {
    let mut session = PhysicalSessionInspection::live_esp32_gateway(ADAPTER, CHANNEL, 8).unwrap();
    let event = observed_event(status_frame(210, 725), 0);
    session.ingest(event).unwrap();

    assert_eq!(
        session.source(),
        PhysicalSessionSource::LiveEsp32Gateway {
            adapter: ADAPTER,
            channel: CHANNEL,
        }
    );
    assert_eq!(session.page(None, 8).unwrap().facts().len(), 1);
    assert_eq!(session.samples().len(), 1);
}

#[test]
fn reopening_live_esp32_evidence_preserves_its_source_label() {
    let mut session = PhysicalSessionInspection::live_esp32_gateway(ADAPTER, CHANNEL, 8).unwrap();
    session
        .ingest(observed_event(status_frame(210, 725), 0))
        .unwrap();

    let reopened = PhysicalSessionInspection::from_snapshot(session.snapshot()).unwrap();

    assert_eq!(
        reopened.source(),
        PhysicalSessionSource::LiveEsp32Gateway {
            adapter: ADAPTER,
            channel: CHANNEL,
        }
    );
    assert_eq!(reopened.page(None, 8).unwrap().facts().len(), 1);
    assert_eq!(
        reopened.current_values().unwrap().actual_position_ticks(),
        210
    );
}

#[test]
fn host_only_provenance_never_invents_gateway_metadata() {
    let mut session = PhysicalSessionInspection::fake_gateway(ADAPTER, CHANNEL, 8).unwrap();
    let mut gateway = FakeGateway::new(BOOT_ONE, CONFIG_ONE);
    let packet = gateway.capabilities(10);
    let mut host = FakeGatewayHost::new(ADAPTER, CHANNEL);
    let _ = host.receive_bytes(HostReceiptTimeUs::new(1_000), &packet);
    let host_events = host.disconnect(HostReceiptTimeUs::new(1_001));
    for event in host_events {
        session.ingest(event).unwrap();
    }

    let page = session.page(None, 8).unwrap();
    assert_eq!(page.facts().len(), 1);
    assert!(page.facts()[0].event().gateway_metadata().is_none());
    assert_eq!(
        page.facts()[0]
            .event()
            .host_metadata()
            .unwrap()
            .host_observed_at(),
        HostReceiptTimeUs::new(1_001)
    );
}

#[test]
fn exact_standard_classic_status_projects_but_near_misses_remain_raw_only() {
    let mut session = PhysicalSessionInspection::fake_gateway(ADAPTER, CHANNEL, 8).unwrap();
    for event in [
        observed_event(status_frame(210, 725), 0),
        observed_event(near_miss_extended_status(), 1),
        observed_event(near_miss_wrong_length(), 2),
        observed_event(near_miss_reserved_byte(), 3),
    ] {
        session.ingest(event).unwrap();
    }

    assert_eq!(session.page(None, 8).unwrap().facts().len(), 4);
    assert_eq!(session.samples().len(), 1);
    assert_eq!(session.samples()[0].actual_position_ticks(), 210);
    assert_eq!(session.samples()[0].target_position_ticks(), 725);
}

#[test]
fn foreign_selected_scope_is_rejected_before_history_or_projection_mutates() {
    let mut session = PhysicalSessionInspection::fake_gateway(ADAPTER, CHANNEL, 8).unwrap();
    for event in fake_events(
        ADAPTER,
        CHANNEL,
        BOOT_ONE,
        CONFIG_ONE,
        &[status_frame(10, 20)],
    ) {
        session.ingest(event).unwrap();
    }
    let fact_count = session.page(None, 8).unwrap().facts().len();
    let sample_count = session.samples().len();
    let current = session.current_values();

    let foreign = fake_events(
        FOREIGN_ADAPTER,
        FOREIGN_CHANNEL,
        BOOT_ONE,
        CONFIG_ONE,
        &[status_frame(30, 40)],
    );
    assert!(matches!(
        session.ingest(foreign.into_iter().next().unwrap()),
        Err(PhysicalSessionError::ForeignGatewayScope { .. })
    ));
    assert_eq!(session.page(None, 8).unwrap().facts().len(), fact_count);
    assert_eq!(session.samples().len(), sample_count);
    assert_eq!(session.current_values(), current);
}

#[test]
fn discontinuities_start_new_segments_and_reboot_never_joins_device_time() {
    let mut session = PhysicalSessionInspection::fake_gateway(ADAPTER, CHANNEL, 8).unwrap();
    for event in fake_events(
        ADAPTER,
        CHANNEL,
        BOOT_ONE,
        CONFIG_ONE,
        &[status_frame(10, 20)],
    ) {
        session.ingest(event).unwrap();
    }
    let initial_segment = session.samples()[0].segment();
    for event in fake_events(
        ADAPTER,
        CHANNEL,
        BOOT_TWO,
        CONFIG_ONE,
        &[status_frame(30, 40)],
    ) {
        session.ingest(event).unwrap();
    }
    assert_eq!(session.samples().len(), 2);
    assert_ne!(session.samples()[1].segment(), initial_segment);
    assert_eq!(session.samples()[1].device_timestamp().time().value(), 20);
    assert_eq!(
        session.current_values().unwrap().actual_position_ticks(),
        30
    );

    for event in fake_events(
        ADAPTER,
        CHANNEL,
        BOOT_TWO,
        CONFIG_TWO,
        &[status_frame(50, 60)],
    ) {
        session.ingest(event).unwrap();
    }
    assert_ne!(
        session.samples()[2].segment(),
        session.samples()[1].segment()
    );
}

#[test]
fn explicit_fake_gateway_sequence_loss_clears_current_values_before_a_new_chart_segment() {
    let mut gateway = FakeGateway::new(BOOT_ONE, CONFIG_ONE);
    let capabilities = gateway.capabilities(10);
    let first_status = gateway
        .observe_classic(
            20,
            DeviceTimestampProvenance::HardwareCapture,
            CanCapturePoint::AdapterBusCapture,
            status_frame(10, 20),
        )
        .unwrap();
    gateway.drop_next_event_positions(1);
    let later_status = gateway
        .observe_classic(
            30,
            DeviceTimestampProvenance::HardwareCapture,
            CanCapturePoint::AdapterBusCapture,
            status_frame(30, 40),
        )
        .unwrap();
    let mut host = FakeGatewayHost::new(ADAPTER, CHANNEL);
    let mut session = PhysicalSessionInspection::fake_gateway(ADAPTER, CHANNEL, 8).unwrap();
    for event in host.receive_bytes(HostReceiptTimeUs::new(1_000), &capabilities) {
        session.ingest(event).unwrap();
    }
    for event in host.receive_bytes(HostReceiptTimeUs::new(1_001), &first_status) {
        session.ingest(event).unwrap();
    }
    let first_segment = session.samples()[0].segment();
    for event in host.receive_bytes(HostReceiptTimeUs::new(1_002), &later_status) {
        session.ingest(event).unwrap();
    }

    assert_eq!(session.page(None, 8).unwrap().facts().len(), 4);
    assert_eq!(session.samples().len(), 2);
    assert_ne!(session.samples()[1].segment(), first_segment);
    assert_eq!(
        session.current_values().unwrap().actual_position_ticks(),
        30
    );
}

#[test]
fn capacity_exhaustion_preserves_prefix_clears_current_and_blocks_later_projection() {
    let mut session = PhysicalSessionInspection::fake_gateway(ADAPTER, CHANNEL, 2).unwrap();
    let events = fake_events(
        ADAPTER,
        CHANNEL,
        BOOT_ONE,
        CONFIG_ONE,
        &[status_frame(10, 20), status_frame(30, 40)],
    );
    session.ingest(events[0].clone()).unwrap();
    session.ingest(events[1].clone()).unwrap();
    assert!(matches!(
        session.ingest(events[2].clone()),
        Err(PhysicalSessionError::HistoryCapacityExhausted)
    ));
    assert!(session.history_exhausted());
    assert!(session.current_values().is_none());
    assert_eq!(session.samples().len(), 1);
    assert!(matches!(
        session.ingest(events[2].clone()),
        Err(PhysicalSessionError::HistoryCapacityExhausted)
    ));
    assert_eq!(session.page(None, 8).unwrap().facts().len(), 2);
}

#[test]
fn a_cursor_from_another_session_is_rejected() {
    let mut first = PhysicalSessionInspection::fake_gateway(ADAPTER, CHANNEL, 8).unwrap();
    for event in fake_events(
        ADAPTER,
        CHANNEL,
        BOOT_ONE,
        CONFIG_ONE,
        &[status_frame(10, 20)],
    ) {
        first.ingest(event).unwrap();
    }
    let cursor = first.page(None, 1).unwrap().next_cursor().unwrap();
    let second = PhysicalSessionInspection::fake_gateway(ADAPTER, CHANNEL, 8).unwrap();
    assert_eq!(
        second.page(Some(cursor), 1),
        Err(PhysicalSessionError::ForeignCursor)
    );
    assert!(matches!(
        second.page(None, MAX_PHYSICAL_HISTORY_PAGE_FACTS + 1),
        Err(PhysicalSessionError::InvalidPageLimit)
    ));
}

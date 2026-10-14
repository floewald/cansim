use cansim_application::{LivePhysicalFeed, LivePhysicalFeedError};
use cansim_core::{
    AdapterId, CanCapturePoint, CanFdFlags, CanFrame, CanIdentifier, ClassicDlc,
    ErrorStateIndicator,
};
use cansim_physical::{
    DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayStreamSequence,
    HostEventMetadata, HostProtocolFault, HostProtocolFaultKind, HostReceiptTimeUs,
    PhysicalCanFrameObserved, PhysicalChannelId, PhysicalConfigEpoch, PhysicalEventMetadata,
    PhysicalGatewayEvent, PhysicalHistorySource, PhysicalTimeUs,
};

fn feed(capacity: usize) -> LivePhysicalFeed {
    LivePhysicalFeed::new(
        PhysicalHistorySource::FakeGatewayTest {
            adapter: AdapterId::new(1),
            channel: PhysicalChannelId::new(0),
        },
        capacity,
    )
    .unwrap()
}

fn observation(
    sequence: u64,
    boot: u64,
    config: u64,
    point: CanCapturePoint,
    frame: CanFrame,
) -> PhysicalGatewayEvent {
    PhysicalGatewayEvent::CanFrameObserved(
        PhysicalCanFrameObserved::new(
            PhysicalEventMetadata::new(
                AdapterId::new(1),
                PhysicalChannelId::new(0),
                GatewayBootId::new(boot),
                PhysicalConfigEpoch::new(config),
                GatewayStreamSequence::new(sequence),
                DeviceTimestamp::new(
                    PhysicalTimeUs::new(1_000 + sequence),
                    DeviceTimestampProvenance::SoftwareReceive,
                ),
                HostReceiptTimeUs::new(10_000 + sequence),
            ),
            point,
            frame,
        )
        .unwrap(),
    )
}

fn classic(sequence: u64, id: u32, bytes: &[u8]) -> PhysicalGatewayEvent {
    observation(
        sequence,
        7,
        3,
        CanCapturePoint::AdapterBusCapture,
        CanFrame::classic_data(CanIdentifier::standard(id).unwrap(), bytes).unwrap(),
    )
}

fn fault() -> PhysicalGatewayEvent {
    PhysicalGatewayEvent::HostProtocolFault(HostProtocolFault::new(
        HostEventMetadata::new(None, HostReceiptTimeUs::new(5)),
        HostProtocolFaultKind::EventBeforeCapabilities,
    ))
}

#[test]
fn latest_raw_reference_clocks_and_counts_are_independent_of_trace_pages() {
    let mut source = feed(10);
    source.publish(classic(1, 0x101, &[1])).unwrap();
    source.publish(classic(2, 0x102, &[9])).unwrap();
    source.publish(classic(3, 0x101, &[1])).unwrap();
    let last = source.publish(classic(4, 0x101, &[2, 3])).unwrap();
    let trace = source.page(None, 1).unwrap();
    let snapshot = source.latest_messages(128).unwrap();
    assert_eq!(snapshot.feed, source.id());
    assert_eq!(snapshot.source, trace.source);
    assert_eq!(snapshot.retained_facts, 4);
    assert_eq!(snapshot.retained_observations, 4);
    assert_eq!(snapshot.excluded_observations, 0);
    assert_eq!(snapshot.evicted_facts, 0);
    assert_eq!(snapshot.rows.len(), 2);
    assert_eq!(snapshot.rows[0].reference, last);
    assert_eq!(snapshot.rows[0].retained_observed_count, 3);
    assert_eq!(
        snapshot.rows[0].latest_observation.frame().payload(),
        Some(&[2, 3][..])
    );
    let metadata = snapshot.rows[0].latest_observation.metadata();
    assert_eq!(metadata.device_timestamp().time().value(), 1_004);
    assert_eq!(metadata.host_received_at().value(), 10_004);
    assert_eq!(metadata.stream_sequence().value(), 4);
    assert_eq!(snapshot, source.latest_messages(128).unwrap());
    assert_eq!(trace, source.page(None, 1).unwrap());
    assert_eq!(
        source.page(Some(trace.next_cursor), 1).unwrap().rows[0]
            .reference()
            .sequence()
            .value(),
        2
    );
}

#[test]
fn identifier_form_scope_and_capture_point_are_separate_but_fd_flags_are_not_keys() {
    let mut source = feed(20);
    let standard = CanIdentifier::standard(0x101).unwrap();
    let extended = CanIdentifier::extended(0x101).unwrap();
    let variants = [
        (
            7,
            3,
            CanCapturePoint::AdapterBusCapture,
            CanFrame::classic_data(standard, &[1]).unwrap(),
        ),
        (
            7,
            3,
            CanCapturePoint::AdapterBusCapture,
            CanFrame::classic_data(extended, &[1]).unwrap(),
        ),
        (
            7,
            3,
            CanCapturePoint::AdapterBusCapture,
            CanFrame::classic_remote(standard, ClassicDlc::new(8).unwrap()),
        ),
        (
            7,
            3,
            CanCapturePoint::AdapterBusCapture,
            CanFrame::fd_data(
                standard,
                &[1],
                CanFdFlags::new(false, ErrorStateIndicator::ErrorActive),
            )
            .unwrap(),
        ),
        (
            8,
            3,
            CanCapturePoint::AdapterBusCapture,
            CanFrame::classic_data(standard, &[1]).unwrap(),
        ),
        (
            7,
            4,
            CanCapturePoint::AdapterBusCapture,
            CanFrame::classic_data(standard, &[1]).unwrap(),
        ),
        (
            7,
            3,
            CanCapturePoint::AdapterLocalTxEcho,
            CanFrame::classic_data(standard, &[1]).unwrap(),
        ),
    ];
    for (index, (boot, config, point, frame)) in variants.into_iter().enumerate() {
        source
            .publish(observation(index as u64, boot, config, point, frame))
            .unwrap();
    }
    let changed = CanFrame::fd_data(
        standard,
        &[2; 12],
        CanFdFlags::new(true, ErrorStateIndicator::ErrorPassive),
    )
    .unwrap();
    source
        .publish(observation(
            8,
            7,
            3,
            CanCapturePoint::AdapterBusCapture,
            changed.clone(),
        ))
        .unwrap();
    let snapshot = source.latest_messages(128).unwrap();
    assert_eq!(snapshot.rows.len(), 7);
    assert_eq!(snapshot.retained_observations, 8);
    assert_eq!(snapshot.rows[0].retained_observed_count, 2);
    assert_eq!(snapshot.rows[0].latest_observation.frame(), &changed);
    for (index, row) in snapshot.rows.iter().enumerate() {
        assert_eq!(row.key.scope, row.latest_observation.metadata().scope());
        assert_eq!(
            row.key.capture_point,
            row.latest_observation.capture_point()
        );
        assert_eq!(
            row.key.identifier,
            row.latest_observation.frame().identifier()
        );
        assert_eq!(row.key.form, row.latest_observation.frame().form());
        assert!(
            snapshot.rows[..index]
                .iter()
                .all(|other| other.key != row.key)
        );
    }
}

#[test]
fn eviction_counts_only_retained_observations_and_does_not_rewrite_frozen_snapshots() {
    let mut source = feed(3);
    source.publish(classic(1, 0x101, &[1])).unwrap();
    source.publish(classic(2, 0x101, &[2])).unwrap();
    let frozen = source.latest_messages(1).unwrap();
    source.publish(fault()).unwrap();
    source.publish(classic(3, 0x101, &[3])).unwrap();
    source.publish(classic(4, 0x102, &[4])).unwrap();
    let snapshot = source.latest_messages(1).unwrap();
    assert_eq!(snapshot.evicted_facts, 2);
    assert_eq!(snapshot.retained_facts, 3);
    assert_eq!(snapshot.retained_observations, 2);
    assert_eq!(snapshot.excluded_observations, 1);
    assert_eq!(snapshot.rows[0].retained_observed_count, 1);
    assert_eq!(frozen.rows[0].retained_observed_count, 2);
    assert_eq!(
        frozen.rows[0].latest_observation.frame().payload(),
        Some(&[2][..])
    );
    assert_eq!(source.page(None, 3).unwrap().rows[0].event(), &fault());
    assert_eq!(source.page(None, 3).unwrap().omitted.unwrap().count(), 2);
}

#[test]
fn empty_non_can_and_row_bounds_do_not_invent_messages() {
    let mut source = feed(2);
    assert!(source.latest_messages(1).unwrap().rows.is_empty());
    source.publish(fault()).unwrap();
    let snapshot = source.latest_messages(128).unwrap();
    assert!(snapshot.rows.is_empty());
    assert_eq!(snapshot.retained_facts, 1);
    assert_eq!(snapshot.retained_observations, 0);
    assert_eq!(snapshot.excluded_observations, 0);
    for limit in [0, 129] {
        assert_eq!(
            source.latest_messages(limit),
            Err(LivePhysicalFeedError::InvalidLatestMessageLimit)
        );
    }
}

#[test]
fn row_bound_reports_excluded_observations_not_guessed_unique_identities() {
    let mut source = feed(140);
    source.publish(classic(1, 0, &[0])).unwrap();
    source.publish(classic(2, 0, &[1])).unwrap();
    for id in 1..=128 {
        source
            .publish(classic(u64::from(id) + 2, id, &[1]))
            .unwrap();
    }
    let snapshot = source.latest_messages(128).unwrap();
    assert_eq!(snapshot.rows.len(), 128);
    assert_eq!(snapshot.retained_observations, 130);
    assert_eq!(snapshot.excluded_observations, 2);
    assert_eq!(
        snapshot.rows[0].key.identifier,
        CanIdentifier::standard(128).unwrap()
    );
    assert_eq!(
        snapshot.rows.last().unwrap().key.identifier,
        CanIdentifier::standard(1).unwrap()
    );
}

#[test]
fn long_publication_and_independent_sessions_never_accumulate_query_counts() {
    let mut a = feed(3);
    let mut b = feed(3);
    for sequence in 0..10_000 {
        a.publish(classic(sequence, 0x101, &[1])).unwrap();
    }
    b.publish(classic(1, 0x101, &[1])).unwrap();
    let left = a.latest_messages(1).unwrap();
    let right = b.latest_messages(1).unwrap();
    assert_ne!(left.feed, right.feed);
    assert_ne!(left.rows[0].reference, right.rows[0].reference);
    assert_eq!(left.rows[0].retained_observed_count, 3);
    assert_eq!(left.evicted_facts, 9_997);
    assert_eq!(right.rows[0].retained_observed_count, 1);
    assert_eq!(left, a.latest_messages(1).unwrap());
}

use cansim_application::{
    LivePhysicalFeed, LivePhysicalFeedError, MAX_LIVE_PHYSICAL_FEED_FACTS,
    MAX_LIVE_PHYSICAL_FEED_PAGE, development_physical_motor_bench_events,
};
use cansim_core::AdapterId;
use cansim_physical::{
    HostEventMetadata, HostGatewayDisconnected, HostReceiptTimeUs, PhysicalAdapterCapabilities,
    PhysicalChannelId, PhysicalEventMetadata, PhysicalGatewayEvent, PhysicalHistorySource,
};

fn source(adapter: u64, channel: u16) -> PhysicalHistorySource {
    PhysicalHistorySource::FakeGatewayTest {
        adapter: AdapterId::new(adapter),
        channel: PhysicalChannelId::new(channel),
    }
}

#[test]
fn empty_tail_can_continue_without_replaying_old_rows() {
    let mut feed = LivePhysicalFeed::new(source(1, 0), 2).unwrap();
    let empty = feed.page(None, 1).unwrap();
    assert!(empty.rows.is_empty());
    let events = development_physical_motor_bench_events();
    let first = feed.publish(events[0].clone()).unwrap();
    let page = feed.page(Some(empty.next_cursor), 1).unwrap();
    assert_eq!(page.rows[0].reference(), first);
    assert!(!page.has_more);
    let caught_up = feed.page(Some(page.next_cursor), 1).unwrap();
    assert!(caught_up.rows.is_empty());
    let second = feed.publish(events[1].clone()).unwrap();
    let later = feed.page(Some(caught_up.next_cursor), 1).unwrap();
    assert_eq!(later.rows.len(), 1);
    assert_eq!(later.rows[0].reference(), second);
    assert_eq!(later.rows[0].event(), &events[1]);
    assert!(later.omitted.is_none());
}

#[test]
fn independent_readers_receive_identical_typed_facts_and_clocks() {
    let events = development_physical_motor_bench_events();
    let mut feed = LivePhysicalFeed::new(source(1, 0), 4).unwrap();
    for event in &events {
        feed.publish(event.clone()).unwrap();
    }
    let a = feed.page(None, 2).unwrap();
    let b = feed.page(None, 2).unwrap();
    assert_eq!(a, b, "reading is not a destructive mailbox receive");
    assert!(a.has_more);
    let tail = feed.page(Some(a.next_cursor), 2).unwrap();
    assert!(!tail.has_more);
    assert_eq!(tail, feed.page(Some(b.next_cursor), 2).unwrap());
    assert_eq!(a.source, source(1, 0));
    let observed: Vec<_> = a
        .rows
        .iter()
        .chain(&tail.rows)
        .map(|row| row.event().clone())
        .collect();
    assert_eq!(
        observed, events,
        "including explicit loss and both original clocks"
    );
}

#[test]
fn capacity_one_rolls_with_stable_references_and_exact_display_omission() {
    let events = development_physical_motor_bench_events();
    let mut feed = LivePhysicalFeed::new(source(1, 0), 1).unwrap();
    let first = feed.publish(events[0].clone()).unwrap();
    let frozen = feed.page(None, 1).unwrap();
    let second = feed.publish(events[1].clone()).unwrap();
    let third = feed.publish(events[3].clone()).unwrap();
    let page = feed.page(Some(frozen.next_cursor), 1).unwrap();
    assert_eq!(page.rows.len(), 1);
    assert_eq!(page.rows[0].reference(), third);
    assert_eq!(page.rows[0].event(), &events[3]);
    let missed = page.omitted.unwrap();
    assert_eq!(missed.first(), second);
    assert_eq!(missed.last(), second);
    assert_eq!(missed.count(), 1);
    // This frozen owned page is not rewritten by subsequent cache eviction.
    assert_eq!(frozen.rows[0].reference(), first);
    let fresh = feed.page(None, 1).unwrap();
    let all_missed = fresh.omitted.unwrap();
    assert_eq!(all_missed.first(), first);
    assert_eq!(all_missed.last(), second);
    assert_eq!(all_missed.count(), 2);
    assert!(
        feed.page(Some(page.next_cursor), 1)
            .unwrap()
            .omitted
            .is_none()
    );
}

#[test]
fn same_adapter_does_not_make_a_new_sessions_cursor_or_reference_valid() {
    let event = development_physical_motor_bench_events()[0].clone();
    let mut old = LivePhysicalFeed::new(source(1, 0), 1).unwrap();
    let mut new = LivePhysicalFeed::new(source(1, 0), 1).unwrap();
    let old_ref = old.publish(event.clone()).unwrap();
    let new_ref = new.publish(event).unwrap();
    assert_eq!(old_ref.sequence(), new_ref.sequence());
    assert_ne!(old_ref.feed(), new_ref.feed());
    let cursor = old.page(None, 1).unwrap().next_cursor;
    assert_eq!(
        new.page(Some(cursor), 1),
        Err(LivePhysicalFeedError::ForeignCursor)
    );
}

#[test]
fn foreign_source_is_refused_without_evicting_or_consuming_append_identity() {
    let event = development_physical_motor_bench_events()[0].clone();
    for other_source in [source(2, 0), source(1, 1)] {
        let mut foreign = LivePhysicalFeed::new(other_source, 1).unwrap();
        assert_eq!(
            foreign.publish(event.clone()),
            Err(LivePhysicalFeedError::ForeignScope)
        );
        assert!(foreign.page(None, 1).unwrap().rows.is_empty());
    }
    let mut feed = LivePhysicalFeed::new(source(1, 0), 1).unwrap();
    feed.publish(event.clone()).unwrap();
    let before = feed.page(None, 1).unwrap();
    let original = event.gateway_metadata().unwrap();
    let foreign_metadata = PhysicalEventMetadata::new(
        AdapterId::new(2),
        original.scope().channel(),
        original.scope().boot(),
        original.scope().configuration(),
        original.stream_sequence(),
        original.device_timestamp(),
        original.host_received_at(),
    );
    let foreign = PhysicalGatewayEvent::Capabilities(
        PhysicalAdapterCapabilities::new(foreign_metadata, 500_000, true, false).unwrap(),
    );
    assert_eq!(
        feed.publish(foreign),
        Err(LivePhysicalFeedError::ForeignScope)
    );
    assert_eq!(feed.page(None, 1).unwrap(), before);
    assert_eq!(feed.publish(event).unwrap().sequence().value(), 2);
}

#[test]
fn host_facts_keep_unknown_scope_and_refuse_a_known_foreign_scope() {
    let original = development_physical_motor_bench_events()[0]
        .gateway_metadata()
        .unwrap();
    let mut feed = LivePhysicalFeed::new(source(2, 0), 1).unwrap();
    let known_foreign =
        PhysicalGatewayEvent::HostGatewayDisconnected(HostGatewayDisconnected::new(
            HostEventMetadata::new(Some(original.scope()), HostReceiptTimeUs::new(9)),
        ));
    assert_eq!(
        feed.publish(known_foreign),
        Err(LivePhysicalFeedError::ForeignScope)
    );
    let unknown = PhysicalGatewayEvent::HostGatewayDisconnected(HostGatewayDisconnected::new(
        HostEventMetadata::new(None, HostReceiptTimeUs::new(10)),
    ));
    feed.publish(unknown.clone()).unwrap();
    let page = feed.page(None, 1).unwrap();
    assert_eq!(page.rows[0].event(), &unknown);
    assert_eq!(page.rows[0].reference().sequence().value(), 1);
    assert!(page.rows[0].event().gateway_metadata().is_none());
}

#[test]
fn cache_and_query_limits_are_explicit_and_queries_do_not_change_progress() {
    for capacity in [0, MAX_LIVE_PHYSICAL_FEED_FACTS + 1] {
        assert!(matches!(
            LivePhysicalFeed::new(source(1, 0), capacity),
            Err(LivePhysicalFeedError::InvalidCapacity)
        ));
    }
    let mut feed = LivePhysicalFeed::new(source(1, 0), 1).unwrap();
    let event = development_physical_motor_bench_events()[0].clone();
    let first = feed.publish(event.clone()).unwrap();
    for limit in [0, MAX_LIVE_PHYSICAL_FEED_PAGE + 1] {
        assert_eq!(
            feed.page(None, limit),
            Err(LivePhysicalFeedError::InvalidPageLimit)
        );
    }
    assert_eq!(feed.page(None, 1).unwrap().rows[0].reference(), first);
    let second = feed.publish(event).unwrap();
    assert_eq!(second.sequence().value(), first.sequence().value() + 1);
}

#[test]
fn publication_outlives_former_capture_limit_without_an_unbounded_cache() {
    let event = development_physical_motor_bench_events()[1].clone();
    let mut feed = LivePhysicalFeed::new(source(1, 0), 3).unwrap();
    // Repeated typed input checks local append/cache behavior, not electrical
    // sequence validation or an elapsed-time soak. The upstream owner owns those.
    for _ in 0..10_000 {
        feed.publish(event.clone()).unwrap();
    }
    let page = feed.page(None, MAX_LIVE_PHYSICAL_FEED_PAGE).unwrap();
    assert_eq!(page.rows.len(), 3);
    assert_eq!(page.rows[0].reference().sequence().value(), 9998);
    assert_eq!(page.omitted.unwrap().count(), 9997);
    assert!(!page.has_more);
    assert!(page.rows.iter().all(|row| row.event() == &event));
}

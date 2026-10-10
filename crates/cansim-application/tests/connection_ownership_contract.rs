use std::sync::{Arc, Barrier};

use cansim_application::{
    ConnectionReservationError as Error, ConnectionReservationRegistry as Registry,
    ConnectionReservationTarget as Target, ConnectionResourceKey as Key, LivePhysicalFeed,
    LivePhysicalFeedError, MAX_CONNECTION_RESERVATIONS, MAX_CONNECTION_RESOURCE_KEY_BYTES,
    development_physical_motor_bench_events,
};
use cansim_core::AdapterId;
use cansim_physical::{
    HostEventMetadata, HostGatewayDisconnected, HostReceiptTimeUs, PhysicalAdapterCapabilities,
    PhysicalChannelId, PhysicalEventMetadata, PhysicalGatewayEvent, PhysicalHistorySource,
};

fn resolved(key: &str) -> Target {
    Target::Resolved(Key::new(key).unwrap())
}

#[test]
fn distinct_connections_coexist_but_aliases_and_channels_share_a_reservation() {
    let registry = Registry::new(3).unwrap();
    let a = registry
        .claim(resolved("test-resource-a"), "owner A")
        .unwrap();
    let b = registry
        .claim(resolved("test-resource-b"), "owner B")
        .unwrap();
    // Resolver output, not port/channel labels, is the arbitration key. Two
    // channels of one SDK handle must not independently open that handle.
    assert_eq!(
        registry
            .claim(resolved("test-resource-a"), "channel 1 reader")
            .unwrap_err(),
        Error::Conflict { owner: "owner A" }
    );
    drop(a);
    let a2 = registry
        .claim(resolved("test-resource-a"), "replacement A")
        .unwrap();
    assert_eq!(
        registry
            .claim(resolved("test-resource-b"), "reader B")
            .unwrap_err(),
        Error::Conflict { owner: "owner B" }
    );
    drop((a2, b));
    assert!(
        registry
            .claim(Target::ExclusiveFallback, "unresolved")
            .is_ok()
    );
}

#[test]
fn unresolved_identity_is_globally_exclusive_in_both_claim_orders() {
    let registry = Registry::new(3).unwrap();
    let fallback = registry
        .claim(Target::ExclusiveFallback, "uncertain identity")
        .unwrap();
    for target in [Target::ExclusiveFallback, resolved("test-resource-a")] {
        assert_eq!(
            registry.claim(target, "competitor").unwrap_err(),
            Error::Conflict {
                owner: "uncertain identity"
            }
        );
    }
    drop(fallback);
    let a = registry
        .claim(resolved("test-resource-a"), "resolved A")
        .unwrap();
    assert_eq!(
        registry
            .claim(Target::ExclusiveFallback, "unresolved")
            .unwrap_err(),
        Error::Conflict {
            owner: "resolved A"
        }
    );
    assert!(
        registry
            .claim(resolved("test-resource-b"), "resolved B")
            .is_ok()
    );
    drop(a);
    assert!(
        registry
            .claim(Target::ExclusiveFallback, "unresolved")
            .is_ok()
    );
}

#[test]
fn bounds_and_capacity_refusal_preserve_active_owners() {
    for capacity in [0, MAX_CONNECTION_RESERVATIONS + 1] {
        assert_eq!(Registry::new(capacity).unwrap_err(), Error::InvalidCapacity);
    }
    for key in [
        String::new(),
        "  ".into(),
        " leading".into(),
        "trailing ".into(),
        "control\nkey".into(),
        "x".repeat(MAX_CONNECTION_RESOURCE_KEY_BYTES + 1),
    ] {
        assert_eq!(Key::new(key), Err(Error::InvalidResourceKey));
    }
    assert!(Key::new("é".repeat(MAX_CONNECTION_RESOURCE_KEY_BYTES / 2)).is_ok());
    let registry = Registry::new(1).unwrap();
    for owner in ["", "  ", " leading", "control\nowner"] {
        assert_eq!(
            registry.claim(resolved("a"), owner).unwrap_err(),
            Error::InvalidOwner
        );
    }
    let a = registry.claim(resolved("a"), "A").unwrap();
    assert_eq!(
        registry.claim(resolved("b"), "B").unwrap_err(),
        Error::CapacityReached
    );
    assert_eq!(
        registry.claim(resolved("a"), "other").unwrap_err(),
        Error::Conflict { owner: "A" }
    );
    drop(a);
    assert!(registry.claim(resolved("b"), "B").is_ok());
}

#[test]
fn failed_open_and_registry_clone_do_not_release_another_connection() {
    let registry = Registry::new(2).unwrap();
    let clone = registry.clone();
    let a = registry.claim(resolved("a"), "A").unwrap();
    let failed_open = || -> Result<(), &'static str> {
        let _lease = clone.claim(resolved("b"), "failed B opener").unwrap();
        Err("synthetic open failure")
    };
    assert_eq!(failed_open(), Err("synthetic open failure"));
    let b = clone.claim(resolved("b"), "B").unwrap();
    assert_eq!(
        clone.claim(resolved("a"), "other").unwrap_err(),
        Error::Conflict { owner: "A" }
    );
    drop(registry);
    drop(b);
    assert!(clone.claim(resolved("b"), "new B").is_ok());
    assert!(clone.claim(resolved("a"), "other").is_err());
    drop(a);
    assert!(clone.claim(resolved("a"), "new A").is_ok());
}

#[test]
fn concurrent_same_resource_claims_have_exactly_one_owner() {
    let registry = Registry::new(2).unwrap();
    let barrier = Arc::new(Barrier::new(3));
    let handles: Vec<_> = ["worker A", "worker B"]
        .into_iter()
        .map(|owner| {
            let registry = registry.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                registry.claim(resolved("same-resource"), owner)
            })
        })
        .collect();
    barrier.wait();
    // Join results retain the winning lease; it cannot disappear while the
    // competing claim runs. No wall-clock sleep is used as race evidence.
    let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert_eq!(
        results
            .iter()
            .filter(|r| matches!(r, Err(Error::Conflict { .. })))
            .count(),
        1
    );
    assert!(registry.claim(resolved("same-resource"), "third").is_err());
    drop(results);
    assert!(
        registry
            .claim(resolved("same-resource"), "replacement")
            .is_ok()
    );
}

#[test]
fn concurrent_fallback_and_resolved_claim_cannot_both_succeed() {
    let registry = Registry::new(2).unwrap();
    let barrier = Arc::new(Barrier::new(3));
    let handles: Vec<_> = [Target::ExclusiveFallback, resolved("a")]
        .into_iter()
        .map(|target| {
            let registry = registry.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                registry.claim(target, "racing owner")
            })
        })
        .collect();
    barrier.wait();
    let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert_eq!(
        results
            .iter()
            .filter(|r| matches!(r, Err(Error::Conflict { .. })))
            .count(),
        1
    );
    drop(results);
    assert!(
        registry
            .claim(Target::ExclusiveFallback, "replacement")
            .is_ok()
    );
}

#[test]
fn exact_aggregate_capacity_is_admitted_without_eviction() {
    let registry = Registry::new(MAX_CONNECTION_RESERVATIONS).unwrap();
    let leases: Vec<_> = (0..MAX_CONNECTION_RESERVATIONS)
        .map(|i| {
            registry
                .claim(resolved(&format!("test-resource-{i}")), "test owner")
                .unwrap()
        })
        .collect();
    assert_eq!(
        registry
            .claim(resolved("extra"), "extra owner")
            .unwrap_err(),
        Error::CapacityReached
    );
    assert!(matches!(
        registry.claim(resolved("test-resource-0"), "other"),
        Err(Error::Conflict { .. })
    ));
    drop(leases);
    assert!(
        registry
            .claim(Target::ExclusiveFallback, "unresolved")
            .is_ok()
    );
}

fn source(adapter: u64, channel: u16) -> PhysicalHistorySource {
    PhysicalHistorySource::FakeGatewayTest {
        adapter: AdapterId::new(adapter),
        channel: PhysicalChannelId::new(channel),
    }
}

fn capability(adapter: u64, channel: u16) -> PhysicalGatewayEvent {
    let event = development_physical_motor_bench_events()[0].clone();
    let m = event.gateway_metadata().unwrap();
    let metadata = PhysicalEventMetadata::new(
        AdapterId::new(adapter),
        PhysicalChannelId::new(channel),
        m.scope().boot(),
        m.scope().configuration(),
        m.stream_sequence(),
        m.device_timestamp(),
        m.host_received_at(),
    );
    PhysicalGatewayEvent::Capabilities(
        PhysicalAdapterCapabilities::new(metadata, 500_000, true, false).unwrap(),
    )
}

#[test]
fn two_connections_and_multiple_channels_keep_independent_evidence_on_disconnect() {
    let registry = Registry::new(2).unwrap();
    let a = registry.claim(resolved("a"), "connection A").unwrap();
    let _b = registry.claim(resolved("b"), "connection B").unwrap();
    let mut a0 = LivePhysicalFeed::new(source(1, 0), 1).unwrap();
    let mut a1 = LivePhysicalFeed::new(source(1, 1), 1).unwrap();
    let mut b0 = LivePhysicalFeed::new(source(2, 0), 2).unwrap();
    let event_a0 = capability(1, 0);
    let event_a1 = capability(1, 1);
    let event_b = capability(2, 0);
    a0.publish(event_a0.clone()).unwrap();
    a1.publish(event_a1.clone()).unwrap();
    let frozen_a = a0.page(None, 1).unwrap();
    let first_b = b0.publish(event_b.clone()).unwrap();
    let before_b = b0.page(None, 1).unwrap();
    assert_eq!(
        b0.page(Some(frozen_a.next_cursor), 1),
        Err(LivePhysicalFeedError::ForeignCursor)
    );
    assert_eq!(a1.page(None, 1).unwrap().rows[0].event(), &event_a1);
    assert!(
        registry
            .claim(resolved("a"), "second channel reader")
            .is_err()
    );
    let disconnect = PhysicalGatewayEvent::HostGatewayDisconnected(HostGatewayDisconnected::new(
        HostEventMetadata::new(
            event_a0.gateway_metadata().map(|m| m.scope()),
            HostReceiptTimeUs::new(99),
        ),
    ));
    a0.publish(disconnect).unwrap();
    drop(a); // Represents closed test connection A, not actuator-stop proof.
    assert_eq!(b0.page(None, 1).unwrap(), before_b);
    let second_b = b0.publish(event_b.clone()).unwrap();
    let later_b = b0.page(Some(before_b.next_cursor), 1).unwrap();
    assert_eq!(later_b.rows[0].reference(), second_b);
    assert_eq!(later_b.rows[0].event(), &event_b); // Both original clocks unchanged.
    assert_ne!(first_b.feed(), frozen_a.rows[0].reference().feed());
    assert!(a0.page(None, 1).unwrap().omitted.is_some());
    assert!(later_b.omitted.is_none());
    assert!(registry.claim(resolved("b"), "competing B reader").is_err());
}

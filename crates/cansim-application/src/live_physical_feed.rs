//! Passive bounded display feed; never the canonical recording or TX owner.
//! See docs/plans/shared-live-session.md for the staged integration boundary.

use cansim_core::{CanCapturePoint, CanFrameForm, CanIdentifier};
use cansim_physical::{
    PhysicalCanFrameObserved, PhysicalEventScope, PhysicalGatewayEvent, PhysicalHistorySequence,
    PhysicalHistorySource,
};
use std::collections::VecDeque;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

pub const MAX_LIVE_PHYSICAL_FEED_FACTS: usize = 8192;
pub const MAX_LIVE_PHYSICAL_FEED_PAGE: usize = 256;
pub const MAX_LIVE_PHYSICAL_LATEST_MESSAGE_ROWS: usize = 128;
static NEXT_FEED_ID: AtomicU64 = AtomicU64::new(1);

/// Process-local display-session identity; never a gateway boot or saved ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LivePhysicalFeedId(u64);
impl LivePhysicalFeedId {
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Stable within this feed even after cache eviction; not a durable file link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LivePhysicalFeedReference {
    feed: LivePhysicalFeedId,
    sequence: PhysicalHistorySequence,
}
impl LivePhysicalFeedReference {
    #[must_use]
    pub const fn feed(self) -> LivePhysicalFeedId {
        self.feed
    }
    #[must_use]
    pub const fn sequence(self) -> PhysicalHistorySequence {
        self.sequence
    }
}

/// Each caller retains its own progress. A query never consumes engine state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LivePhysicalFeedCursor {
    feed: LivePhysicalFeedId,
    next_sequence: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LivePhysicalFeedRow {
    reference: LivePhysicalFeedReference,
    event: PhysicalGatewayEvent,
}
impl LivePhysicalFeedRow {
    #[must_use]
    pub const fn reference(&self) -> LivePhysicalFeedReference {
        self.reference
    }
    #[must_use]
    pub const fn event(&self) -> &PhysicalGatewayEvent {
        &self.event
    }
}

/// Inclusive locally evicted range for this reader, NOT a physical loss fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LivePhysicalFeedOmission {
    first: LivePhysicalFeedReference,
    last: LivePhysicalFeedReference,
}
impl LivePhysicalFeedOmission {
    #[must_use]
    pub const fn first(self) -> LivePhysicalFeedReference {
        self.first
    }
    #[must_use]
    pub const fn last(self) -> LivePhysicalFeedReference {
        self.last
    }
    #[must_use]
    pub const fn count(self) -> u64 {
        self.last.sequence.value() - self.first.sequence.value() + 1
    }
}

/// Owned bounded projection. Continuation exists even at an empty/live tail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LivePhysicalFeedPage {
    pub source: PhysicalHistorySource,
    pub rows: Vec<LivePhysicalFeedRow>,
    pub next_cursor: LivePhysicalFeedCursor,
    pub omitted: Option<LivePhysicalFeedOmission>,
    pub has_more: bool,
}

/// A CAN observation identity within one feed, never an inferred remote ECU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LivePhysicalLatestMessageKey {
    pub scope: PhysicalEventScope,
    pub capture_point: CanCapturePoint,
    pub identifier: CanIdentifier,
    pub form: CanFrameForm,
}

/// Historical latest observation with a count in the current cache only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LivePhysicalLatestMessage {
    pub key: LivePhysicalLatestMessageKey,
    pub reference: LivePhysicalFeedReference,
    pub retained_observed_count: usize,
    pub latest_observation: PhysicalCanFrameObserved,
}

/// Bounded passive snapshot, not a full-run count or a live-freshness claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LivePhysicalLatestMessages {
    pub feed: LivePhysicalFeedId,
    pub source: PhysicalHistorySource,
    pub rows: Vec<LivePhysicalLatestMessage>,
    pub retained_facts: usize,
    pub retained_observations: usize,
    /// Retained observations whose identities are excluded by the row limit.
    pub excluded_observations: usize,
    /// All locally evicted facts, not just CAN frames and not physical loss.
    pub evicted_facts: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LivePhysicalFeedError {
    InvalidCapacity,
    InvalidPageLimit,
    InvalidLatestMessageLimit,
    ForeignCursor,
    ForeignScope,
    IdentityExhausted,
    SequenceExhausted,
    Poisoned,
}
impl fmt::Display for LivePhysicalFeedError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidCapacity => "live feed cache capacity is outside bounds",
            Self::InvalidPageLimit => "live feed page limit is outside bounds",
            Self::InvalidLatestMessageLimit => "live latest-message row limit is outside bounds",
            Self::ForeignCursor => "live feed cursor belongs to another session",
            Self::ForeignScope => "live feed fact belongs to another adapter/channel",
            Self::IdentityExhausted => "live feed identity exhausted",
            Self::SequenceExhausted => "live feed append sequence exhausted",
            Self::Poisoned => "live feed view lock unavailable",
        })
    }
}
impl std::error::Error for LivePhysicalFeedError {}

/// One selected source's rolling presentation cache. Its publisher is upstream
/// of queries; retaining a row here is neither storage acknowledgement nor TX.
#[derive(Debug)]
pub struct LivePhysicalFeed {
    id: LivePhysicalFeedId,
    source: PhysicalHistorySource,
    capacity: usize,
    rows: VecDeque<LivePhysicalFeedRow>,
    next_sequence: u64,
}
impl LivePhysicalFeed {
    pub fn new(
        source: PhysicalHistorySource,
        capacity: usize,
    ) -> Result<Self, LivePhysicalFeedError> {
        if !(1..=MAX_LIVE_PHYSICAL_FEED_FACTS).contains(&capacity) {
            return Err(LivePhysicalFeedError::InvalidCapacity);
        }
        let identity = allocate_identity(&NEXT_FEED_ID)?;
        Ok(Self {
            id: LivePhysicalFeedId(identity),
            source,
            capacity,
            rows: VecDeque::with_capacity(capacity),
            next_sequence: 1,
        })
    }

    #[must_use]
    pub const fn id(&self) -> LivePhysicalFeedId {
        self.id
    }

    /// Publish supplied typed evidence, without negotiating capabilities,
    /// validating gateway stream continuity or granting authority. The upstream
    /// connection owner remains responsible for those contracts.
    pub fn publish(
        &mut self,
        event: PhysicalGatewayEvent,
    ) -> Result<LivePhysicalFeedReference, LivePhysicalFeedError> {
        let scope = event
            .gateway_metadata()
            .map(|metadata| metadata.scope())
            .or_else(|| {
                event
                    .host_metadata()
                    .and_then(|metadata| metadata.last_known_scope())
            });
        if scope.is_some_and(|scope| {
            scope.adapter() != self.source.adapter() || scope.channel() != self.source.channel()
        }) {
            return Err(LivePhysicalFeedError::ForeignScope);
        }
        // Reserve a representable tail cursor before changing the cache. Even
        // counter exhaustion must not evict the last trustworthy display row.
        let next = self
            .next_sequence
            .checked_add(1)
            .ok_or(LivePhysicalFeedError::SequenceExhausted)?;
        let reference = self.reference(self.next_sequence);
        if self.rows.len() == self.capacity {
            self.rows.pop_front();
        }
        self.rows
            .push_back(LivePhysicalFeedRow { reference, event });
        self.next_sequence = next;
        Ok(reference)
    }

    pub fn page(
        &self,
        cursor: Option<LivePhysicalFeedCursor>,
        limit: usize,
    ) -> Result<LivePhysicalFeedPage, LivePhysicalFeedError> {
        if !(1..=MAX_LIVE_PHYSICAL_FEED_PAGE).contains(&limit) {
            return Err(LivePhysicalFeedError::InvalidPageLimit);
        }
        if cursor.is_some_and(|cursor| cursor.feed != self.id) {
            return Err(LivePhysicalFeedError::ForeignCursor);
        }
        let requested = cursor.map_or(1, |cursor| cursor.next_sequence);
        let oldest = self
            .rows
            .front()
            .map_or(self.next_sequence, |row| row.reference.sequence.value());
        let start = requested.max(oldest);
        let omitted = (requested < oldest).then(|| LivePhysicalFeedOmission {
            first: self.reference(requested),
            last: self.reference(oldest - 1),
        });
        // Scan only the bounded cache; never a run-length journal or disk file.
        let rows: Vec<_> = self
            .rows
            .iter()
            .filter(|row| row.reference.sequence.value() >= start)
            .take(limit)
            .cloned()
            .collect();
        let next_sequence = rows
            .last()
            .map_or(start, |row| row.reference.sequence.value() + 1);
        Ok(LivePhysicalFeedPage {
            source: self.source,
            rows,
            next_cursor: LivePhysicalFeedCursor {
                feed: self.id,
                next_sequence,
            },
            omitted,
            has_more: next_sequence < self.next_sequence,
        })
    }

    /// Groups the entire retained cache, independently of any reader cursor.
    /// Rows are historical observations; this query cannot establish freshness,
    /// source continuity, capability or control authority.
    pub fn latest_messages(
        &self,
        limit: usize,
    ) -> Result<LivePhysicalLatestMessages, LivePhysicalFeedError> {
        if !(1..=MAX_LIVE_PHYSICAL_LATEST_MESSAGE_ROWS).contains(&limit) {
            return Err(LivePhysicalFeedError::InvalidLatestMessageLimit);
        }
        let mut snapshot = LivePhysicalLatestMessages {
            feed: self.id,
            source: self.source,
            rows: Vec::with_capacity(limit),
            retained_facts: self.rows.len(),
            retained_observations: 0,
            excluded_observations: 0,
            evicted_facts: self.next_sequence - 1 - self.rows.len() as u64,
        };
        // Reverse append order selects the newest identities without an
        // unbounded distinct-key set. Earlier occurrences of selected keys
        // still count after the output bound is full; other observations are
        // explicitly excluded, not mistaken for omitted unique identities.
        for row in self.rows.iter().rev() {
            let PhysicalGatewayEvent::CanFrameObserved(observed) = row.event() else {
                continue;
            };
            snapshot.retained_observations += 1;
            let key = LivePhysicalLatestMessageKey {
                scope: observed.metadata().scope(),
                capture_point: observed.capture_point(),
                identifier: observed.frame().identifier(),
                form: observed.frame().form(),
            };
            if let Some(existing) = snapshot.rows.iter_mut().find(|value| value.key == key) {
                existing.retained_observed_count += 1;
            } else if snapshot.rows.len() < limit {
                snapshot.rows.push(LivePhysicalLatestMessage {
                    key,
                    reference: row.reference(),
                    retained_observed_count: 1,
                    latest_observation: observed.clone(),
                });
            } else {
                snapshot.excluded_observations += 1;
            }
        }
        Ok(snapshot)
    }

    fn reference(&self, sequence: u64) -> LivePhysicalFeedReference {
        LivePhysicalFeedReference {
            feed: self.id,
            sequence: PhysicalHistorySequence::from_recorded(sequence)
                .expect("live feed sequence and cursors are one-based"),
        }
    }
}

fn allocate_identity(next: &AtomicU64) -> Result<u64, LivePhysicalFeedError> {
    // Unlike fetch_add, exhaustion never wraps and reuses an old session ID.
    next.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
        value.checked_add(1)
    })
    .map_err(|_| LivePhysicalFeedError::IdentityExhausted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::development_physical_motor_bench_events;
    use cansim_core::AdapterId;
    use cansim_physical::PhysicalChannelId;

    #[test]
    fn identity_exhaustion_never_wraps_or_reuses_a_session() {
        let counter = AtomicU64::new(u64::MAX - 1);
        assert_eq!(allocate_identity(&counter), Ok(u64::MAX - 1));
        assert_eq!(
            allocate_identity(&counter),
            Err(LivePhysicalFeedError::IdentityExhausted)
        );
        assert_eq!(
            allocate_identity(&counter),
            Err(LivePhysicalFeedError::IdentityExhausted)
        );
        assert_eq!(counter.load(Ordering::Relaxed), u64::MAX);
    }

    #[test]
    fn append_exhaustion_preserves_the_final_row_and_reusable_tail() {
        let mut feed = LivePhysicalFeed::new(
            PhysicalHistorySource::FakeGatewayTest {
                adapter: AdapterId::new(1),
                channel: PhysicalChannelId::new(0),
            },
            1,
        )
        .unwrap();
        // Set only the private counter to exercise the final representable
        // append without billions of events; no public restoration bypass.
        feed.next_sequence = u64::MAX - 1;
        let event = development_physical_motor_bench_events()[0].clone();
        let last = feed.publish(event.clone()).unwrap();
        assert_eq!(last.sequence.value(), u64::MAX - 1);
        let before = feed.page(None, 1).unwrap();
        assert_eq!(before.next_cursor.next_sequence, u64::MAX);
        assert!(
            feed.page(Some(before.next_cursor), 1)
                .unwrap()
                .rows
                .is_empty()
        );
        assert_eq!(
            feed.publish(event),
            Err(LivePhysicalFeedError::SequenceExhausted)
        );
        assert_eq!(feed.page(None, 1).unwrap(), before);
    }
}

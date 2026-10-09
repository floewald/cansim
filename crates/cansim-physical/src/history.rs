//! Source-aware immutable physical-history values shared by application and storage.
//!
//! These values deliberately describe already accepted adapter evidence. They
//! do not open a device, capture live traffic, or grant transmission.

use cansim_core::AdapterId;

use crate::{PhysicalChannelId, PhysicalGatewayEvent};

/// The test-only source available to the first physical-history tracer.
///
/// Keeping this discriminator beside the physical fact contract prevents a
/// storage adapter from turning deterministic fake input into HIL evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalHistorySource {
    /// Typed facts came from the deterministic test-only `FakeGateway`.
    FakeGatewayTest {
        /// Selected adapter namespace.
        adapter: AdapterId,
        /// Selected channel within that adapter.
        channel: PhysicalChannelId,
    },
    /// Typed facts came from the receive-only Cansim ESP32 gateway protocol.
    LiveEsp32Gateway {
        /// Selected adapter namespace.
        adapter: AdapterId,
        /// Selected channel within that adapter.
        channel: PhysicalChannelId,
    },
}

impl PhysicalHistorySource {
    /// Returns the selected adapter.
    #[must_use]
    pub const fn adapter(self) -> AdapterId {
        match self {
            Self::FakeGatewayTest { adapter, .. } | Self::LiveEsp32Gateway { adapter, .. } => {
                adapter
            }
        }
    }

    /// Returns the selected physical channel.
    #[must_use]
    pub const fn channel(self) -> PhysicalChannelId {
        match self {
            Self::FakeGatewayTest { channel, .. } | Self::LiveEsp32Gateway { channel, .. } => {
                channel
            }
        }
    }
}

/// One-based application append order for retained physical evidence.
///
/// It is deliberately distinct from gateway stream sequence and either clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PhysicalHistorySequence(u64);

impl PhysicalHistorySequence {
    /// Reconstructs a nonzero append sequence from validated historical data.
    #[must_use]
    pub const fn from_recorded(value: u64) -> Option<Self> {
        if value == 0 { None } else { Some(Self(value)) }
    }

    /// Returns the one-based append order.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// One immutable physical fact retained in application append order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalHistoryFact {
    append_sequence: PhysicalHistorySequence,
    event: PhysicalGatewayEvent,
}

/// Immutable bounded prefix exported from a physical-history inspection.
///
/// `history_exhausted` records source retention, not artifact finalization and
/// not a claim that an electrical bus was captured completely.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalHistorySnapshot {
    source: PhysicalHistorySource,
    facts: Vec<PhysicalHistoryFact>,
    history_exhausted: bool,
}

impl PhysicalHistorySnapshot {
    /// Creates a bounded immutable snapshot from already accepted facts.
    #[must_use]
    pub fn new(
        source: PhysicalHistorySource,
        facts: Vec<PhysicalHistoryFact>,
        history_exhausted: bool,
    ) -> Self {
        Self {
            source,
            facts,
            history_exhausted,
        }
    }

    /// Returns the explicit origin label.
    #[must_use]
    pub const fn source(&self) -> PhysicalHistorySource {
        self.source
    }

    /// Returns facts in local append order.
    #[must_use]
    pub fn facts(&self) -> &[PhysicalHistoryFact] {
        &self.facts
    }

    /// Reports that the source refused later facts after this retained prefix.
    #[must_use]
    pub const fn history_exhausted(&self) -> bool {
        self.history_exhausted
    }
}

impl PhysicalHistoryFact {
    /// Creates one fact only from a validated nonzero append sequence.
    #[must_use]
    pub const fn new(
        append_sequence: PhysicalHistorySequence,
        event: PhysicalGatewayEvent,
    ) -> Self {
        Self {
            append_sequence,
            event,
        }
    }

    /// Returns application append order, not a gateway stream sequence.
    #[must_use]
    pub const fn append_sequence(&self) -> PhysicalHistorySequence {
        self.append_sequence
    }

    /// Returns the raw typed gateway/host fact unchanged.
    #[must_use]
    pub const fn event(&self) -> &PhysicalGatewayEvent {
        &self.event
    }
}

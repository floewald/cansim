//! Bounded, read-only inspection of already-typed physical gateway facts.
//!
//! This deliberately does not share the virtual recording model. A physical
//! gateway fact can carry a gateway clock, a host clock, a stream sequence, or
//! be created wholly by the host. The application keeps that evidence intact
//! and projects only exact `motor-target-v1` status observations for the fixed
//! H1 demo.

use std::error::Error;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

use cansim_core::{AdapterId, CanFrameForm};
use cansim_motor_target_v1::decode_motor_status;
use cansim_physical::{
    DeviceTimestamp, PhysicalChannelId, PhysicalEventMetadata, PhysicalEventScope,
    PhysicalGatewayEvent, PhysicalHistoryFact, PhysicalHistorySequence, PhysicalHistorySnapshot,
};

/// Largest bounded physical-history page returned by this application service.
pub const MAX_PHYSICAL_HISTORY_PAGE_FACTS: usize = 256;

static NEXT_PHYSICAL_SESSION_SCOPE: AtomicU64 = AtomicU64::new(1);

/// The only source kind available to the H1.2a in-memory inspection.
/// There is deliberately no hardware-labelled constructor in this slice.
pub use cansim_physical::PhysicalHistorySource as PhysicalSessionSource;

/// Opaque, session-scoped cursor for a bounded immutable history page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalSessionCursor {
    scope: u64,
    next_append_sequence: u64,
}

/// One immutable, source-aware page of raw physical facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalHistoryPage {
    source: PhysicalSessionSource,
    facts: Vec<PhysicalHistoryFact>,
    next_cursor: Option<PhysicalSessionCursor>,
    has_more: bool,
    history_exhausted: bool,
}

impl PhysicalHistoryPage {
    /// Returns the source label that must remain visible to a presentation.
    #[must_use]
    pub const fn source(&self) -> PhysicalSessionSource {
        self.source
    }

    /// Returns preserved raw physical facts in application append order.
    #[must_use]
    pub fn facts(&self) -> &[PhysicalHistoryFact] {
        &self.facts
    }

    /// Returns the opaque continuation cursor when a later page exists.
    #[must_use]
    pub const fn next_cursor(&self) -> Option<PhysicalSessionCursor> {
        self.next_cursor
    }

    /// Reports whether retained facts remain after this page.
    #[must_use]
    pub const fn has_more(&self) -> bool {
        self.has_more
    }

    /// Reports that append capacity was exhausted and later facts were refused.
    #[must_use]
    pub const fn history_exhausted(&self) -> bool {
        self.history_exhausted
    }
}

/// Current motor values derived only from one exact observed fixture status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorTargetActualValues {
    actual_position_ticks: u16,
    target_position_ticks: u16,
}

impl MotorTargetActualValues {
    /// Returns the exact status's reported actual position.
    #[must_use]
    pub const fn actual_position_ticks(self) -> u16 {
        self.actual_position_ticks
    }

    /// Returns the exact status's reported target position.
    #[must_use]
    pub const fn target_position_ticks(self) -> u16 {
        self.target_position_ticks
    }
}

/// One chart-ready fixture projection retaining its raw evidence reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorTargetActualSample {
    raw_event: PhysicalHistorySequence,
    segment: u64,
    values: MotorTargetActualValues,
    metadata: PhysicalEventMetadata,
}

impl MotorTargetActualSample {
    /// Returns the raw history fact that was decoded; the raw fact remains
    /// available through a page and is never replaced by this projection.
    #[must_use]
    pub const fn raw_event(&self) -> PhysicalHistorySequence {
        self.raw_event
    }

    /// Returns the continuity segment. A chart must not join distinct values.
    #[must_use]
    pub const fn segment(&self) -> u64 {
        self.segment
    }

    /// Returns the projected target and actual values.
    #[must_use]
    pub const fn values(&self) -> MotorTargetActualValues {
        self.values
    }

    /// Returns the reported actual position.
    #[must_use]
    pub const fn actual_position_ticks(&self) -> u16 {
        self.values.actual_position_ticks()
    }

    /// Returns the reported target position.
    #[must_use]
    pub const fn target_position_ticks(&self) -> u16 {
        self.values.target_position_ticks()
    }

    /// Returns the device timestamp together with its capture provenance.
    #[must_use]
    pub const fn device_timestamp(&self) -> DeviceTimestamp {
        self.metadata.device_timestamp()
    }

    /// Returns host receipt time in its explicitly separate host-local domain.
    #[must_use]
    pub const fn host_received_at(&self) -> cansim_physical::HostReceiptTimeUs {
        self.metadata.host_received_at()
    }

    /// Returns the original physical scope for this sample.
    #[must_use]
    pub const fn scope(&self) -> PhysicalEventScope {
        self.metadata.scope()
    }
}

/// Failure while appending or paging the fixed physical inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalSessionError {
    /// A bounded history needs a positive retention capacity.
    ZeroCapacity,
    /// The source scope allocator exhausted its opaque in-process identity.
    ScopeExhausted,
    /// A gateway fact belongs to another selected adapter/channel.
    ForeignGatewayScope { scope: PhysicalEventScope },
    /// A host fact's known scope belongs to another selected adapter/channel.
    ForeignHostScope { scope: PhysicalEventScope },
    /// The caller supplied a cursor returned by another inspection.
    ForeignCursor,
    /// The caller requested no rows or more than the bounded maximum.
    InvalidPageLimit,
    /// The fixed prefix is full; the source is not paused or overwritten.
    HistoryCapacityExhausted,
    /// A historical snapshot did not have contiguous one-based append order.
    InvalidHistorySequence,
}

impl fmt::Display for PhysicalSessionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => write!(formatter, "physical history capacity must be positive"),
            Self::ScopeExhausted => write!(formatter, "physical inspection scope exhausted"),
            Self::ForeignGatewayScope { .. } => {
                write!(formatter, "gateway fact belongs to another adapter/channel")
            }
            Self::ForeignHostScope { .. } => {
                write!(formatter, "host fact belongs to another adapter/channel")
            }
            Self::ForeignCursor => write!(
                formatter,
                "physical history cursor belongs to another session"
            ),
            Self::InvalidPageLimit => {
                write!(formatter, "physical history page limit is outside bounds")
            }
            Self::HistoryCapacityExhausted => {
                write!(formatter, "physical history capacity is exhausted")
            }
            Self::InvalidHistorySequence => {
                write!(
                    formatter,
                    "physical history append sequence is not contiguous"
                )
            }
        }
    }
}

impl Error for PhysicalSessionError {}

/// Read-only source-aware physical history and fixed motor projection.
///
/// It accepts only already typed facts; it deliberately exposes neither serial
/// nor arm/send capabilities. The selected adapter/channel is stable for the
/// session while boot/configuration transitions are recorded as discontinuous
/// evidence inside that selected source.
#[derive(Debug)]
pub struct PhysicalSessionInspection {
    source: PhysicalSessionSource,
    selected_adapter: AdapterId,
    selected_channel: PhysicalChannelId,
    cursor_scope: u64,
    capacity: usize,
    facts: Vec<PhysicalHistoryFact>,
    history_exhausted: bool,
    current_values: Option<MotorTargetActualValues>,
    samples: Vec<MotorTargetActualSample>,
    current_segment: u64,
    last_gateway_scope: Option<PhysicalEventScope>,
}

impl PhysicalSessionInspection {
    /// Creates the H1.2a test-only inspection source.
    pub fn fake_gateway(
        selected_adapter: AdapterId,
        selected_channel: PhysicalChannelId,
        capacity: usize,
    ) -> Result<Self, PhysicalSessionError> {
        Self::with_source(
            PhysicalSessionSource::FakeGatewayTest {
                adapter: selected_adapter,
                channel: selected_channel,
            },
            selected_adapter,
            selected_channel,
            capacity,
        )
    }

    /// Creates a receive-only history for evidence already validated from the
    /// selected ESP32 gateway. This constructor opens no serial port and grants
    /// no physical transmission authority.
    pub fn live_esp32_gateway(
        selected_adapter: AdapterId,
        selected_channel: PhysicalChannelId,
        capacity: usize,
    ) -> Result<Self, PhysicalSessionError> {
        Self::with_source(
            PhysicalSessionSource::LiveEsp32Gateway {
                adapter: selected_adapter,
                channel: selected_channel,
            },
            selected_adapter,
            selected_channel,
            capacity,
        )
    }

    fn with_source(
        source: PhysicalSessionSource,
        selected_adapter: AdapterId,
        selected_channel: PhysicalChannelId,
        capacity: usize,
    ) -> Result<Self, PhysicalSessionError> {
        if capacity == 0 {
            return Err(PhysicalSessionError::ZeroCapacity);
        }
        let cursor_scope = NEXT_PHYSICAL_SESSION_SCOPE.fetch_add(1, Ordering::Relaxed);
        if cursor_scope == 0 {
            return Err(PhysicalSessionError::ScopeExhausted);
        }
        Ok(Self {
            source,
            selected_adapter,
            selected_channel,
            cursor_scope,
            capacity,
            facts: Vec::with_capacity(capacity),
            history_exhausted: false,
            current_values: None,
            samples: Vec::new(),
            current_segment: 0,
            last_gateway_scope: None,
        })
    }

    /// Returns the explicit evidence source label.
    #[must_use]
    pub const fn source(&self) -> PhysicalSessionSource {
        self.source
    }

    /// Appends one already typed fact or refuses it after the retained prefix
    /// has reached capacity. Foreign scoped facts are rejected before either
    /// history or projections mutate.
    pub fn ingest(
        &mut self,
        event: PhysicalGatewayEvent,
    ) -> Result<PhysicalHistorySequence, PhysicalSessionError> {
        self.validate_scope(&event)?;
        if self.history_exhausted || self.facts.len() >= self.capacity {
            self.history_exhausted = true;
            self.clear_continuity();
            return Err(PhysicalSessionError::HistoryCapacityExhausted);
        }

        let gateway_scope = event.gateway_metadata().map(PhysicalEventMetadata::scope);
        let scope_transition =
            gateway_scope
                .zip(self.last_gateway_scope)
                .is_some_and(|(next, previous)| {
                    next.boot() != previous.boot()
                        || next.configuration() != previous.configuration()
                });
        let discontinuity = scope_transition || event_is_explicit_discontinuity(&event);
        if discontinuity {
            self.clear_continuity();
        }

        let append_sequence = PhysicalHistorySequence::from_recorded(
            u64::try_from(self.facts.len()).expect("a Vec length fits in u64") + 1,
        )
        .expect("new physical history sequence is nonzero");
        let projection = project_motor_status(&event, append_sequence, self.current_segment);
        self.facts
            .push(PhysicalHistoryFact::new(append_sequence, event));
        if let Some(scope) = gateway_scope {
            self.last_gateway_scope = Some(scope);
        }
        if let Some(sample) = projection {
            self.current_values = Some(sample.values());
            self.samples.push(sample);
        }
        Ok(append_sequence)
    }

    /// Reads retained raw evidence without mutating capture or projection state.
    pub fn page(
        &self,
        cursor: Option<PhysicalSessionCursor>,
        limit: usize,
    ) -> Result<PhysicalHistoryPage, PhysicalSessionError> {
        if !(1..=MAX_PHYSICAL_HISTORY_PAGE_FACTS).contains(&limit) {
            return Err(PhysicalSessionError::InvalidPageLimit);
        }
        let first_sequence = match cursor {
            None => 1,
            Some(cursor) if cursor.scope == self.cursor_scope => cursor.next_append_sequence,
            Some(_) => return Err(PhysicalSessionError::ForeignCursor),
        };
        let start = usize::try_from(first_sequence.saturating_sub(1))
            .expect("retained Vec length fits in usize");
        let end = start.saturating_add(limit).min(self.facts.len());
        let facts = self.facts.get(start..end).unwrap_or(&[]).to_vec();
        let has_more = end < self.facts.len();
        let next_cursor = has_more.then_some(PhysicalSessionCursor {
            scope: self.cursor_scope,
            next_append_sequence: u64::try_from(end).expect("retained Vec length fits in u64") + 1,
        });
        Ok(PhysicalHistoryPage {
            source: self.source,
            facts,
            next_cursor,
            has_more,
            history_exhausted: self.history_exhausted,
        })
    }

    /// Returns the last exact fixture status unless a discontinuity cleared it.
    #[must_use]
    pub const fn current_values(&self) -> Option<MotorTargetActualValues> {
        self.current_values
    }

    /// Returns fixture projection samples in append order and explicit segments.
    #[must_use]
    pub fn samples(&self) -> &[MotorTargetActualSample] {
        &self.samples
    }

    /// Returns whether this bounded view refused a later event.
    #[must_use]
    pub const fn history_exhausted(&self) -> bool {
        self.history_exhausted
    }

    /// Exports the currently accepted bounded prefix without opening a device
    /// or changing capture state. Its source label is preserved unchanged.
    #[must_use]
    pub fn snapshot(&self) -> PhysicalHistorySnapshot {
        PhysicalHistorySnapshot::new(self.source, self.facts.clone(), self.history_exhausted)
    }

    /// Rebuilds the read-only fixture projection from one validated immutable
    /// physical-history snapshot. It never starts live capture.
    pub fn from_snapshot(snapshot: PhysicalHistorySnapshot) -> Result<Self, PhysicalSessionError> {
        let source = snapshot.source();
        let mut inspection = Self::with_source(
            source,
            source.adapter(),
            source.channel(),
            snapshot.facts().len().max(1),
        )?;
        for (offset, fact) in snapshot.facts().iter().enumerate() {
            let expected = u64::try_from(offset).expect("offset fits in u64") + 1;
            if fact.append_sequence().value() != expected {
                return Err(PhysicalSessionError::InvalidHistorySequence);
            }
            inspection.ingest(fact.event().clone())?;
        }
        if snapshot.history_exhausted() {
            inspection.history_exhausted = true;
            inspection.clear_continuity();
        }
        Ok(inspection)
    }

    fn validate_scope(&self, event: &PhysicalGatewayEvent) -> Result<(), PhysicalSessionError> {
        if let Some(metadata) = event.gateway_metadata() {
            let scope = metadata.scope();
            if !self.matches_selected_source(scope) {
                return Err(PhysicalSessionError::ForeignGatewayScope { scope });
            }
        }
        if let Some(metadata) = event.host_metadata()
            && let Some(scope) = metadata.last_known_scope()
            && !self.matches_selected_source(scope)
        {
            return Err(PhysicalSessionError::ForeignHostScope { scope });
        }
        Ok(())
    }

    fn matches_selected_source(&self, scope: PhysicalEventScope) -> bool {
        scope.adapter() == self.selected_adapter && scope.channel() == self.selected_channel
    }

    fn clear_continuity(&mut self) {
        self.current_values = None;
        self.current_segment = self.current_segment.saturating_add(1);
    }
}

fn event_is_explicit_discontinuity(event: &PhysicalGatewayEvent) -> bool {
    matches!(
        event,
        PhysicalGatewayEvent::DataLoss(_)
            | PhysicalGatewayEvent::HostDataLoss(_)
            | PhysicalGatewayEvent::HostGatewayDisconnected(_)
    )
}

fn project_motor_status(
    event: &PhysicalGatewayEvent,
    raw_event: PhysicalHistorySequence,
    segment: u64,
) -> Option<MotorTargetActualSample> {
    let PhysicalGatewayEvent::CanFrameObserved(observed) = event else {
        return None;
    };
    // `decode_motor_status` checks the complete identity: standard identifier,
    // Classic data form, exact payload length, range, flags, rate, and reserved
    // byte. Near misses stay only in raw history.
    if observed.frame().form() != CanFrameForm::ClassicData {
        return None;
    }
    let status = decode_motor_status(observed.frame()).ok()?;
    Some(MotorTargetActualSample {
        raw_event,
        segment,
        values: MotorTargetActualValues {
            actual_position_ticks: status.actual_position_ticks(),
            target_position_ticks: status.target_position_ticks(),
        },
        metadata: observed.metadata(),
    })
}

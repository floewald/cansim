//! Typed, append-only facts for the first virtual CAN transport slice.
//!
//! This is intentionally an in-memory journal, not a recording format or a
//! replay implementation. The journal gives raw virtual transport facts stable
//! sequence numbers and virtual timestamps without placing that metadata in
//! [`crate::CanFrame`].

use std::error::Error;
use std::fmt;
use std::sync::Arc;

use crate::{CanFrame, CanFrameForm, VirtualInstant};

/// An opaque identifier for one selected CAN endpoint in a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CanEndpointId(u64);

impl CanEndpointId {
    /// Creates an endpoint identifier in its owning session's namespace.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the value only for display, logging, or stable fixture setup.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// An opaque identity for one simulated actor in a virtual session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VirtualActorId(u64);

impl VirtualActorId {
    /// Creates a virtual actor identifier in its owning session's namespace.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the value only for display, logging, or stable fixture setup.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// An opaque identifier for a future adapter in a session.
///
/// The initial virtual slice never fabricates an adapter observation. This type
/// reserves a typed provenance seam for later adapter work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AdapterId(u64);

impl AdapterId {
    /// Creates an adapter identifier in its owning session's namespace.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the value only for display, logging, or stable fixture setup.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// A unique attempted logical transmission within one session journal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CanTxId(u64);

impl CanTxId {
    /// Creates a transmission identifier in its owning session's namespace.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the value only for display or stable fixture assertions.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// The append order of a canonical journal fact.
///
/// This sequence is distinct from both a transmission identifier and virtual
/// time. It does not claim physical-clock ordering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JournalSequence(u64);

impl JournalSequence {
    /// Returns the one-based append sequence number.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// The point at which a CAN frame was observed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CanCapturePoint {
    /// The single logical monitor point of a virtual CAN bus.
    VirtualBusMonitor,
    /// A future physical adapter's bus-side capture point.
    AdapterBusCapture,
    /// A future physical adapter's local transmit echo.
    AdapterLocalTxEcho,
}

/// Source information that an observation can honestly report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CanObservationProvenance {
    /// A virtual fixture can identify its own simulated sender.
    VirtualActor(VirtualActorId),
    /// A physical adapter can identify itself, not normally the remote sender.
    Adapter(AdapterId),
}

/// The source that requested one logical transmission.
///
/// This is distinct from observation provenance: a future physical adapter may
/// observe a bus frame without knowing which remote node sent it, while a local
/// application can still record that it requested a transmission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CanTransmitOrigin {
    /// A simulated fixture actor requested the transmission.
    VirtualActor(VirtualActorId),
    /// The local application requested the transmission.
    ///
    /// Per-user and automation identities are a later audit/safety decision.
    LocalApplication,
}

/// A request to transmit one immutable raw CAN frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanTransmitIntent {
    tx_id: CanTxId,
    endpoint: CanEndpointId,
    origin: CanTransmitOrigin,
    frame: CanFrame,
}

impl CanTransmitIntent {
    /// Creates a virtual transmit intent.
    #[must_use]
    pub fn new(
        tx_id: CanTxId,
        endpoint: CanEndpointId,
        origin: CanTransmitOrigin,
        frame: CanFrame,
    ) -> Self {
        Self {
            tx_id,
            endpoint,
            origin,
            frame,
        }
    }

    /// Returns the logical transmission correlation identifier.
    #[must_use]
    pub const fn tx_id(&self) -> CanTxId {
        self.tx_id
    }

    /// Returns the endpoint selected for the request.
    #[must_use]
    pub const fn endpoint(&self) -> CanEndpointId {
        self.endpoint
    }

    /// Returns the source that requested the transmission.
    #[must_use]
    pub const fn origin(&self) -> CanTransmitOrigin {
        self.origin
    }

    /// Returns the immutable frame requested for transmission.
    #[must_use]
    pub const fn frame(&self) -> &CanFrame {
        &self.frame
    }
}

/// Virtual transport admission of a requested transmission.
///
/// Acceptance means only that the virtual bus admitted the request. It does
/// not mean CAN ACK, remote ECU processing, or plant movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanTxAccepted {
    tx_id: CanTxId,
    endpoint: CanEndpointId,
}

impl CanTxAccepted {
    /// Creates virtual transport acceptance evidence.
    #[must_use]
    pub const fn new(tx_id: CanTxId, endpoint: CanEndpointId) -> Self {
        Self { tx_id, endpoint }
    }

    /// Returns the logical transmission correlation identifier.
    #[must_use]
    pub const fn tx_id(self) -> CanTxId {
        self.tx_id
    }

    /// Returns the selected endpoint.
    #[must_use]
    pub const fn endpoint(self) -> CanEndpointId {
        self.endpoint
    }
}

/// A reason a future transport may reject an attempted transmission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanTxRejectReason {
    /// The selected endpoint does not exist in the session.
    UnknownEndpoint,
    /// The selected endpoint exists but is not available for transmission.
    EndpointUnavailable,
    /// The endpoint does not support the exact canonical frame form.
    UnsupportedFrameForm {
        /// The frame form rejected without conversion or truncation.
        form: CanFrameForm,
    },
}

/// Terminal rejection of a transmit request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanTxRejected {
    tx_id: CanTxId,
    endpoint: CanEndpointId,
    reason: CanTxRejectReason,
}

impl CanTxRejected {
    /// Creates terminal rejection evidence.
    #[must_use]
    pub const fn new(tx_id: CanTxId, endpoint: CanEndpointId, reason: CanTxRejectReason) -> Self {
        Self {
            tx_id,
            endpoint,
            reason,
        }
    }

    /// Returns the logical transmission correlation identifier.
    #[must_use]
    pub const fn tx_id(self) -> CanTxId {
        self.tx_id
    }

    /// Returns the selected endpoint.
    #[must_use]
    pub const fn endpoint(self) -> CanEndpointId {
        self.endpoint
    }

    /// Returns the explicit preflight rejection reason.
    #[must_use]
    pub const fn reason(self) -> CanTxRejectReason {
        self.reason
    }
}

/// The level of completion evidence available for an admitted transmission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanTxCompletionEvidence {
    /// The virtual bus completed its logical receiver-delivery step.
    ///
    /// This is not wire timing, CAN arbitration, physical ACK, ECU semantic
    /// acceptance, or evidence that an actuator moved.
    VirtualBusDelivered,
}

/// Terminal completion of an admitted transmission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanTxCompleted {
    tx_id: CanTxId,
    endpoint: CanEndpointId,
    evidence: CanTxCompletionEvidence,
}

impl CanTxCompleted {
    /// Creates virtual transport completion evidence.
    #[must_use]
    pub const fn new(
        tx_id: CanTxId,
        endpoint: CanEndpointId,
        evidence: CanTxCompletionEvidence,
    ) -> Self {
        Self {
            tx_id,
            endpoint,
            evidence,
        }
    }

    /// Returns the logical transmission correlation identifier.
    #[must_use]
    pub const fn tx_id(self) -> CanTxId {
        self.tx_id
    }

    /// Returns the selected endpoint.
    #[must_use]
    pub const fn endpoint(self) -> CanEndpointId {
        self.endpoint
    }

    /// Returns the exact completion evidence strength.
    #[must_use]
    pub const fn evidence(self) -> CanTxCompletionEvidence {
        self.evidence
    }
}

/// One raw CAN frame observed at an explicit capture point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanFrameObserved {
    endpoint: CanEndpointId,
    frame: CanFrame,
    capture_point: CanCapturePoint,
    provenance: CanObservationProvenance,
    caused_by_tx: Option<CanTxId>,
}

impl CanFrameObserved {
    /// Creates a raw-frame observation with its operational envelope.
    #[must_use]
    pub fn new(
        endpoint: CanEndpointId,
        frame: CanFrame,
        capture_point: CanCapturePoint,
        provenance: CanObservationProvenance,
        caused_by_tx: Option<CanTxId>,
    ) -> Self {
        Self {
            endpoint,
            frame,
            capture_point,
            provenance,
            caused_by_tx,
        }
    }

    /// Returns the endpoint at which the frame was observed.
    #[must_use]
    pub const fn endpoint(&self) -> CanEndpointId {
        self.endpoint
    }

    /// Returns the immutable observed raw frame.
    #[must_use]
    pub const fn frame(&self) -> &CanFrame {
        &self.frame
    }

    /// Returns the exact observation point.
    #[must_use]
    pub const fn capture_point(&self) -> CanCapturePoint {
        self.capture_point
    }

    /// Returns only provenance the capture point can honestly report.
    #[must_use]
    pub const fn provenance(&self) -> CanObservationProvenance {
        self.provenance
    }

    /// Returns the local transmit request that caused this observation, if any.
    #[must_use]
    pub const fn caused_by_tx(&self) -> Option<CanTxId> {
        self.caused_by_tx
    }
}

/// A typed fact in the first CAN journal slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CanJournalPayload {
    /// A logical transmission was requested.
    TransmitIntent(CanTransmitIntent),
    /// The virtual transport admitted a request.
    TransmitAccepted(CanTxAccepted),
    /// A request was terminally rejected before observation or delivery.
    TransmitRejected(CanTxRejected),
    /// A request completed with its explicit evidence strength.
    TransmitCompleted(CanTxCompleted),
    /// A raw CAN frame was observed at a named capture point.
    FrameObserved(CanFrameObserved),
}

/// One immutable fact in append order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanJournalEntry {
    sequence: JournalSequence,
    at: VirtualInstant,
    payload: CanJournalPayload,
}

impl CanJournalEntry {
    /// Fixed per-fact accounting used by T2.1's bounded virtual recorder queue.
    ///
    /// This is intentionally neither a public recording encoding nor an exact
    /// allocator measurement. Variable raw payload bytes are added separately
    /// so Classic and CAN FD entries reserve deterministically.
    pub(crate) const RECORDING_QUEUE_FACT_OVERHEAD_BYTES: usize = 64;

    /// Returns the journal's stable one-based append sequence.
    #[must_use]
    pub const fn sequence(&self) -> JournalSequence {
        self.sequence
    }

    /// Returns the virtual-session time at which the fact occurred.
    #[must_use]
    pub const fn at(&self) -> VirtualInstant {
        self.at
    }

    /// Returns the typed fact without allowing mutation of journal history.
    #[must_use]
    pub const fn payload(&self) -> &CanJournalPayload {
        &self.payload
    }

    pub(crate) fn recording_queue_byte_len(&self) -> usize {
        match &self.payload {
            CanJournalPayload::TransmitIntent(intent) => {
                Self::recording_queue_byte_len_for_frame(intent.frame())
            }
            CanJournalPayload::FrameObserved(observation) => {
                Self::recording_queue_byte_len_for_frame(observation.frame())
            }
            CanJournalPayload::TransmitAccepted(_)
            | CanJournalPayload::TransmitRejected(_)
            | CanJournalPayload::TransmitCompleted(_) => {
                Self::recording_queue_metadata_only_byte_len()
            }
        }
    }

    pub(crate) const fn recording_queue_metadata_only_byte_len() -> usize {
        Self::RECORDING_QUEUE_FACT_OVERHEAD_BYTES
    }

    pub(crate) fn recording_queue_byte_len_for_frame(frame: &CanFrame) -> usize {
        Self::recording_queue_metadata_only_byte_len() + frame.payload().map_or(0, <[u8]>::len)
    }
}

/// An append-only, in-memory journal for a virtual CAN session.
#[derive(Debug)]
pub struct CanJournal {
    entries: Vec<CanJournalEntry>,
    last_sequence: u64,
    source_marker: Arc<()>,
}

impl CanJournal {
    /// Creates an empty journal.
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            last_sequence: 0,
            source_marker: Arc::new(()),
        }
    }

    /// Returns the immutable journal history in append order.
    #[must_use]
    pub fn entries(&self) -> &[CanJournalEntry] {
        &self.entries
    }

    /// Returns the private identity used to bind one recording tap to this
    /// in-memory journal instance.
    pub(crate) fn source_marker(&self) -> &Arc<()> {
        &self.source_marker
    }

    /// Iterates only the raw CAN observations used by the default trace view.
    pub fn frame_observations(&self) -> impl Iterator<Item = &CanFrameObserved> {
        self.entries
            .iter()
            .filter_map(|entry| match entry.payload() {
                CanJournalPayload::FrameObserved(observation) => Some(observation),
                CanJournalPayload::TransmitIntent(_)
                | CanJournalPayload::TransmitAccepted(_)
                | CanJournalPayload::TransmitRejected(_)
                | CanJournalPayload::TransmitCompleted(_) => None,
            })
    }

    pub(crate) fn ensure_capacity_for(&self, count: u64) -> Result<(), CanJournalError> {
        if self.last_sequence.checked_add(count).is_none() {
            return Err(CanJournalError::SequenceExhausted);
        }

        Ok(())
    }

    pub(crate) fn append(
        &mut self,
        at: VirtualInstant,
        payload: CanJournalPayload,
    ) -> Result<JournalSequence, CanJournalError> {
        self.ensure_capacity_for(1)?;
        let next = self
            .last_sequence
            .checked_add(1)
            .expect("journal capacity was checked before appending");
        let sequence = JournalSequence(next);
        self.entries.push(CanJournalEntry {
            sequence,
            at,
            payload,
        });
        self.last_sequence = next;
        Ok(sequence)
    }
}

impl Default for CanJournal {
    fn default() -> Self {
        Self::new()
    }
}

/// Failure to append a canonical journal fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanJournalError {
    /// The journal cannot represent another one-based sequence number.
    SequenceExhausted,
}

impl fmt::Display for CanJournalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SequenceExhausted => write!(formatter, "CAN journal sequence is exhausted"),
        }
    }
}

impl Error for CanJournalError {}

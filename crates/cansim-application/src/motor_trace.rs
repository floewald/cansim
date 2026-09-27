//! Bounded, read-only trace access for the built-in `motor-v1` fixture.
//!
//! This is deliberately an observation-lane probe: it exposes cloned raw CAN
//! observations plus optional fixture-local decoding. It is not a general
//! journal export, recorder, replay engine, subscription API, or fixture
//! registry. Transmit lifecycle and future audit facts remain preserved by the
//! canonical journal but are outside this default trace query.

use std::error::Error;
use std::fmt;

use cansim_core::{CanFrame, CanFrameObserved, CanJournalPayload, JournalSequence, VirtualInstant};
use cansim_motor_v1::{
    MOTOR_COMMAND_ID, MOTOR_STATUS_FD_ID, MotorCommand, MotorCommandFrameDisposition,
    MotorCommandFrameError, MotorScenario, MotorStatus, MotorStatusFrameError,
    decode_motor_command, decode_motor_status,
};

/// Largest page the first virtual motor trace query will return.
///
/// This is an interaction bound for the low-rate tracer, not a recording or
/// throughput guarantee. T4 and D3 must establish later renderer/workload
/// limits from evidence.
pub const MAX_MOTOR_TRACE_PAGE_ROWS: usize = 128;

/// An opaque exclusive cursor into the observation lane of one journal.
///
/// A cursor identifies the last source journal sequence returned to a client.
/// Use a cursor supplied by [`MotorTracePage::next_cursor`] to ask for later
/// observations. It is not a byte/file offset and does not make a persistence
/// or replay promise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorTraceCursor {
    after: Option<JournalSequence>,
}

impl MotorTraceCursor {
    /// Returns the exclusive source sequence, or `None` for the start cursor.
    #[must_use]
    pub const fn sequence(self) -> Option<JournalSequence> {
        self.after
    }
}

/// A bounded read request for the `motor-v1` raw-observation trace lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorTraceQuery {
    cursor: MotorTraceCursor,
    limit: usize,
}

impl MotorTraceQuery {
    /// Creates the first page request with an explicit bounded row limit.
    pub fn first(limit: usize) -> Result<Self, MotorTraceQueryError> {
        Self::with_cursor(MotorTraceCursor { after: None }, limit)
    }

    /// Creates a later page request using a cursor returned by an earlier page.
    pub fn after(cursor: MotorTraceCursor, limit: usize) -> Result<Self, MotorTraceQueryError> {
        Self::with_cursor(cursor, limit)
    }

    fn with_cursor(cursor: MotorTraceCursor, limit: usize) -> Result<Self, MotorTraceQueryError> {
        if limit == 0 || limit > MAX_MOTOR_TRACE_PAGE_ROWS {
            return Err(MotorTraceQueryError::InvalidPageLimit {
                requested: limit,
                maximum: MAX_MOTOR_TRACE_PAGE_ROWS,
            });
        }

        Ok(Self { cursor, limit })
    }
}

/// An explicit rejection for a trace query that cannot preserve its bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorTraceQueryError {
    /// A page request was empty or exceeded this probe's interaction bound.
    InvalidPageLimit {
        /// Requested number of observation rows.
        requested: usize,
        /// Largest allowed number of observation rows.
        maximum: usize,
    },
}

impl fmt::Display for MotorTraceQueryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPageLimit { requested, maximum } => write!(
                formatter,
                "motor trace page limit must be within 1..={maximum}, not {requested}"
            ),
        }
    }
}

impl Error for MotorTraceQueryError {}

/// One immutable response page from the virtual motor observation lane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorTracePage {
    observations: Vec<MotorTraceObservation>,
    next_cursor: MotorTraceCursor,
    journal_head: Option<JournalSequence>,
    has_more: bool,
}

impl MotorTracePage {
    /// Returns raw frame observations in source journal-sequence order.
    #[must_use]
    pub fn observations(&self) -> &[MotorTraceObservation] {
        &self.observations
    }

    /// Returns the exclusive cursor for the next observation page.
    #[must_use]
    pub const fn next_cursor(&self) -> MotorTraceCursor {
        self.next_cursor
    }

    /// Returns the all-event journal head observed by this read.
    ///
    /// The head may be later than the final returned observation because the
    /// canonical journal also contains lifecycle facts outside this trace lane.
    #[must_use]
    pub const fn journal_head(&self) -> Option<JournalSequence> {
        self.journal_head
    }

    /// Returns whether another raw observation existed after this page at the
    /// time of the read.
    #[must_use]
    pub const fn has_more(&self) -> bool {
        self.has_more
    }
}

/// One raw CAN observation and optional `motor-v1` fixture interpretation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorTraceObservation {
    sequence: JournalSequence,
    at: VirtualInstant,
    observation: CanFrameObserved,
    decode: MotorV1TraceDecode,
}

impl MotorTraceObservation {
    /// Returns the stable source journal sequence of this observation.
    #[must_use]
    pub const fn sequence(&self) -> JournalSequence {
        self.sequence
    }

    /// Returns the source virtual timestamp.
    #[must_use]
    pub const fn at(&self) -> VirtualInstant {
        self.at
    }

    /// Returns the full raw observation envelope: endpoint, capture point,
    /// provenance, optional causing transmission, and immutable frame.
    #[must_use]
    pub const fn raw(&self) -> &CanFrameObserved {
        &self.observation
    }

    /// Returns the immutable raw CAN frame observed in this row.
    #[must_use]
    pub const fn frame(&self) -> &CanFrame {
        self.observation.frame()
    }

    /// Returns fixture-local decoding without changing raw evidence.
    #[must_use]
    pub const fn decode(&self) -> MotorV1TraceDecode {
        self.decode
    }
}

/// Fixture-local interpretation of one raw motor-trace observation.
///
/// `Other` and rejected variants intentionally remain successful trace rows:
/// the raw observation remains evidence even when this fixture cannot use it
/// as a motor command or status publication.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorV1TraceDecode {
    /// A valid addressed `MotorCommand` was observed.
    Command(MotorCommand),
    /// An addressed command frame was observed but rejected by the fixture.
    RejectedCommand(MotorCommandFrameError),
    /// A valid `MotorStatusFd` publication was observed.
    Status(MotorStatus),
    /// An addressed status frame was observed but rejected by the fixture.
    RejectedStatus(MotorStatusFrameError),
    /// This observation is unrelated to the synthetic motor fixture.
    Other,
}

/// Reads one bounded, immutable page of raw observations from `scenario`.
///
/// This function is passive: it neither advances virtual time nor changes the
/// scheduler, journal, receiver mailboxes, or motor state. It uses a source
/// journal sequence rather than an offset so a client can continue polling an
/// append-only virtual session without duplicating rows it already consumed.
pub fn query_motor_v1_trace(scenario: &MotorScenario, query: MotorTraceQuery) -> MotorTracePage {
    let entries = scenario.journal().entries();
    let journal_head = entries.last().map(|entry| entry.sequence());
    let mut observations = Vec::with_capacity(query.limit);
    let mut has_more = false;

    for entry in entries {
        if query
            .cursor
            .sequence()
            .is_some_and(|after| entry.sequence() <= after)
        {
            continue;
        }
        let CanJournalPayload::FrameObserved(observation) = entry.payload() else {
            continue;
        };

        if observations.len() == query.limit {
            has_more = true;
            break;
        }
        observations.push(MotorTraceObservation {
            sequence: entry.sequence(),
            at: entry.at(),
            observation: observation.clone(),
            decode: decode_observation(observation),
        });
    }

    let next_cursor = observations
        .last()
        .map(|observation| MotorTraceCursor {
            after: Some(observation.sequence()),
        })
        .unwrap_or(query.cursor);

    MotorTracePage {
        observations,
        next_cursor,
        journal_head,
        has_more,
    }
}

fn decode_observation(observation: &CanFrameObserved) -> MotorV1TraceDecode {
    let identifier = observation.frame().identifier();
    if !identifier.is_standard() {
        return MotorV1TraceDecode::Other;
    }

    match identifier.raw() {
        MOTOR_COMMAND_ID => match decode_motor_command(observation.frame()) {
            MotorCommandFrameDisposition::Accepted(command) => MotorV1TraceDecode::Command(command),
            MotorCommandFrameDisposition::Rejected(error) => {
                MotorV1TraceDecode::RejectedCommand(error)
            }
            MotorCommandFrameDisposition::Ignored => MotorV1TraceDecode::Other,
        },
        MOTOR_STATUS_FD_ID => match decode_motor_status(observation.frame()) {
            Ok(status) => MotorV1TraceDecode::Status(status),
            Err(error) => MotorV1TraceDecode::RejectedStatus(error),
        },
        _ => MotorV1TraceDecode::Other,
    }
}

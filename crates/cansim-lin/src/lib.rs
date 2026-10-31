#![forbid(unsafe_code)]

//! Bounded, standalone, logical LIN 2.2A-inspired tracer.
//!
//! A header represents a break, sync byte 0x55 and protected identifier. The
//! break and sync are logical components, not simulated electrical transitions
//! or wire durations. A response is a separate fact linked to its header. This
//! module provides neither hardware operations nor cross-protocol session coordination.

use cansim_core::VirtualClock;
use cansim_core::VirtualInstant;
use std::{error::Error, fmt};

const SLOT_NANOS: u64 = 10_000_000;
const END_NANOS: u64 = 50_000_000;

/// Signal-frame identifier in the first profile. Diagnostic/reserved IDs are excluded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinIdentifier(u8);
impl LinIdentifier {
    pub fn new(value: u8) -> Result<Self, LinError> {
        if value > 59 {
            return Err(LinError::UnsupportedIdentifier(value));
        }
        Ok(Self(value))
    }
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }
    #[must_use]
    pub fn protected(self) -> ProtectedIdentifier {
        let id = self.0;
        let bit = |i: u8| (id >> i) & 1_u8;
        let p0 = bit(0) ^ bit(1) ^ bit(2) ^ bit(4);
        let p1 = 1 ^ bit(1) ^ bit(3) ^ bit(4) ^ bit(5);
        ProtectedIdentifier(id | (p0 << 6) | (p1 << 7))
    }
}

/// Eight-bit wire PID with validated identifier and parity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtectedIdentifier(u8);
impl ProtectedIdentifier {
    pub fn from_byte(byte: u8) -> Result<Self, LinError> {
        let id = LinIdentifier::new(byte & 0x3f)?;
        if id.protected().0 != byte {
            return Err(LinError::InvalidParity(byte));
        }
        Ok(Self(byte))
    }
    #[must_use]
    pub const fn byte(self) -> u8 {
        self.0
    }
    #[must_use]
    pub const fn identifier(self) -> LinIdentifier {
        LinIdentifier(self.0 & 0x3f)
    }
}

/// LIN 2.x enhanced checksum, including PID and end-around carry.
pub fn enhanced_checksum(pid: ProtectedIdentifier, payload: &[u8]) -> Result<u8, LinError> {
    if !(1..=8).contains(&payload.len()) {
        return Err(LinError::InvalidPayloadLength(payload.len()));
    }
    let mut sum = u16::from(pid.byte());
    for byte in payload {
        sum += u16::from(*byte);
        if sum >= 256 {
            sum -= 255;
        }
    }
    Ok(!(sum as u8))
}

/// Participant within this fixed single-responder virtual fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinParticipant {
    Responder,
}

/// Typed logical evidence, distinct from CAN events and physical wire captures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinFact {
    /// The fixed controller emits a logical break, sync 0x55 and protected ID.
    Header {
        identifier: LinIdentifier,
        protected_id: ProtectedIdentifier,
    },
    /// The designated responder's bytes and enhanced checksum follow a header.
    Response {
        header_sequence: u64,
        responder: LinParticipant,
        payload: Vec<u8>,
        checksum: u8,
    },
}

/// One immutable event in this isolated LIN session's logical timeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinEvent {
    pub sequence: u64,
    pub at: VirtualInstant,
    pub fact: LinFact,
}

/// Clock-free LIN-owned unconditional behavior for the finite five-slot profile.
///
/// A session coordinator supplies the actual due instant and routes only this
/// behavior's own wake-ups. No CAN session, shared journal or wall clock is
/// owned here. Returned sequence numbers are local to this LIN behavior.
#[derive(Debug)]
pub struct LinUnconditionalBehavior {
    identifier: LinIdentifier,
    payload: Vec<u8>,
    checksum: u8,
    dispatched_slots: u8,
}
impl LinUnconditionalBehavior {
    /// Validate one repeating response without scheduling or advancing time.
    pub fn new(identifier: LinIdentifier, payload: &[u8]) -> Result<Self, LinError> {
        let checksum = enhanced_checksum(identifier.protected(), payload)?;
        Ok(Self {
            identifier,
            payload: payload.to_vec(),
            checksum,
            dispatched_slots: 0,
        })
    }

    /// Cansim-owned ID 0x10, payload 4a 55 93 e5, enhanced checksum 0x96.
    #[must_use]
    pub fn bundled_demo() -> Self {
        Self::new(
            LinIdentifier::new(0x10).expect("fixed ID"),
            &[0x4a, 0x55, 0x93, 0xe5],
        )
        .expect("fixed payload")
    }

    /// Next exact profile deadline, or none once all five slots were emitted.
    #[must_use]
    pub fn next_due(&self) -> Option<VirtualInstant> {
        (self.dispatched_slots < 5)
            .then(|| VirtualInstant::from_nanos(u64::from(self.dispatched_slots + 1) * SLOT_NANOS))
    }

    /// Emit one ordered logical header/response pair at the exact next deadline.
    /// Incorrect, repeated, skipped or exhausted deadlines fail before mutation.
    pub fn dispatch_due(&mut self, at: VirtualInstant) -> Result<[LinEvent; 2], LinError> {
        let expected = self.next_due();
        if expected != Some(at) {
            return Err(LinError::UnexpectedSlot {
                expected,
                actual: at,
            });
        }
        let sequence = u64::from(self.dispatched_slots) * 2 + 1;
        let pair = [
            LinEvent {
                sequence,
                at,
                fact: LinFact::Header {
                    identifier: self.identifier,
                    protected_id: self.identifier.protected(),
                },
            },
            LinEvent {
                sequence: sequence + 1,
                at,
                fact: LinFact::Response {
                    header_sequence: sequence,
                    responder: LinParticipant::Responder,
                    payload: self.payload.clone(),
                    checksum: self.checksum,
                },
            },
        ];
        self.dispatched_slots += 1;
        Ok(pair)
    }
}

/// One standalone virtual clock and finite five-slot schedule, not a CAN session.
#[derive(Debug)]
pub struct LinSession {
    clock: VirtualClock,
    behavior: LinUnconditionalBehavior,
    events: Vec<LinEvent>,
}
impl LinSession {
    /// Construct one repeating signal-frame response without starting time.
    pub fn new(identifier: LinIdentifier, payload: &[u8]) -> Result<Self, LinError> {
        Ok(Self {
            clock: VirtualClock::new(),
            behavior: LinUnconditionalBehavior::new(identifier, payload)?,
            events: Vec::new(),
        })
    }
    /// Cansim-owned fixture: ID 0x10, payload 4a 55 93 e5, enhanced checksum 0x96.
    #[must_use]
    pub fn bundled_demo() -> Self {
        Self::new(
            LinIdentifier::new(0x10).expect("fixed ID"),
            &[0x4a, 0x55, 0x93, 0xe5],
        )
        .expect("fixed payload")
    }
    #[must_use]
    pub const fn now(&self) -> VirtualInstant {
        self.clock.now()
    }
    #[must_use]
    pub fn events(&self) -> &[LinEvent] {
        &self.events
    }

    /// Advance one bounded virtual timeline. Each scheduled slot is delivered
    /// in order with a logical, same-instant header and response; no wire time.
    pub fn advance_to(&mut self, target: VirtualInstant) -> Result<(), LinError> {
        if target < self.clock.now() {
            return Err(LinError::BackwardTime);
        }
        if target.as_nanos() > END_NANOS {
            return Err(LinError::TimeLimit);
        }
        while let Some(at) = self.behavior.next_due().filter(|at| *at <= target) {
            self.clock
                .advance_to(at)
                .map_err(|_| LinError::BackwardTime)?;
            self.events.extend(self.behavior.dispatch_due(at)?);
        }
        self.clock
            .advance_to(target)
            .map_err(|_| LinError::BackwardTime)?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinError {
    UnsupportedIdentifier(u8),
    InvalidParity(u8),
    InvalidPayloadLength(usize),
    BackwardTime,
    TimeLimit,
    /// The coordinator routed an incorrect, repeated, skipped or exhausted slot.
    UnexpectedSlot {
        /// Next expected due instant; none means the schedule is complete.
        expected: Option<VirtualInstant>,
        /// The incorrect instant supplied by the coordinator.
        actual: VirtualInstant,
    },
}
impl fmt::Display for LinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedIdentifier(id) => {
                write!(f, "LIN signal-frame ID {id} is outside 0..=59")
            }
            Self::InvalidParity(pid) => {
                write!(f, "LIN protected identifier {pid:#04x} has invalid parity")
            }
            Self::InvalidPayloadLength(len) => {
                write!(f, "LIN response has {len} bytes; expected 1..=8")
            }
            Self::BackwardTime => write!(f, "LIN virtual time cannot move backwards"),
            Self::TimeLimit => write!(f, "LIN virtual run cannot exceed 50 ms"),
            Self::UnexpectedSlot { expected, actual } => write!(
                f,
                "unexpected LIN slot at {} ns; expected {:?}",
                actual.as_nanos(),
                expected.map(VirtualInstant::as_nanos)
            ),
        }
    }
}
impl Error for LinError {}

#![forbid(unsafe_code)]

//! Deterministic, transport-independent CAN domain types for Cansim.

/// Monotonic freshness for explicitly admitted observations.
pub mod freshness;
/// Typed, append-only facts produced by the virtual CAN transport.
pub mod journal;
/// Recording-facing access to complete canonical journal facts.
pub mod recording;
/// A deliberately in-memory, deterministic virtual CAN bus.
pub mod virtual_bus;
/// Discrete time values and a clock controlled by the virtual session.
pub mod virtual_time;

use std::error::Error;
use std::fmt;

pub use journal::{
    AdapterId, CanCapturePoint, CanEndpointId, CanFrameObserved, CanJournal, CanJournalEntry,
    CanJournalError, CanJournalPayload, CanObservationProvenance, CanTransmitIntent,
    CanTransmitOrigin, CanTxAccepted, CanTxCompleted, CanTxCompletionEvidence, CanTxId,
    CanTxRejectReason, CanTxRejected, JournalSequence, RecordedCanJournalFact,
    RecordingBackpressureChanged, RecordingId, RecordingPersistenceGap, RecordingStarted,
    RecordingWriteFailed, RecordingWriteFailure, VirtualActorId,
};
pub use recording::{
    CanJournalFactSink, CanJournalFactSinkAppend, CanJournalFactTap, CanJournalFactTapError,
    CanJournalFactTapStartError, VirtualRecordingCapacity, VirtualRecordingCapacityError,
    VirtualRecordingCoordinator, VirtualRecordingCoordinatorError, VirtualRecordingHealth,
    VirtualRecordingStartError, VirtualRecordingStatus,
};
pub use virtual_bus::{VirtualCanSession, VirtualCanSessionError, VirtualTransmitResult};
pub use virtual_time::{
    ScheduledVirtualWork, VirtualClock, VirtualDuration, VirtualInstant, VirtualPhase,
    VirtualScheduleId, VirtualScheduleStep, VirtualSchedulerError, VirtualTimeError,
};

/// Identifies whether a CAN identifier uses the standard or extended format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CanIdentifierFormat {
    /// An 11-bit CAN identifier.
    Standard,
    /// A 29-bit CAN identifier.
    Extended,
}

/// A validated CAN identifier with an explicit wire format.
///
/// The numeric value alone is not enough to reconstruct the identifier format:
/// a value fitting into 11 bits may still be intentionally sent as extended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CanIdentifier {
    raw: u32,
    format: CanIdentifierFormat,
}

impl CanIdentifier {
    /// Largest legal 11-bit standard identifier.
    pub const MAX_STANDARD: u32 = 0x7ff;
    /// Largest legal 29-bit extended identifier.
    pub const MAX_EXTENDED: u32 = 0x1fff_ffff;

    /// Creates a validated 11-bit standard identifier.
    pub fn standard(raw: u32) -> Result<Self, CanIdentifierError> {
        if raw > Self::MAX_STANDARD {
            return Err(CanIdentifierError::StandardOutOfRange { value: raw });
        }

        Ok(Self {
            raw,
            format: CanIdentifierFormat::Standard,
        })
    }

    /// Creates a validated 29-bit extended identifier.
    pub fn extended(raw: u32) -> Result<Self, CanIdentifierError> {
        if raw > Self::MAX_EXTENDED {
            return Err(CanIdentifierError::ExtendedOutOfRange { value: raw });
        }

        Ok(Self {
            raw,
            format: CanIdentifierFormat::Extended,
        })
    }

    /// Returns the numeric identifier value.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// Returns the identifier's explicit wire format.
    #[must_use]
    pub const fn format(self) -> CanIdentifierFormat {
        self.format
    }

    /// Returns whether this is an 11-bit standard identifier.
    #[must_use]
    pub const fn is_standard(self) -> bool {
        matches!(self.format, CanIdentifierFormat::Standard)
    }

    /// Returns whether this is a 29-bit extended identifier.
    #[must_use]
    pub const fn is_extended(self) -> bool {
        matches!(self.format, CanIdentifierFormat::Extended)
    }
}

/// Failure to create a CAN identifier with the requested format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanIdentifierError {
    /// The value does not fit into an 11-bit standard identifier.
    StandardOutOfRange {
        /// The rejected numeric value.
        value: u32,
    },
    /// The value does not fit into a 29-bit extended identifier.
    ExtendedOutOfRange {
        /// The rejected numeric value.
        value: u32,
    },
}

impl fmt::Display for CanIdentifierError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StandardOutOfRange { value } => {
                write!(
                    formatter,
                    "standard CAN identifier {value:#x} exceeds 11 bits"
                )
            }
            Self::ExtendedOutOfRange { value } => {
                write!(
                    formatter,
                    "extended CAN identifier {value:#x} exceeds 29 bits"
                )
            }
        }
    }
}

impl Error for CanIdentifierError {}

/// A validated Classic CAN data-length code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClassicDlc(u8);

impl ClassicDlc {
    /// Largest legal Classic CAN data-length code.
    pub const MAX: u8 = 8;

    /// Creates a Classic CAN data-length code from its numeric value.
    pub fn new(value: u8) -> Result<Self, ClassicDlcError> {
        if value > Self::MAX {
            return Err(ClassicDlcError::OutOfRange { value });
        }

        Ok(Self(value))
    }

    /// Returns the numeric data-length code.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }
}

/// Failure to create a Classic CAN data-length code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassicDlcError {
    /// The requested DLC is not in the Classic CAN range 0 through 8.
    OutOfRange {
        /// The rejected DLC value.
        value: u8,
    },
}

impl fmt::Display for ClassicDlcError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange { value } => {
                write!(
                    formatter,
                    "Classic CAN DLC {value} is outside the range 0..=8"
                )
            }
        }
    }
}

impl Error for ClassicDlcError {}

/// A legal CAN FD payload length and its corresponding DLC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FdDataLength {
    /// Zero payload bytes, DLC 0.
    Bytes0,
    /// One payload byte, DLC 1.
    Bytes1,
    /// Two payload bytes, DLC 2.
    Bytes2,
    /// Three payload bytes, DLC 3.
    Bytes3,
    /// Four payload bytes, DLC 4.
    Bytes4,
    /// Five payload bytes, DLC 5.
    Bytes5,
    /// Six payload bytes, DLC 6.
    Bytes6,
    /// Seven payload bytes, DLC 7.
    Bytes7,
    /// Eight payload bytes, DLC 8.
    Bytes8,
    /// Twelve payload bytes, DLC 9.
    Bytes12,
    /// Sixteen payload bytes, DLC 10.
    Bytes16,
    /// Twenty payload bytes, DLC 11.
    Bytes20,
    /// Twenty-four payload bytes, DLC 12.
    Bytes24,
    /// Thirty-two payload bytes, DLC 13.
    Bytes32,
    /// Forty-eight payload bytes, DLC 14.
    Bytes48,
    /// Sixty-four payload bytes, DLC 15.
    Bytes64,
}

impl FdDataLength {
    /// Creates the legal FD length corresponding to an exact payload length.
    pub fn from_payload_length(payload_length: usize) -> Result<Self, FdDataLengthError> {
        match payload_length {
            0 => Ok(Self::Bytes0),
            1 => Ok(Self::Bytes1),
            2 => Ok(Self::Bytes2),
            3 => Ok(Self::Bytes3),
            4 => Ok(Self::Bytes4),
            5 => Ok(Self::Bytes5),
            6 => Ok(Self::Bytes6),
            7 => Ok(Self::Bytes7),
            8 => Ok(Self::Bytes8),
            12 => Ok(Self::Bytes12),
            16 => Ok(Self::Bytes16),
            20 => Ok(Self::Bytes20),
            24 => Ok(Self::Bytes24),
            32 => Ok(Self::Bytes32),
            48 => Ok(Self::Bytes48),
            64 => Ok(Self::Bytes64),
            _ => Err(FdDataLengthError::UnsupportedPayloadLength {
                value: payload_length,
            }),
        }
    }

    /// Returns the exact number of payload bytes represented by this length.
    #[must_use]
    pub const fn payload_length(self) -> usize {
        match self {
            Self::Bytes0 => 0,
            Self::Bytes1 => 1,
            Self::Bytes2 => 2,
            Self::Bytes3 => 3,
            Self::Bytes4 => 4,
            Self::Bytes5 => 5,
            Self::Bytes6 => 6,
            Self::Bytes7 => 7,
            Self::Bytes8 => 8,
            Self::Bytes12 => 12,
            Self::Bytes16 => 16,
            Self::Bytes20 => 20,
            Self::Bytes24 => 24,
            Self::Bytes32 => 32,
            Self::Bytes48 => 48,
            Self::Bytes64 => 64,
        }
    }

    /// Returns the CAN FD DLC encoding for this length.
    #[must_use]
    pub const fn dlc(self) -> u8 {
        match self {
            Self::Bytes0 => 0,
            Self::Bytes1 => 1,
            Self::Bytes2 => 2,
            Self::Bytes3 => 3,
            Self::Bytes4 => 4,
            Self::Bytes5 => 5,
            Self::Bytes6 => 6,
            Self::Bytes7 => 7,
            Self::Bytes8 => 8,
            Self::Bytes12 => 9,
            Self::Bytes16 => 10,
            Self::Bytes20 => 11,
            Self::Bytes24 => 12,
            Self::Bytes32 => 13,
            Self::Bytes48 => 14,
            Self::Bytes64 => 15,
        }
    }
}

/// Failure to map a payload length to a legal CAN FD DLC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FdDataLengthError {
    /// The payload length has no CAN FD DLC encoding.
    UnsupportedPayloadLength {
        /// The rejected payload length in bytes.
        value: usize,
    },
}

impl fmt::Display for FdDataLengthError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPayloadLength { value } => write!(
                formatter,
                "CAN FD payload length {value} has no legal DLC encoding"
            ),
        }
    }
}

impl Error for FdDataLengthError {}

/// The error-state indicator carried by a CAN FD frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorStateIndicator {
    /// The sender reported an error-active state.
    ErrorActive,
    /// The sender reported an error-passive state.
    ErrorPassive,
}

/// CAN FD-specific flags reported with an FD data frame.
///
/// This is raw frame evidence. A future physical transmit request must not
/// assume that a host can select the ESI value: a real controller normally
/// derives it from its own error state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CanFdFlags {
    bit_rate_switch: bool,
    error_state_indicator: ErrorStateIndicator,
}

impl CanFdFlags {
    /// Creates FD flags from their reported wire values.
    #[must_use]
    pub const fn new(bit_rate_switch: bool, error_state_indicator: ErrorStateIndicator) -> Self {
        Self {
            bit_rate_switch,
            error_state_indicator,
        }
    }

    /// Returns whether the FD frame uses bit-rate switching.
    #[must_use]
    pub const fn bit_rate_switch(self) -> bool {
        self.bit_rate_switch
    }

    /// Returns the reported CAN FD error-state indicator.
    #[must_use]
    pub const fn error_state_indicator(self) -> ErrorStateIndicator {
        self.error_state_indicator
    }
}

/// The canonical v1, application-usable CAN frame forms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CanFrameForm {
    /// A Classic CAN data frame with 0 through 8 payload bytes.
    ClassicData,
    /// A Classic CAN remote request with a requested DLC and no payload.
    ClassicRemote,
    /// A CAN FD data frame with a legal FD DLC/payload length.
    FdData,
}

/// An immutable, validated v1 CAN frame.
///
/// This value intentionally contains only raw CAN protocol data. A timestamp,
/// direction, endpoint, provenance, and transmit lifecycle belong to a later
/// typed journal observation or lifecycle event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CanFrame {
    /// A validated Classic CAN data frame.
    ClassicData(ClassicDataFrame),
    /// A validated Classic CAN remote frame.
    ClassicRemote(ClassicRemoteFrame),
    /// A validated CAN FD data frame.
    FdData(FdDataFrame),
}

impl CanFrame {
    /// Creates a Classic CAN data frame from 0 through 8 payload bytes.
    pub fn classic_data(identifier: CanIdentifier, payload: &[u8]) -> Result<Self, CanFrameError> {
        ClassicDataFrame::new(identifier, payload).map(Self::ClassicData)
    }

    /// Creates a Classic CAN remote frame with no payload.
    #[must_use]
    pub const fn classic_remote(identifier: CanIdentifier, requested_dlc: ClassicDlc) -> Self {
        Self::ClassicRemote(ClassicRemoteFrame::new(identifier, requested_dlc))
    }

    /// Creates a CAN FD data frame from a payload with a legal FD length.
    pub fn fd_data(
        identifier: CanIdentifier,
        payload: &[u8],
        flags: CanFdFlags,
    ) -> Result<Self, CanFrameError> {
        FdDataFrame::new(identifier, payload, flags).map(Self::FdData)
    }

    /// Returns the frame form.
    #[must_use]
    pub const fn form(&self) -> CanFrameForm {
        match self {
            Self::ClassicData(_) => CanFrameForm::ClassicData,
            Self::ClassicRemote(_) => CanFrameForm::ClassicRemote,
            Self::FdData(_) => CanFrameForm::FdData,
        }
    }

    /// Returns the frame's validated identifier.
    #[must_use]
    pub const fn identifier(&self) -> CanIdentifier {
        match self {
            Self::ClassicData(frame) => frame.identifier(),
            Self::ClassicRemote(frame) => frame.identifier(),
            Self::FdData(frame) => frame.identifier(),
        }
    }

    /// Returns the data payload for data frames, or `None` for a remote frame.
    #[must_use]
    pub fn payload(&self) -> Option<&[u8]> {
        match self {
            Self::ClassicData(frame) => Some(frame.payload()),
            Self::ClassicRemote(_) => None,
            Self::FdData(frame) => Some(frame.payload()),
        }
    }

    /// Returns a remote frame's requested DLC, if this is a remote frame.
    #[must_use]
    pub const fn requested_dlc(&self) -> Option<ClassicDlc> {
        match self {
            Self::ClassicRemote(frame) => Some(frame.requested_dlc()),
            Self::ClassicData(_) | Self::FdData(_) => None,
        }
    }

    /// Returns the frame's data-length code.
    #[must_use]
    pub fn data_length_code(&self) -> u8 {
        match self {
            Self::ClassicData(frame) => frame.data_length_code(),
            Self::ClassicRemote(frame) => frame.data_length_code(),
            Self::FdData(frame) => frame.data_length_code(),
        }
    }

    /// Returns FD-specific flags only for a CAN FD data frame.
    #[must_use]
    pub const fn fd_flags(&self) -> Option<CanFdFlags> {
        match self {
            Self::FdData(frame) => Some(frame.flags()),
            Self::ClassicData(_) | Self::ClassicRemote(_) => None,
        }
    }
}

/// A validated Classic CAN data frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassicDataFrame {
    identifier: CanIdentifier,
    payload: Box<[u8]>,
}

impl ClassicDataFrame {
    /// Creates a Classic CAN data frame from 0 through 8 payload bytes.
    pub fn new(identifier: CanIdentifier, payload: &[u8]) -> Result<Self, CanFrameError> {
        if payload.len() > usize::from(ClassicDlc::MAX) {
            return Err(CanFrameError::ClassicPayloadTooLong {
                actual: payload.len(),
            });
        }

        Ok(Self {
            identifier,
            payload: payload.into(),
        })
    }

    /// Returns the frame's validated identifier.
    #[must_use]
    pub const fn identifier(&self) -> CanIdentifier {
        self.identifier
    }

    /// Returns an immutable view of the copied payload bytes.
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }

    /// Returns the Classic CAN DLC, which equals the payload length.
    #[must_use]
    pub fn data_length_code(&self) -> u8 {
        u8::try_from(self.payload.len()).expect("Classic payload length is validated as at most 8")
    }
}

/// A validated Classic CAN remote frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassicRemoteFrame {
    identifier: CanIdentifier,
    requested_dlc: ClassicDlc,
}

impl ClassicRemoteFrame {
    /// Creates a Classic CAN remote request with no data payload.
    #[must_use]
    pub const fn new(identifier: CanIdentifier, requested_dlc: ClassicDlc) -> Self {
        Self {
            identifier,
            requested_dlc,
        }
    }

    /// Returns the frame's validated identifier.
    #[must_use]
    pub const fn identifier(&self) -> CanIdentifier {
        self.identifier
    }

    /// Returns the DLC requested by the remote frame.
    #[must_use]
    pub const fn requested_dlc(&self) -> ClassicDlc {
        self.requested_dlc
    }

    /// Returns the Classic CAN remote frame's requested DLC value.
    #[must_use]
    pub const fn data_length_code(&self) -> u8 {
        self.requested_dlc.value()
    }
}

/// A validated CAN FD data frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FdDataFrame {
    identifier: CanIdentifier,
    payload: Box<[u8]>,
    data_length: FdDataLength,
    flags: CanFdFlags,
}

impl FdDataFrame {
    /// Creates a CAN FD data frame from a payload with a legal FD length.
    pub fn new(
        identifier: CanIdentifier,
        payload: &[u8],
        flags: CanFdFlags,
    ) -> Result<Self, CanFrameError> {
        let data_length = FdDataLength::from_payload_length(payload.len()).map_err(|_| {
            CanFrameError::InvalidFdPayloadLength {
                actual: payload.len(),
            }
        })?;

        Ok(Self {
            identifier,
            payload: payload.into(),
            data_length,
            flags,
        })
    }

    /// Returns the frame's validated identifier.
    #[must_use]
    pub const fn identifier(&self) -> CanIdentifier {
        self.identifier
    }

    /// Returns an immutable view of the copied payload bytes.
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }

    /// Returns the legal FD payload-length representation.
    #[must_use]
    pub const fn data_length(&self) -> FdDataLength {
        self.data_length
    }

    /// Returns the CAN FD DLC encoding.
    #[must_use]
    pub const fn data_length_code(&self) -> u8 {
        self.data_length.dlc()
    }

    /// Returns the frame's FD-specific flags.
    #[must_use]
    pub const fn flags(&self) -> CanFdFlags {
        self.flags
    }
}

/// Failure to construct a valid canonical v1 CAN frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanFrameError {
    /// A Classic CAN data frame has more than 8 payload bytes.
    ClassicPayloadTooLong {
        /// The rejected payload length in bytes.
        actual: usize,
    },
    /// A CAN FD data frame has a payload length with no legal FD DLC encoding.
    InvalidFdPayloadLength {
        /// The rejected payload length in bytes.
        actual: usize,
    },
}

impl fmt::Display for CanFrameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClassicPayloadTooLong { actual } => write!(
                formatter,
                "Classic CAN payload length {actual} exceeds the maximum of 8 bytes"
            ),
            Self::InvalidFdPayloadLength { actual } => write!(
                formatter,
                "CAN FD payload length {actual} has no legal DLC encoding"
            ),
        }
    }
}

impl Error for CanFrameError {}

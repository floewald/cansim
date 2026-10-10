//! Application capture/analysis over the physical sink; no serial or TX authority.

use crate::{
    MotorTargetActualSample, MotorTargetActualValues, PhysicalHistoryPage,
    PhysicalRecordingAnalysisError, PhysicalSessionCursor, PhysicalSessionInspection,
};
use cansim_physical::recording::{
    PhysicalRecordingContext, PhysicalRecordingCoordinator, PhysicalRecordingError,
    PhysicalRecordingState, PhysicalRecordingStatus,
};
use cansim_physical::{
    PhysicalGatewayEvent, PhysicalHistoryFact, PhysicalHistorySequence, PhysicalHistorySnapshot,
};
use cansim_recording_local::{
    MAX_PHYSICAL_STREAM_FACTS, PhysicalRecordingDisposition, PhysicalStreamRecordingReader,
    PhysicalStreamWriter, PhysicalStreamWriterError,
};
use std::error::Error;
use std::fmt;
use std::path::PathBuf;

/// Application intake state, not electrical bus state or source completeness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalStreamCaptureState {
    Capturing,
    /// Intake is closed; the artifact still has no confirmed clean finish.
    Stopped,
    /// The local writer confirmed structural completion only.
    Finalized,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalStreamCaptureOperation {
    Record,
    Stop,
    Finish,
    Source,
}

/// Stage at which an outer receive source failed, not a CAN wire diagnosis.
/// Detailed transport errors stay with the source owner, outside saved facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalStreamSourceFailure {
    Open,
    Handshake,
    Read,
    /// Worker creation, panic or a violated source resource contract.
    Worker,
}

/// Stable reason for presentation; the returned operation error keeps storage
/// details. Rejection and uncertainty must never be collapsed into success.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalStreamCaptureFailureKind {
    InvalidState,
    PendingFacts,
    ForeignSource,
    NonContiguousSequence { expected: Option<u64>, actual: u64 },
    QueueFull,
    WriterRejected,
    WriterIndeterminate,
    Source(PhysicalStreamSourceFailure),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalStreamCaptureFailure {
    pub operation: PhysicalStreamCaptureOperation,
    pub kind: PhysicalStreamCaptureFailureKind,
}

/// One read-only in-memory snapshot for controls/diagnostics. `state` describes
/// the whole application attempt; coordinator state alone can remain Capturing
/// after non-mutating admission rejection. Neither this health snapshot nor
/// sink acknowledgement proves lossless reception or universal durability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalStreamCaptureHealth {
    pub state: PhysicalStreamCaptureState,
    pub coordinator: PhysicalRecordingStatus,
    /// Bound on persisted facts, not bytes, CAN frames or elapsed time.
    pub fact_limit: usize,
    pub failure: Option<PhysicalStreamCaptureFailure>,
}

/// Synchronous low-rate capture. Each successful `record` has received the
/// local sink's file-sync acknowledgement, not a power-loss guarantee.
pub struct PhysicalStreamCapture {
    coordinator: PhysicalRecordingCoordinator<PhysicalStreamWriter>,
    failure: Option<PhysicalStreamCaptureFailure>,
}
impl PhysicalStreamCapture {
    /// Close a failed input attempt without inventing a raw bus/loss fact or
    /// touching the writer. The outer owner must separately shut down intake.
    /// Closed receipts and earlier writer uncertainty cannot be overwritten.
    pub fn fail_source(
        &mut self,
        reason: PhysicalStreamSourceFailure,
    ) -> Result<(), PhysicalStreamCaptureError> {
        if self.failed() || self.coordinator.status().state != PhysicalRecordingState::Capturing {
            return Err(PhysicalStreamCaptureError::Unavailable);
        }
        self.failure = Some(PhysicalStreamCaptureFailure {
            operation: PhysicalStreamCaptureOperation::Source,
            kind: PhysicalStreamCaptureFailureKind::Source(reason),
        });
        Ok(())
    }
    pub fn create(
        path: impl Into<PathBuf>,
        context: PhysicalRecordingContext,
    ) -> Result<Self, PhysicalStreamCaptureError> {
        let writer = PhysicalStreamWriter::create(path, context)
            .map_err(PhysicalStreamCaptureError::Create)?;
        let coordinator = PhysicalRecordingCoordinator::new(context, 1, writer)
            .expect("constant queue capacity is positive");
        Ok(Self {
            coordinator,
            failure: None,
        })
    }

    pub fn record(
        &mut self,
        event: PhysicalGatewayEvent,
    ) -> Result<(), PhysicalStreamCaptureError> {
        if self.failed() || self.coordinator.status().state != PhysicalRecordingState::Capturing {
            return Err(PhysicalStreamCaptureError::Unavailable);
        }
        let sequence = self
            .coordinator
            .status()
            .admitted_facts
            .checked_add(1)
            .and_then(PhysicalHistorySequence::from_recorded)
            .expect("bounded writer count cannot overflow");
        let fact = PhysicalHistoryFact::new(sequence, event);
        let result = self
            .coordinator
            .accept(&fact)
            .and_then(|()| self.coordinator.pump_one().map(|_| ()));
        if let Err(error) = &result {
            // The domain intentionally leaves invalid-source admission unchanged.
            // At the capture boundary, any refused intake aborts this attempt:
            // ignoring it must never produce a misleading clean manifest.
            self.note_failure(PhysicalStreamCaptureOperation::Record, error);
        }
        result.map_err(PhysicalStreamCaptureError::Operation)
    }

    /// Closes intake without finalizing. Wrong-state calls do not change a
    /// previously closed attempt; no writer operation or hardware action occurs.
    pub fn stop(&mut self) -> Result<(), PhysicalStreamCaptureError> {
        if self.failed() || self.coordinator.status().state != PhysicalRecordingState::Capturing {
            return Err(PhysicalStreamCaptureError::Unavailable);
        }
        let result = self.coordinator.stop();
        if let Err(error) = &result {
            self.note_failure(PhysicalStreamCaptureOperation::Stop, error);
        }
        result.map_err(PhysicalStreamCaptureError::Operation)
    }

    /// Explicit normal completion only; Drop and error cleanup never call this.
    /// Capturing remains supported for existing finite CLI callers. A stopped
    /// attempt can finish too; synchronous `record` already drained its queue.
    pub fn finish(&mut self) -> Result<(), PhysicalStreamCaptureError> {
        let state = self.coordinator.status().state;
        if self.failed()
            || !matches!(
                state,
                PhysicalRecordingState::Capturing | PhysicalRecordingState::Stopping
            )
        {
            return Err(PhysicalStreamCaptureError::Unavailable);
        }
        let stop_result = if state == PhysicalRecordingState::Capturing {
            self.coordinator.stop()
        } else {
            Ok(())
        };
        let result = stop_result.and_then(|()| self.coordinator.finish());
        if let Err(error) = &result {
            self.note_failure(PhysicalStreamCaptureOperation::Finish, error);
        }
        result.map_err(PhysicalStreamCaptureError::Operation)
    }

    #[must_use]
    /// Low-level coordinator view. Use `health` for application lifecycle:
    /// source refusal can abort intake without mutating coordinator state.
    pub fn status(&self) -> PhysicalRecordingStatus {
        self.coordinator.status()
    }
    #[must_use]
    pub const fn failed(&self) -> bool {
        self.failure.is_some()
    }

    #[must_use]
    pub fn health(&self) -> PhysicalStreamCaptureHealth {
        let coordinator = self.coordinator.status();
        let state = if self.failed() {
            PhysicalStreamCaptureState::Failed
        } else {
            match coordinator.state {
                PhysicalRecordingState::Capturing => PhysicalStreamCaptureState::Capturing,
                PhysicalRecordingState::Stopping => PhysicalStreamCaptureState::Stopped,
                PhysicalRecordingState::Complete => PhysicalStreamCaptureState::Finalized,
                PhysicalRecordingState::Failed(_) => PhysicalStreamCaptureState::Failed,
            }
        };
        PhysicalStreamCaptureHealth {
            state,
            coordinator,
            fact_limit: MAX_PHYSICAL_STREAM_FACTS,
            failure: self.failure,
        }
    }

    fn note_failure(
        &mut self,
        operation: PhysicalStreamCaptureOperation,
        error: &PhysicalRecordingError<PhysicalStreamWriterError>,
    ) {
        let kind = match error {
            PhysicalRecordingError::InvalidState => PhysicalStreamCaptureFailureKind::InvalidState,
            PhysicalRecordingError::PendingFacts => PhysicalStreamCaptureFailureKind::PendingFacts,
            PhysicalRecordingError::ForeignSource => {
                PhysicalStreamCaptureFailureKind::ForeignSource
            }
            PhysicalRecordingError::NonContiguousSequence { expected, actual } => {
                PhysicalStreamCaptureFailureKind::NonContiguousSequence {
                    expected: *expected,
                    actual: *actual,
                }
            }
            PhysicalRecordingError::QueueFull => PhysicalStreamCaptureFailureKind::QueueFull,
            PhysicalRecordingError::WriterRejected(_) => {
                PhysicalStreamCaptureFailureKind::WriterRejected
            }
            PhysicalRecordingError::WriterIndeterminate(_) => {
                PhysicalStreamCaptureFailureKind::WriterIndeterminate
            }
        };
        // Keep the original cause even if a caller later attempts cleanup.
        self.failure
            .get_or_insert(PhysicalStreamCaptureFailure { operation, kind });
    }
}

#[derive(Debug)]
pub enum PhysicalStreamCaptureError {
    Create(PhysicalStreamWriterError),
    Operation(PhysicalRecordingError<PhysicalStreamWriterError>),
    Unavailable,
}
impl fmt::Display for PhysicalStreamCaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Create(error) => write!(f, "physical stream creation failed: {error}"),
            Self::Operation(error) => write!(f, "physical stream attempt failed: {error:?}"),
            Self::Unavailable => write!(
                f,
                "physical stream operation is unavailable in the current capture state"
            ),
        }
    }
}
impl Error for PhysicalStreamCaptureError {}

/// Immutable stream-container analysis with the existing exact motor codec.
/// Source-retention completeness is unknown: the container stores no such flag.
/// Page retention describes only this verified in-memory prefix, not the bus.
#[derive(Debug)]
pub struct PhysicalStreamRecordingAnalysis {
    reader: PhysicalStreamRecordingReader,
    inspection: PhysicalSessionInspection,
}
impl PhysicalStreamRecordingAnalysis {
    #[must_use]
    pub fn diagnostics(&self) -> crate::PhysicalRecordingDiagnostics {
        crate::PhysicalRecordingDiagnostics::from_history(
            self.context().recording_id,
            self.context().source,
            self.disposition(),
            self.source_history_exhausted(),
            self.facts(),
        )
    }
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, PhysicalRecordingAnalysisError> {
        let reader = PhysicalStreamRecordingReader::open(path.into())
            .map_err(PhysicalRecordingAnalysisError::Reader)?;
        // `false` here means projection retention did not overflow. It is not
        // exported as the recording source's completeness/retention state.
        let snapshot =
            PhysicalHistorySnapshot::new(reader.context().source, reader.facts().to_vec(), false);
        let inspection = PhysicalSessionInspection::from_snapshot(snapshot)
            .map_err(PhysicalRecordingAnalysisError::Inspection)?;
        Ok(Self { reader, inspection })
    }
    #[must_use]
    pub const fn context(&self) -> PhysicalRecordingContext {
        self.reader.context()
    }
    #[must_use]
    pub const fn disposition(&self) -> PhysicalRecordingDisposition {
        self.reader.disposition()
    }
    /// Recording-source retention metadata is absent in stream-v1. Do not
    /// substitute the page projection's `history_exhausted=false` for this.
    #[must_use]
    pub const fn source_history_exhausted(&self) -> Option<bool> {
        None
    }
    #[must_use]
    pub fn facts(&self) -> &[PhysicalHistoryFact] {
        self.reader.facts()
    }
    #[must_use]
    pub const fn current_values(&self) -> Option<MotorTargetActualValues> {
        // An unclean tail could contain a lost status, reset or gap. Preserve
        // prefix samples, but do not present the last row as continuity-valid.
        if matches!(
            self.reader.disposition(),
            PhysicalRecordingDisposition::Finalized { .. }
        ) {
            self.inspection.current_values()
        } else {
            None
        }
    }
    #[must_use]
    pub fn samples(&self) -> &[MotorTargetActualSample] {
        self.inspection.samples()
    }
    pub fn page(
        &self,
        cursor: Option<PhysicalSessionCursor>,
        limit: usize,
    ) -> Result<PhysicalHistoryPage, PhysicalRecordingAnalysisError> {
        self.inspection
            .page(cursor, limit)
            .map_err(PhysicalRecordingAnalysisError::Inspection)
    }
}

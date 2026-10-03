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
    PhysicalRecordingDisposition, PhysicalStreamRecordingReader, PhysicalStreamWriter,
    PhysicalStreamWriterError,
};
use std::error::Error;
use std::fmt;
use std::path::PathBuf;

/// Synchronous low-rate capture. Each successful `record` has received the
/// local sink's file-sync acknowledgement, not a power-loss guarantee.
pub struct PhysicalStreamCapture {
    coordinator: PhysicalRecordingCoordinator<PhysicalStreamWriter>,
    failed: bool,
}
impl PhysicalStreamCapture {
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
            failed: false,
        })
    }

    pub fn record(
        &mut self,
        event: PhysicalGatewayEvent,
    ) -> Result<(), PhysicalStreamCaptureError> {
        if self.failed || self.coordinator.status().state != PhysicalRecordingState::Capturing {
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
        if result.is_err() {
            // The domain intentionally leaves invalid-source admission unchanged.
            // At the capture boundary, any refused intake aborts this attempt:
            // ignoring it must never produce a misleading clean manifest.
            self.failed = true;
        }
        result.map_err(PhysicalStreamCaptureError::Operation)
    }

    /// Explicit normal completion only; Drop and error cleanup never call this.
    pub fn finish(&mut self) -> Result<(), PhysicalStreamCaptureError> {
        if self.failed || self.coordinator.status().state != PhysicalRecordingState::Capturing {
            return Err(PhysicalStreamCaptureError::Unavailable);
        }
        let result = self
            .coordinator
            .stop()
            .and_then(|()| self.coordinator.finish());
        if result.is_err() {
            self.failed = true;
        }
        result.map_err(PhysicalStreamCaptureError::Operation)
    }

    #[must_use]
    pub fn status(&self) -> PhysicalRecordingStatus {
        self.coordinator.status()
    }
    #[must_use]
    pub const fn failed(&self) -> bool {
        self.failed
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
                "physical stream capture is failed or no longer capturing"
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

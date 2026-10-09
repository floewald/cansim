//! Application-owned analysis for a private, offline physical-history snapshot.

use std::error::Error;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

use cansim_core::RecordingId;
use cansim_physical::{PhysicalHistoryFact, PhysicalHistorySnapshot, PhysicalHistorySource};
use cansim_recording_local::{
    PhysicalRecordingDisposition, PhysicalRecordingFinalization, PhysicalRecordingReadError,
    PhysicalRecordingReader, PhysicalRecordingRecovery, PhysicalSnapshotWriterError,
};

use crate::{
    MotorTargetActualSample, MotorTargetActualValues, PhysicalSessionError,
    PhysicalSessionInspection,
};

/// Maximum rows returned by one physical-recording analysis page.
pub const MAX_PHYSICAL_RECORDING_ANALYSIS_PAGE_FACTS: usize = 256;
static NEXT_SCOPE: AtomicU64 = AtomicU64::new(1);

/// Opaque in-process cursor for exactly one reopened physical snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalRecordingAnalysisCursor {
    scope: u64,
    next_sequence: u64,
}

/// Presentation-neutral immutable page of reopened physical facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalRecordingAnalysisPage {
    source: PhysicalHistorySource,
    disposition: PhysicalRecordingDisposition,
    source_history_exhausted: bool,
    facts: Vec<PhysicalHistoryFact>,
    next_cursor: Option<PhysicalRecordingAnalysisCursor>,
    has_more: bool,
}

impl PhysicalRecordingAnalysisPage {
    #[must_use]
    pub const fn source(&self) -> PhysicalHistorySource {
        self.source
    }
    #[must_use]
    pub const fn disposition(&self) -> PhysicalRecordingDisposition {
        self.disposition
    }
    #[must_use]
    pub const fn source_history_exhausted(&self) -> bool {
        self.source_history_exhausted
    }
    #[must_use]
    pub fn facts(&self) -> &[PhysicalHistoryFact] {
        &self.facts
    }
    #[must_use]
    pub const fn next_cursor(&self) -> Option<PhysicalRecordingAnalysisCursor> {
        self.next_cursor
    }
    #[must_use]
    pub const fn has_more(&self) -> bool {
        self.has_more
    }
}

/// Read-only analysis of a private physical artifact; it has no serial, send,
/// or arming capability.
#[derive(Debug)]
pub struct PhysicalRecordingAnalysis {
    reader: PhysicalRecordingReader,
    inspection: PhysicalSessionInspection,
    scope: u64,
}

impl PhysicalRecordingAnalysis {
    #[must_use]
    pub fn diagnostics(&self) -> crate::PhysicalRecordingDiagnostics {
        crate::PhysicalRecordingDiagnostics::from_history(
            self.recovery().recording_id(),
            self.snapshot().source(),
            self.recovery().disposition(),
            Some(self.recovery().source_history_exhausted()),
            self.snapshot().facts(),
        )
    }
    pub fn open(
        path: impl Into<std::path::PathBuf>,
    ) -> Result<Self, PhysicalRecordingAnalysisError> {
        let reader =
            PhysicalRecordingReader::open(path).map_err(PhysicalRecordingAnalysisError::Reader)?;
        let inspection = PhysicalSessionInspection::from_snapshot(reader.snapshot().clone())
            .map_err(PhysicalRecordingAnalysisError::Inspection)?;
        let scope = NEXT_SCOPE.fetch_add(1, Ordering::Relaxed);
        if scope == 0 {
            return Err(PhysicalRecordingAnalysisError::ScopeExhausted);
        }
        Ok(Self {
            reader,
            inspection,
            scope,
        })
    }

    #[must_use]
    pub const fn recovery(&self) -> PhysicalRecordingRecovery {
        self.reader.recovery()
    }
    #[must_use]
    pub const fn current_values(&self) -> Option<MotorTargetActualValues> {
        self.inspection.current_values()
    }
    #[must_use]
    pub fn samples(&self) -> &[MotorTargetActualSample] {
        self.inspection.samples()
    }
    #[must_use]
    pub fn snapshot(&self) -> &PhysicalHistorySnapshot {
        self.reader.snapshot()
    }

    pub fn page(
        &self,
        cursor: Option<PhysicalRecordingAnalysisCursor>,
        limit: usize,
    ) -> Result<PhysicalRecordingAnalysisPage, PhysicalRecordingAnalysisError> {
        if !(1..=MAX_PHYSICAL_RECORDING_ANALYSIS_PAGE_FACTS).contains(&limit) {
            return Err(PhysicalRecordingAnalysisError::InvalidLimit);
        }
        let first = match cursor {
            None => 1,
            Some(cursor) if cursor.scope == self.scope => cursor.next_sequence,
            Some(_) => return Err(PhysicalRecordingAnalysisError::ForeignCursor),
        };
        let facts = self
            .reader
            .page_from(first, limit)
            .map_err(PhysicalRecordingAnalysisError::Reader)?
            .to_vec();
        let count = self.reader.snapshot().facts().len() as u64;
        let next = first.saturating_add(facts.len() as u64);
        let has_more = next <= count;
        Ok(PhysicalRecordingAnalysisPage {
            source: self.reader.snapshot().source(),
            disposition: self.reader.recovery().disposition(),
            source_history_exhausted: self.reader.recovery().source_history_exhausted(),
            facts,
            next_cursor: has_more.then_some(PhysicalRecordingAnalysisCursor {
                scope: self.scope,
                next_sequence: next,
            }),
            has_more,
        })
    }
}

/// Failure while reopening or querying a physical snapshot analysis.
#[derive(Debug)]
pub enum PhysicalRecordingAnalysisError {
    Reader(PhysicalRecordingReadError),
    Inspection(PhysicalSessionError),
    InvalidLimit,
    ForeignCursor,
    ScopeExhausted,
}
impl fmt::Display for PhysicalRecordingAnalysisError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reader(error) => write!(
                f,
                "physical recording analysis could not open evidence: {error}"
            ),
            Self::Inspection(error) => write!(
                f,
                "physical recording analysis could not project evidence: {error}"
            ),
            Self::InvalidLimit => write!(
                f,
                "physical recording analysis page limit is outside bounds"
            ),
            Self::ForeignCursor => {
                write!(f, "physical recording cursor belongs to another analysis")
            }
            Self::ScopeExhausted => write!(f, "physical recording analysis scope exhausted"),
        }
    }
}
impl Error for PhysicalRecordingAnalysisError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Reader(error) => Some(error),
            Self::Inspection(error) => Some(error),
            _ => None,
        }
    }
}

/// Saves one current immutable physical-session prefix through the private
/// local adapter. It cannot start a recorder or relabel a fake source as HIL.
pub fn save_physical_history_snapshot(
    inspection: &PhysicalSessionInspection,
    directory: impl Into<std::path::PathBuf>,
    recording_id: RecordingId,
) -> Result<PhysicalRecordingFinalization, PhysicalSnapshotWriterError> {
    cansim_recording_local::save_physical_snapshot(directory, recording_id, &inspection.snapshot())
}

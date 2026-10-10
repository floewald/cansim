//! Application-owned finite captures, independent of presentation-window lifetime.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use cansim_core::RecordingId;
use cansim_physical::recording::PhysicalRecordingContext;
use cansim_physical::{PhysicalGatewayEvent, PhysicalHistorySource};

use crate::{
    PhysicalRecordingAnalysisError, PhysicalStreamCapture, PhysicalStreamCaptureError,
    PhysicalStreamCaptureHealth, PhysicalStreamCaptureState, PhysicalStreamRecordingAnalysis,
    PhysicalStreamSourceFailure, RecordingStorageSettings,
};

/// Explicit metadata retention bound; reaching it never evicts evidence.
pub const MAX_FINITE_RECORDING_ATTEMPTS: usize = 8;
static NEXT_ATTEMPT: AtomicU64 = AtomicU64::new(1);

/// Process-local token. A token from another workspace confers no ownership.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PhysicalRecordingAttemptId(u64);

impl PhysicalRecordingAttemptId {
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Immutable receipt for an attempt's bound destination and current health.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalRecordingAttemptSnapshot {
    id: PhysicalRecordingAttemptId,
    destination: PathBuf,
    health: PhysicalStreamCaptureHealth,
}

impl PhysicalRecordingAttemptSnapshot {
    #[must_use]
    pub const fn id(&self) -> PhysicalRecordingAttemptId {
        self.id
    }
    #[must_use]
    pub fn destination(&self) -> &Path {
        &self.destination
    }
    #[must_use]
    pub const fn health(&self) -> PhysicalStreamCaptureHealth {
        self.health
    }
}

struct Attempt {
    destination: PathBuf,
    capture: PhysicalStreamCapture,
}

impl Attempt {
    fn snapshot(&self, id: PhysicalRecordingAttemptId) -> PhysicalRecordingAttemptSnapshot {
        PhysicalRecordingAttemptSnapshot {
            id,
            destination: self.destination.clone(),
            health: self.capture.health(),
        }
    }
    fn unfinished(&self) -> bool {
        // A rejected foreign source can leave the domain coordinator Capturing.
        // Application health latches that failure and is the ownership authority.
        matches!(
            self.capture.health().state,
            PhysicalStreamCaptureState::Capturing | PhysicalStreamCaptureState::Stopped
        )
    }
}

/// Synchronous, low-rate workspace; callers serialize access outside the UI.
/// Dropping it does not finalize recordings or delete their files.
pub struct FinitePhysicalRecordingWorkspace {
    namespace: String,
    next_ordinal: u64,
    attempts: BTreeMap<PhysicalRecordingAttemptId, Attempt>,
}

impl FinitePhysicalRecordingWorkspace {
    /// Host-generated namespace, not a path. Construction performs no I/O.
    pub fn new(namespace: impl Into<String>) -> Result<Self, FiniteRecordingWorkspaceError> {
        let namespace = namespace.into();
        if !(1..=64).contains(&namespace.len())
            || !namespace
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(FiniteRecordingWorkspaceError::InvalidNamespace);
        }
        Ok(Self {
            namespace,
            next_ordinal: 1,
            attempts: BTreeMap::new(),
        })
    }

    /// Bind settings and source once, then create a fresh child artifact.
    /// Failed creation returns its path but does not accept an attempt handle.
    pub fn start(
        &mut self,
        settings: &RecordingStorageSettings,
        source: PhysicalHistorySource,
    ) -> Result<PhysicalRecordingAttemptSnapshot, FiniteRecordingWorkspaceError> {
        if self.attempts.values().any(Attempt::unfinished) {
            return Err(FiniteRecordingWorkspaceError::UnfinishedAttempt);
        }
        if self.attempts.len() >= MAX_FINITE_RECORDING_ATTEMPTS {
            return Err(FiniteRecordingWorkspaceError::CapacityReached);
        }
        let ordinal = self.next_ordinal;
        self.next_ordinal = ordinal
            .checked_add(1)
            .ok_or(FiniteRecordingWorkspaceError::IdentifierExhausted)?;
        let id = NEXT_ATTEMPT
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |next| {
                next.checked_add(1)
            })
            .map(PhysicalRecordingAttemptId)
            .map_err(|_| FiniteRecordingWorkspaceError::IdentifierExhausted)?;
        let root = settings.effective_directory().to_path_buf();
        let destination = root.join(format!("recording-{}-{ordinal}", self.namespace));
        // Consume the ordinal even on failure: an explicit subsequent Start is
        // a new attempt, never an implicit retry into a possibly partial artifact.
        std::fs::create_dir_all(&root).map_err(|error| FiniteRecordingWorkspaceError::Root {
            destination: destination.clone(),
            error,
        })?;
        let capture = PhysicalStreamCapture::create(
            destination.clone(),
            PhysicalRecordingContext {
                recording_id: RecordingId::new(id.value()),
                source,
            },
        )
        .map_err(|error| FiniteRecordingWorkspaceError::Create {
            destination: destination.clone(),
            error,
        })?;
        let attempt = Attempt {
            destination,
            capture,
        };
        let snapshot = attempt.snapshot(id);
        self.attempts.insert(id, attempt);
        Ok(snapshot)
    }

    pub fn record(
        &mut self,
        id: PhysicalRecordingAttemptId,
        event: PhysicalGatewayEvent,
    ) -> Result<PhysicalRecordingAttemptSnapshot, FiniteRecordingWorkspaceError> {
        self.operate(id, |capture| capture.record(event))
    }

    /// The owning receive service reports its failure by attempt, never path.
    /// It must close/join its source separately before replacing that source.
    pub fn fail_source(
        &mut self,
        id: PhysicalRecordingAttemptId,
        reason: PhysicalStreamSourceFailure,
    ) -> Result<PhysicalRecordingAttemptSnapshot, FiniteRecordingWorkspaceError> {
        self.operate(id, |capture| capture.fail_source(reason))
    }

    /// Close intake only; a Stopped attempt remains unfinished and retained.
    pub fn stop(
        &mut self,
        id: PhysicalRecordingAttemptId,
    ) -> Result<PhysicalRecordingAttemptSnapshot, FiniteRecordingWorkspaceError> {
        self.operate(id, PhysicalStreamCapture::stop)
    }

    /// Explicit writer finalization, not proof of complete source history.
    pub fn finish(
        &mut self,
        id: PhysicalRecordingAttemptId,
    ) -> Result<PhysicalRecordingAttemptSnapshot, FiniteRecordingWorkspaceError> {
        self.operate(id, PhysicalStreamCapture::finish)
    }

    fn operate(
        &mut self,
        id: PhysicalRecordingAttemptId,
        operation: impl FnOnce(&mut PhysicalStreamCapture) -> Result<(), PhysicalStreamCaptureError>,
    ) -> Result<PhysicalRecordingAttemptSnapshot, FiniteRecordingWorkspaceError> {
        let attempt = self
            .attempts
            .get_mut(&id)
            .ok_or(FiniteRecordingWorkspaceError::UnknownAttempt)?;
        operation(&mut attempt.capture).map_err(|error| {
            FiniteRecordingWorkspaceError::Capture {
                attempt_id: id,
                destination: attempt.destination.clone(),
                error,
            }
        })?;
        Ok(attempt.snapshot(id))
    }

    pub fn status(
        &self,
        id: PhysicalRecordingAttemptId,
    ) -> Result<PhysicalRecordingAttemptSnapshot, FiniteRecordingWorkspaceError> {
        self.attempts
            .get(&id)
            .map(|attempt| attempt.snapshot(id))
            .ok_or(FiniteRecordingWorkspaceError::UnknownAttempt)
    }

    #[must_use]
    pub fn list(&self) -> Vec<PhysicalRecordingAttemptSnapshot> {
        self.attempts
            .iter()
            .map(|(&id, attempt)| attempt.snapshot(id))
            .collect()
    }

    /// Open an immutable verified prefix or finalized artifact by owned handle.
    /// No arbitrary path, writer retry or implicit finalization is accepted.
    pub fn open_analysis(
        &self,
        id: PhysicalRecordingAttemptId,
    ) -> Result<PhysicalStreamRecordingAnalysis, FiniteRecordingWorkspaceError> {
        let attempt = self
            .attempts
            .get(&id)
            .ok_or(FiniteRecordingWorkspaceError::UnknownAttempt)?;
        if attempt.capture.health().state == PhysicalStreamCaptureState::Capturing {
            return Err(FiniteRecordingWorkspaceError::CaptureStillActive);
        }
        PhysicalStreamRecordingAnalysis::open(attempt.destination.clone()).map_err(|error| {
            FiniteRecordingWorkspaceError::Analysis {
                attempt_id: id,
                destination: attempt.destination.clone(),
                error,
            }
        })
    }

    /// Explicitly release terminal metadata, never the artifact itself.
    pub fn forget(
        &mut self,
        id: PhysicalRecordingAttemptId,
    ) -> Result<(), FiniteRecordingWorkspaceError> {
        let attempt = self
            .attempts
            .get(&id)
            .ok_or(FiniteRecordingWorkspaceError::UnknownAttempt)?;
        if attempt.unfinished() {
            return Err(FiniteRecordingWorkspaceError::UnfinishedAttempt);
        }
        self.attempts.remove(&id);
        Ok(())
    }
}

#[derive(Debug)]
pub enum FiniteRecordingWorkspaceError {
    InvalidNamespace,
    IdentifierExhausted,
    UnfinishedAttempt,
    CapacityReached,
    UnknownAttempt,
    CaptureStillActive,
    Root {
        destination: PathBuf,
        error: std::io::Error,
    },
    Create {
        destination: PathBuf,
        error: PhysicalStreamCaptureError,
    },
    Capture {
        attempt_id: PhysicalRecordingAttemptId,
        destination: PathBuf,
        error: PhysicalStreamCaptureError,
    },
    Analysis {
        attempt_id: PhysicalRecordingAttemptId,
        destination: PathBuf,
        error: PhysicalRecordingAnalysisError,
    },
}

impl FiniteRecordingWorkspaceError {
    /// Recovery location only; does not promise a readable partial artifact.
    #[must_use]
    pub fn destination(&self) -> Option<&Path> {
        match self {
            Self::Root { destination, .. }
            | Self::Create { destination, .. }
            | Self::Capture { destination, .. }
            | Self::Analysis { destination, .. } => Some(destination),
            _ => None,
        }
    }
}

impl fmt::Display for FiniteRecordingWorkspaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidNamespace => f.write_str(
                "recording namespace must be 1–64 ASCII letters, digits, hyphens or underscores",
            ),
            Self::IdentifierExhausted => f.write_str("recording identifier exhausted"),
            Self::UnfinishedAttempt => f.write_str(
                "an unfinished recording attempt must be finished before this operation",
            ),
            Self::CapacityReached => f.write_str(
                "recording attempt capacity reached; explicitly forget terminal metadata first",
            ),
            Self::UnknownAttempt => f.write_str("recording attempt is not owned by this workspace"),
            Self::CaptureStillActive => {
                f.write_str("stop recording intake before opening analysis")
            }
            Self::Root { destination, error } => write!(
                f,
                "cannot create recording root for {}: {error}",
                destination.display()
            ),
            Self::Create { destination, error } => write!(
                f,
                "cannot create recording at {}: {error}",
                destination.display()
            ),
            Self::Capture {
                attempt_id,
                destination,
                error,
            } => write!(
                f,
                "recording {} at {}: {error}",
                attempt_id.value(),
                destination.display()
            ),
            Self::Analysis {
                attempt_id,
                destination,
                error,
            } => write!(
                f,
                "cannot inspect recording {} at {}: {error}",
                attempt_id.value(),
                destination.display()
            ),
        }
    }
}

impl Error for FiniteRecordingWorkspaceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Root { error, .. } => Some(error),
            Self::Create { error, .. } | Self::Capture { error, .. } => Some(error),
            Self::Analysis { error, .. } => Some(error),
            _ => None,
        }
    }
}

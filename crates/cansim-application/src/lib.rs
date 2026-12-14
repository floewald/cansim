#![forbid(unsafe_code)]

//! Application-facing orchestration for Cansim's early virtual demos.
//!
//! This crate intentionally returns structured presentation-neutral report
//! values. The command-line demo renders them today; a desktop UI can reuse the
//! same application operation instead of owning simulation timing or CAN truth.

use std::collections::BTreeMap;
mod capture_workspace;
pub use capture_workspace::{CaptureWorkspaceDefinition, PhysicalCapturePolicy};
mod capture_workspace_owner;
pub use capture_workspace_owner::{
    CaptureAttemptSnapshot, CaptureFault, CaptureGrantState, CaptureScope, CaptureSourceProvider,
    CaptureStartRequest, CaptureWorkspaceClient, CaptureWorkspaceHost, CaptureWorkspaceSnapshot,
};
mod background_virtual_workspace;
mod ticket;
pub use ticket::*;
mod local_ticket;
mod local_ticket_batch;
pub use local_ticket_batch::{
    LocalTicketBatch, TicketComparison, TicketComparisonRow, compare_local_ticket_named,
};
mod virtual_arxml;
mod virtual_automation;
mod virtual_can_lin;
mod virtual_fd_arxml;
pub use local_ticket::{
    LocalTicketReport, TicketCase, TicketEvaluation, TicketFrame, TicketModel, TicketVerdict,
    run_local_ticket, run_local_ticket_named,
};
mod virtual_lin_demo;
mod virtual_lock;
mod virtual_motor_project;
mod virtual_project;
mod virtual_project_probe;
pub use background_virtual_workspace::{
    BackgroundVirtualWorkspace, VirtualRecordingCatalogEntry, VirtualRecordingSnapshot,
    VirtualWorkspaceJobSnapshot,
};
pub use cansim_lin::{LinEvent, LinFact, LinParticipant};
use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
pub use virtual_arxml::{
    ArxmlMatrix, ArxmlMatrixChannel, ArxmlMatrixConversion, ArxmlMatrixMessage,
    ArxmlMatrixNamedValue, ArxmlMatrixSignal, ArxmlSelectionInfo, ArxmlTraceProjection,
    ArxmlTraceRow, ArxmlWatchItem, ArxmlWatchProjection, ArxmlWatchRejection, ArxmlWatchSample,
    PreparedVirtualArxml, inspect_arxml_matrix, prepare_virtual_arxml,
};
pub use virtual_automation::{
    SharedVirtualWorkspace, VirtualAutomationOperation, VirtualAutomationReceipt,
    VirtualAutomationSnapshot, VirtualAutomationWorkspace,
};
pub use virtual_can_lin::{
    MixedVirtualEvent, MixedVirtualFact, VirtualCanLinReport, virtual_can_lin_demo,
};
pub use virtual_fd_arxml::{VirtualFdArxmlReport, virtual_fd_arxml_demo};
pub use virtual_lin_demo::{VirtualLinReport, virtual_lin_demo};
pub use virtual_project::{
    CanProjectConnection, CanProjectNetwork, CanProjectParticipant, CanProjectPort,
    VirtualProjectDefinition, VirtualProjectSpec,
};
pub use virtual_project_probe::{
    ProjectProbeDelivery, ProjectProbeObservation, ProjectProbeReport, ServoWorkbenchNetworkReport,
    VirtualProjectProbe,
};

use cansim_core::{
    CanEndpointId, CanFdFlags, CanFrameForm, CanFrameObserved, CanIdentifier, ErrorStateIndicator,
    RecordingId, VirtualActorId, VirtualCanSession, VirtualInstant, VirtualRecordingCapacity,
};
use cansim_motor_v1::{
    MOTOR_COMMAND_ID, MOTOR_STATUS_FD_ID, MotorCommand, MotorCommandFrameDisposition,
    MotorDirection, MotorScenario, MotorScenarioError, MotorStatusFrameError, decode_motor_command,
    decode_motor_status,
};
use cansim_recording_local::{
    LocalRecordingError, LocalRecordingFinalization, LocalRecordingFinalizeError,
    LocalRecordingReadError, LocalRecordingReader, LocalRecordingRecovery,
    LocalRecordingStartError, LocalVirtualRecording, recover,
};

/// Typed historical evidence exposed only through application-owned read-only
/// inspection projections; presentation adapters must not parse storage bytes.
pub use cansim_core::{CanFrame, CanJournalPayload, RecordedCanJournalFact};
/// Decoder-domain values intentionally exposed through the application-owned
/// projection so presentation adapters can render explicit warnings/rejections
/// without parsing raw bytes themselves.
pub use cansim_definition::{FrameDecodeOutcome, SignalValidationWarning, StructuralRejection};
pub use cansim_recording_local::{
    LocalRecordingDisposition, PhysicalRecordingDisposition, VirtualCaptureProfile,
};

mod background_recording;
mod guarded_audit;
mod guarded_audit_worker;
pub use guarded_audit::{
    GuardedAuditAckV1, GuardedAuditArchiveV1, GuardedAuditCloseV1, GuardedAuditClosureV1,
    GuardedAuditContextV1, GuardedAuditEntryV1, GuardedAuditPageV2, GuardedAuditReasonV1,
    GuardedAuditRecordingV1, GuardedAuditRecoveryV1, GuardedAuditWriterIdV1,
    open_guarded_audit_page, open_guarded_audit_v1,
};
pub use guarded_audit_worker::{
    GuardedAuditSinkV1, GuardedAuditSubmissionV1, GuardedAuditWorkerHandleV1,
    GuardedAuditWorkerSnapshotV1, GuardedAuditWorkerV1,
};
mod connection_ownership;
mod session_v2_background;
mod session_v2_guarded_background;
pub use session_v2_guarded_background::{
    BackgroundGuardedMotorSessionV2Owner, GuardedMotorSessionV2Action,
    GuardedMotorSessionV2ActionResult, GuardedMotorSessionV2Cursor, GuardedMotorSessionV2Handle,
    GuardedMotorSessionV2LivePage, GuardedMotorSessionV2LiveSnapshot,
    GuardedMotorSessionV2Selection,
};
mod session_v2_command_correlation;
pub use session_v2_command_correlation::{
    GuardedCommandCorrelationV2, GuardedCommandFaultV2, GuardedCommandObservationV2,
    GuardedCommandPhaseV2, GuardedCommandSnapshotV2,
};
mod session_v2_motor_projection;
mod session_v2_recorder_worker;
mod session_v2_recording;
pub use session_v2_motor_projection::{SessionV2MotorSample, project_session_v2_motor_samples};
pub use session_v2_recorder_worker::{
    RxSessionV2RecorderHandle, RxSessionV2RecorderSnapshot, RxSessionV2RecorderWorker,
    RxSessionV2RecordingSink,
};
mod session_v2_rx;
mod session_v3_recorder_worker;
pub use session_v3_recorder_worker::RxSessionV3RecorderSnapshot;
mod session_v3_background;
pub use session_v3_background::{
    BackgroundRxSessionV3Owner, RxSessionV3CloseReason, RxSessionV3Closed, RxSessionV3ExportJob,
    RxSessionV3ExportStatus, RxSessionV3LiveCursor, RxSessionV3LiveHandle, RxSessionV3LivePage,
    RxSessionV3LiveSnapshot, RxSessionV3RecordingOptions,
};
mod session_v3_recording;
mod session_v3_rx;
pub use session_v2_background::{
    BackgroundRxSessionV2Owner, BackgroundRxSessionV2Settings, RxSessionV2LiveCursor,
    RxSessionV2LiveHandle, RxSessionV2LivePage, RxSessionV2LiveSnapshot,
};
pub use session_v2_recording::{
    GrowingRxSessionV2Recording, RxSessionV2Archive, RxSessionV2ArchiveOrigin,
    RxSessionV2ArchivePage, RxSessionV2ArchiveRecovery, RxSessionV2ArchiveSource,
    RxSessionV2Recording, RxSessionV2Summary, open_growing_rx_session_v2_page,
    open_rx_session_v2_archive, open_rx_session_v2_archive_page, save_rx_session_v2_archive,
};
pub use session_v2_rx::{
    GuardedMotorSessionV2Owner, GuardedMotorSessionV2Snapshot, GuardedMotorTargetPolicyV2,
    RxSessionV2Limits, RxSessionV2Owner, RxSessionV2Port, RxSessionV2Receipt, RxSessionV2Record,
    RxSessionV2State, RxSessionV2WriteOutcome,
};
pub use session_v3_recording::{open_rx_session_v3_archive, save_rx_session_v3_archive};
pub use session_v3_rx::{
    RxSessionV3Config, RxSessionV3Owner, RxSessionV3Port, RxSessionV3Receipt, RxSessionV3Record,
    RxSessionV3State, RxSessionV3Summary, RxSessionV3WriteOutcome,
};
mod can_hardware_setup;
mod device_discovery;
pub use can_hardware_setup::{
    CanChannelBinding, CanHardwareSetup, CanSetupError, CanSetupProvider, MAX_CAN_SETUP_BINDINGS,
};
mod finite_recording_workspace;
mod guarded_motor_panel;
mod guarded_workspace_actions;
pub use guarded_motor_panel::{
    GuardedMotorPanelEvidence, GuardedMotorPanelIntent, GuardedMotorPanelStatus,
};
mod servo_demo_preflight;
mod servo_panel_draft;
mod servo_workbench;
pub use servo_demo_preflight::{ServoDemoPreflight, ServoDemoPreflightSpec};
pub use servo_panel_draft::{ServoPanelDraft, build_servo_panel};
pub use servo_workbench::{
    BenchPlacement, ServoNodeBehavior, ServoWorkbenchCanMode, ServoWorkbenchDefinition,
    ServoWorkbenchMessage, ServoWorkbenchNode, ServoWorkbenchSpec,
};
mod interactive_motor_workspace;
pub use guarded_workspace_actions::GuardedWorkspaceActions;
mod latest_message;
mod live_motor_h2;
mod live_physical_feed;
mod motor_dbc_trace;
mod motor_trace;
mod motor_workspace;
mod motor_workspace_cyclic;
mod motor_workspace_recording;
pub use motor_workspace_cyclic::{MotorWorkspaceCyclicCommand, MotorWorkspaceSignal};
mod motor_workspace_panel;
pub use interactive_motor_workspace::{
    MotorWorkspacePhase, MotorWorkspaceSession, MotorWorkspaceSessionSnapshot,
};
pub use motor_workspace_panel::{
    MotorWorkspaceIndicatorSource, MotorWorkspacePanel, MotorWorkspaceValueSource,
    MotorWorkspaceWidget,
};
mod physical_diagnostics;
mod physical_motor_bench;
mod physical_motor_command;
mod physical_motor_h2;
mod physical_receive_binding;
mod physical_recording;
mod physical_session;
mod physical_stream_recording;
mod recording_storage_settings;
mod workbench_project;
pub use motor_workspace::{
    MAX_MOTOR_WORKSPACE_DOCUMENT_BYTES, MAX_MOTOR_WORKSPACE_DURATION_MS, MOTOR_WORKSPACE_PROFILE,
    MOTOR_WORKSPACE_VERSION, MotorWorkspaceAction, MotorWorkspaceDefinition, MotorWorkspaceError,
    MotorWorkspaceObservation, MotorWorkspaceReport, MotorWorkspaceSpec, MotorWorkspaceStatus,
};

pub use finite_recording_workspace::{
    FinitePhysicalRecordingWorkspace, FiniteRecordingWorkspaceError, MAX_FINITE_RECORDING_ATTEMPTS,
    PhysicalRecordingAttemptId, PhysicalRecordingAttemptSnapshot,
};

pub use background_recording::{
    BackgroundPhysicalRecordingOwner, BackgroundRecordingError, BackgroundRecordingSnapshot,
    MAX_BACKGROUND_RECORDING_BATCH, PhysicalRecordingSource, PhysicalRecordingSourceError,
};

pub use connection_ownership::{
    ConnectionReservation, ConnectionReservationError, ConnectionReservationRegistry,
    ConnectionReservationTarget, ConnectionResourceKey, MAX_CONNECTION_RESERVATIONS,
    MAX_CONNECTION_RESOURCE_KEY_BYTES,
};

pub use recording_storage_settings::{
    MAX_RECORDING_DIRECTORY_BYTES, RecordingStorageSettings, RecordingStorageSettingsError,
};
// Companion to the growing-page facade; desktop consumers need no storage adapter import.
pub use cansim_recording_local::SegmentedPrefixRecovery;

pub use workbench_project::{
    VirtualWorkbenchProjectSnapshot, VirtualWorkbenchSessionState, WorkbenchBus, WorkbenchBusId,
    WorkbenchBusKind, WorkbenchDefinition, WorkbenchDefinitionId, WorkbenchNode, WorkbenchNodeId,
    WorkbenchNodeKind,
};

pub use device_discovery::{
    DeviceCandidate, DeviceDiscovery, DeviceDiscoveryError, DeviceInventory,
    MAX_DISCOVERED_DEVICES, UsbDeviceMetadata, discover_devices,
};

pub use latest_message::{
    MAX_VIRTUAL_LATEST_MESSAGE_ROWS, VirtualLatestMessage, VirtualLatestMessageError,
    VirtualLatestMessageKey, VirtualLatestMessageSnapshot, query_virtual_latest_messages,
};

pub use live_physical_feed::{
    LivePhysicalFeed, LivePhysicalFeedCursor, LivePhysicalFeedError, LivePhysicalFeedId,
    LivePhysicalFeedOmission, LivePhysicalFeedPage, LivePhysicalFeedReference, LivePhysicalFeedRow,
    LivePhysicalLatestMessage, LivePhysicalLatestMessageKey, LivePhysicalLatestMessages,
    MAX_LIVE_PHYSICAL_FEED_FACTS, MAX_LIVE_PHYSICAL_FEED_PAGE,
    MAX_LIVE_PHYSICAL_LATEST_MESSAGE_ROWS,
};

pub use live_motor_h2::{
    LiveMotorH2CommandError, LiveMotorH2Fault, LiveMotorH2Response, LiveMotorH2Snapshot,
    LiveMotorH2State, LiveMotorH2StateError, LiveMotorH2Status, LiveMotorH2Terminal,
    MAX_LIVE_MOTOR_H2_RESPONSES,
};

pub use cansim_physical::{PhysicalHistoryFact, PhysicalHistorySequence};
pub use cansim_recording_local::MAX_PHYSICAL_SNAPSHOT_FACTS;
pub use cansim_recording_local::MAX_PHYSICAL_STREAM_FACTS;
pub use physical_diagnostics::{
    MAX_PHYSICAL_DIAGNOSTIC_CONCERNS, PhysicalCapabilityEvidence, PhysicalDiagnosticConcern,
    PhysicalDiagnosticConcernKind, PhysicalDiagnosticCounts, PhysicalRecordingDiagnostics,
};
pub use physical_motor_bench::{
    DEVELOPMENT_BENCH_ADAPTER, DEVELOPMENT_BENCH_BITRATE, DEVELOPMENT_BENCH_CHANNEL,
    PhysicalMotorBenchFact, PhysicalMotorBenchFixture, PhysicalMotorBenchFixtureError,
    PhysicalMotorBenchFrame, PhysicalMotorBenchReport, PhysicalMotorBenchSample,
    create_physical_motor_bench_fixture, development_physical_motor_bench_events,
};
pub use physical_motor_command::StagedMotorTarget;
pub use physical_motor_h2::{
    PhysicalMotorH2AuditFact, PhysicalMotorH2AuditKind, PhysicalMotorH2CapabilitySummary,
    PhysicalMotorH2CommandError, PhysicalMotorH2ControlPort, PhysicalMotorH2ControlState,
    PhysicalMotorH2DiagnosticConcern, PhysicalMotorH2DiagnosticSummary,
    PhysicalMotorH2EcuEffectEvidence, PhysicalMotorH2Session, PhysicalMotorH2SessionError,
    PhysicalMotorH2StatusEvidence,
};
pub use physical_receive_binding::{
    InvalidReceiveBitrate, PhysicalCanReceiveAssessment, PhysicalCanReceiveIntent,
};
pub use physical_recording::{
    MAX_PHYSICAL_RECORDING_ANALYSIS_PAGE_FACTS, PhysicalRecordingAnalysis,
    PhysicalRecordingAnalysisCursor, PhysicalRecordingAnalysisError, PhysicalRecordingAnalysisPage,
    save_physical_history_snapshot,
};
pub use physical_session::{
    MAX_PHYSICAL_HISTORY_PAGE_FACTS, MotorTargetActualSample, MotorTargetActualValues,
    PhysicalHistoryPage, PhysicalSessionCursor, PhysicalSessionError, PhysicalSessionInspection,
    PhysicalSessionSource,
};
pub use physical_stream_recording::{
    PhysicalStreamCapture, PhysicalStreamCaptureError, PhysicalStreamCaptureFailure,
    PhysicalStreamCaptureFailureKind, PhysicalStreamCaptureHealth, PhysicalStreamCaptureOperation,
    PhysicalStreamCaptureState, PhysicalStreamRecordingAnalysis, PhysicalStreamSourceFailure,
};

/// Largest read-only local analysis page accepted by this application service.
pub const MAX_RECORDING_ANALYSIS_PAGE_FACTS: usize = 256;

/// Decode a historical observation only under its explicitly persisted fixture
/// profile. The returned sequence and time refer to the original recorded fact.
#[must_use]
pub fn recording_motor_status(
    fact: &RecordedCanJournalFact,
    profile: VirtualCaptureProfile,
) -> Option<MotorWorkspaceStatus> {
    if profile != VirtualCaptureProfile::MotorTargetV1 {
        return None;
    }
    let CanJournalPayload::FrameObserved(observed) = fact.payload() else {
        return None;
    };
    let status = cansim_motor_target_v1::decode_motor_status(observed.frame()).ok()?;
    Some(MotorWorkspaceStatus {
        raw_sequence: fact.sequence().value(),
        at_ns: fact.at().as_nanos(),
        target_ticks: status.target_position_ticks(),
        actual_ticks: status.actual_position_ticks(),
        enabled: status.enabled(),
        moving: status.moving(),
        rolling_counter: status.rolling_counter(),
    })
}

static NEXT_ANALYSIS_SCOPE: AtomicU64 = AtomicU64::new(1);

/// Application-owned, read-only view of one immutable local recording snapshot.
#[derive(Debug)]
pub struct LocalRecordingAnalysis {
    reader: LocalRecordingReader,
    scope: u64,
}

/// Opaque in-process continuation token for one [`LocalRecordingAnalysis`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalRecordingAnalysisCursor {
    scope: u64,
    next_sequence: u64,
}

/// Presentation-neutral typed historical page for a local recording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalRecordingAnalysisPage {
    recording_id: RecordingId,
    disposition: LocalRecordingDisposition,
    facts: Vec<RecordedCanJournalFact>,
    next_cursor: Option<LocalRecordingAnalysisCursor>,
    has_more: bool,
}

impl LocalRecordingAnalysis {
    /// Immutable random-access page within this already-selected recording.
    /// Selection is an application inspection handle, never an external path.
    pub fn read_range(
        &self,
        first_sequence: u64,
        limit: usize,
    ) -> Result<LocalRecordingAnalysisPage, LocalRecordingAnalysisError> {
        if !(1..=MAX_RECORDING_ANALYSIS_PAGE_FACTS).contains(&limit) {
            return Err(LocalRecordingAnalysisError::InvalidLimit);
        }
        let page = self
            .reader
            .page_from(first_sequence, limit)
            .map_err(LocalRecordingAnalysisError::Reader)?;
        Ok(LocalRecordingAnalysisPage {
            recording_id: self.reader.recording_id(),
            disposition: self.reader.disposition(),
            next_cursor: page
                .next_sequence()
                .map(|next_sequence| LocalRecordingAnalysisCursor {
                    scope: self.scope,
                    next_sequence,
                }),
            has_more: page.has_more(),
            facts: page.facts().to_vec(),
        })
    }
    /// Persisted capture/fixture identity; never guess a decoder from CAN ID.
    #[must_use]
    pub const fn profile(&self) -> cansim_recording_local::VirtualCaptureProfile {
        self.reader.profile()
    }
    /// Opens one private local artifact for inspection only.
    pub fn open(
        directory: impl Into<std::path::PathBuf>,
    ) -> Result<Self, LocalRecordingAnalysisError> {
        let scope = NEXT_ANALYSIS_SCOPE.fetch_add(1, Ordering::Relaxed);
        if scope == 0 {
            return Err(LocalRecordingAnalysisError::ScopeExhausted);
        }
        Ok(Self {
            reader: LocalRecordingReader::open(directory)
                .map_err(LocalRecordingAnalysisError::Reader)?,
            scope,
        })
    }

    /// Reads the first page or continues only a cursor created by this reader.
    pub fn page(
        &self,
        cursor: Option<LocalRecordingAnalysisCursor>,
        limit: usize,
    ) -> Result<LocalRecordingAnalysisPage, LocalRecordingAnalysisError> {
        if !(1..=MAX_RECORDING_ANALYSIS_PAGE_FACTS).contains(&limit) {
            return Err(LocalRecordingAnalysisError::InvalidLimit);
        }
        let first_sequence = match cursor {
            Some(cursor) if cursor.scope == self.scope => cursor.next_sequence,
            Some(_) => return Err(LocalRecordingAnalysisError::ForeignCursor),
            None => 1,
        };
        let page = self
            .reader
            .page_from(first_sequence, limit)
            .map_err(LocalRecordingAnalysisError::Reader)?;
        Ok(LocalRecordingAnalysisPage {
            recording_id: self.reader.recording_id(),
            disposition: self.reader.disposition(),
            next_cursor: page
                .next_sequence()
                .map(|next_sequence| LocalRecordingAnalysisCursor {
                    scope: self.scope,
                    next_sequence,
                }),
            has_more: page.has_more(),
            facts: page.facts().to_vec(),
        })
    }
}

impl LocalRecordingAnalysisPage {
    #[must_use]
    pub const fn recording_id(&self) -> RecordingId {
        self.recording_id
    }
    #[must_use]
    pub const fn disposition(&self) -> LocalRecordingDisposition {
        self.disposition
    }
    #[must_use]
    pub fn facts(&self) -> &[RecordedCanJournalFact] {
        &self.facts
    }
    #[must_use]
    pub const fn next_cursor(&self) -> Option<LocalRecordingAnalysisCursor> {
        self.next_cursor
    }
    #[must_use]
    pub const fn has_more(&self) -> bool {
        self.has_more
    }
}

/// Opaque application-owned identity for one desktop development inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DevelopmentRecordingInspectionId(u64);

impl DevelopmentRecordingInspectionId {
    /// Returns the token only for a typed presentation continuation request.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// One opened inspection and its application-private continuation state.
#[derive(Debug)]
struct DevelopmentRecordingInspection {
    analysis: LocalRecordingAnalysis,
    next_cursor: Option<LocalRecordingAnalysisCursor>,
}

/// Application-owned desktop development hook for one pre-created artifact.
///
/// The path is injected by the host at construction time. Neither this type
/// nor its callers expose a path-taking UI action; a future workspace/file
/// trust decision owns that separate capability.
#[derive(Debug)]
pub struct DevelopmentRecordingInspectionWorkspace {
    fixture_directory: PathBuf,
    next_inspection_id: u64,
    inspections: BTreeMap<DevelopmentRecordingInspectionId, DevelopmentRecordingInspection>,
}

const MAX_DEVELOPMENT_RECORDING_INSPECTIONS: usize = 4;

/// A bounded historical page paired with its opaque desktop inspection ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevelopmentRecordingInspectionStarted {
    inspection_id: DevelopmentRecordingInspectionId,
    page: LocalRecordingAnalysisPage,
}

impl DevelopmentRecordingInspectionStarted {
    /// Returns the opaque token required to continue this inspection only.
    #[must_use]
    pub const fn inspection_id(&self) -> DevelopmentRecordingInspectionId {
        self.inspection_id
    }

    /// Returns the first bounded immutable historical page.
    #[must_use]
    pub fn page(&self) -> &LocalRecordingAnalysisPage {
        &self.page
    }
}

impl DevelopmentRecordingInspectionWorkspace {
    /// Creates a workspace that can inspect exactly one host-injected fixture
    /// directory. Construction does not open, create, or mutate that path.
    #[must_use]
    pub fn new(fixture_directory: PathBuf) -> Self {
        Self {
            fixture_directory,
            next_inspection_id: 1,
            inspections: BTreeMap::new(),
        }
    }

    /// Opens the pre-created development fixture and returns its first page.
    /// No caller can supply another path through this API.
    pub fn open_fixture(
        &mut self,
        limit: usize,
    ) -> Result<DevelopmentRecordingInspectionStarted, DevelopmentRecordingInspectionError> {
        if !self.fixture_directory.is_dir() {
            return Err(DevelopmentRecordingInspectionError::FixtureUnavailable);
        }
        let analysis = LocalRecordingAnalysis::open(self.fixture_directory.clone())
            .map_err(DevelopmentRecordingInspectionError::Analysis)?;
        let page = analysis
            .page(None, limit)
            .map_err(DevelopmentRecordingInspectionError::Analysis)?;
        let inspection_id = DevelopmentRecordingInspectionId(self.next_inspection_id);
        self.next_inspection_id = self
            .next_inspection_id
            .checked_add(1)
            .ok_or(DevelopmentRecordingInspectionError::IdExhausted)?;
        self.inspections.insert(
            inspection_id,
            DevelopmentRecordingInspection {
                analysis,
                next_cursor: page.next_cursor(),
            },
        );
        while self.inspections.len() > MAX_DEVELOPMENT_RECORDING_INSPECTIONS {
            let oldest = *self
                .inspections
                .first_key_value()
                .expect("a non-empty inspection map has an oldest key")
                .0;
            self.inspections.remove(&oldest);
        }
        Ok(DevelopmentRecordingInspectionStarted {
            inspection_id,
            page,
        })
    }

    /// Continues one application-owned inspection through its private cursor.
    pub fn next_page(
        &mut self,
        inspection_id: DevelopmentRecordingInspectionId,
        limit: usize,
    ) -> Result<LocalRecordingAnalysisPage, DevelopmentRecordingInspectionError> {
        let inspection = self
            .inspections
            .get_mut(&inspection_id)
            .ok_or(DevelopmentRecordingInspectionError::UnknownInspection { inspection_id })?;
        let page = inspection
            .analysis
            .page(inspection.next_cursor, limit)
            .map_err(DevelopmentRecordingInspectionError::Analysis)?;
        inspection.next_cursor = page.next_cursor();
        Ok(page)
    }

    /// Parses a nonzero opaque presentation token; existence is checked by
    /// [`Self::next_page`]. It deliberately exposes no file/cursor token.
    #[must_use]
    pub const fn inspection_id_from_token(value: u64) -> Option<DevelopmentRecordingInspectionId> {
        if value == 0 {
            None
        } else {
            Some(DevelopmentRecordingInspectionId(value))
        }
    }
}

/// Failure while using the fixed development recording fixture.
#[derive(Debug)]
pub enum DevelopmentRecordingInspectionError {
    /// The configured development fixture directory has not been prepared.
    FixtureUnavailable,
    /// Existing private-reader/application validation failed.
    Analysis(LocalRecordingAnalysisError),
    /// An unknown or evicted opaque inspection ID was requested.
    UnknownInspection {
        /// The rejected opaque ID.
        inspection_id: DevelopmentRecordingInspectionId,
    },
    /// The finite opaque ID space was exhausted.
    IdExhausted,
}

impl fmt::Display for DevelopmentRecordingInspectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FixtureUnavailable => write!(
                formatter,
                "development recording fixture is absent; create the fixed private-v1 demo with the documented CLI command"
            ),
            Self::Analysis(error) => write!(formatter, "recording inspection failed: {error}"),
            Self::UnknownInspection { inspection_id } => write!(
                formatter,
                "unknown or expired development recording inspection {}",
                inspection_id.value()
            ),
            Self::IdExhausted => write!(
                formatter,
                "development recording inspection ID space exhausted"
            ),
        }
    }
}

impl Error for DevelopmentRecordingInspectionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Analysis(error) => Some(error),
            Self::FixtureUnavailable | Self::UnknownInspection { .. } | Self::IdExhausted => None,
        }
    }
}

/// Failure while asking for local historical evidence.
#[derive(Debug)]
pub enum LocalRecordingAnalysisError {
    Reader(LocalRecordingReadError),
    InvalidLimit,
    ForeignCursor,
    ScopeExhausted,
}

impl fmt::Display for LocalRecordingAnalysisError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reader(error) => write!(formatter, "local recording inspection failed: {error}"),
            Self::InvalidLimit => write!(
                formatter,
                "analysis page limit must be 1 through {MAX_RECORDING_ANALYSIS_PAGE_FACTS}"
            ),
            Self::ForeignCursor => write!(
                formatter,
                "recording cursor belongs to a different inspection"
            ),
            Self::ScopeExhausted => write!(formatter, "recording inspection scope exhausted"),
        }
    }
}

impl Error for LocalRecordingAnalysisError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Reader(error) => Some(error),
            _ => None,
        }
    }
}

pub use motor_dbc_trace::{
    MOTOR_V1_COMMAND_DBC_REVISION, MotorDbcSignalCatalogEntry, MotorDbcTraceDecode,
    MotorDbcTraceError, MotorDbcTraceObservation, MotorDbcTracePage, query_motor_v1_dbc_trace,
};
pub use motor_trace::{
    MAX_MOTOR_TRACE_PAGE_ROWS, MotorTraceCursor, MotorTraceObservation, MotorTracePage,
    MotorTraceQuery, MotorTraceQueryError, MotorV1TraceDecode, query_motor_v1_trace,
};

/// Virtual duration used by Cansim's built-in initial motor demonstration.
pub const MOTOR_DEMO_DURATION_NANOS: u64 = 1_000_000_000;

/// Runs a small virtual Classic-CAN plus CAN-FD recording attempt into a new
/// private local directory, then verifies its terminal metadata through the
/// local recovery boundary. It does not read back facts or replay them.
pub fn run_recording_demo(
    directory: impl AsRef<Path>,
) -> Result<RecordingDemoReport, RecordingDemoError> {
    let mut session = VirtualCanSession::new();
    let endpoint = CanEndpointId::new(0x7d0);
    let sender = VirtualActorId::new(0x7d1);
    session
        .add_bus(endpoint)
        .map_err(RecordingDemoError::Session)?;
    let mut recording = LocalVirtualRecording::create(
        &mut session,
        directory.as_ref().to_path_buf(),
        RecordingId::new(1),
        VirtualCaptureProfile::ClassicAndCanFd,
        VirtualRecordingCapacity::new(8, 1024).expect("fixed recording demo capacity is valid"),
    )
    .map_err(RecordingDemoError::Start)?;
    recording
        .drain(&mut session)
        .map_err(RecordingDemoError::Write)?;
    recording
        .transmit(
            &mut session,
            endpoint,
            sender,
            CanFrame::classic_data(
                CanIdentifier::standard(0x321).expect("fixed ID is valid"),
                &[1, 2, 3],
            )
            .expect("fixed Classic frame is valid"),
        )
        .map_err(RecordingDemoError::Write)?;
    recording
        .drain(&mut session)
        .map_err(RecordingDemoError::Write)?;
    recording
        .transmit(
            &mut session,
            endpoint,
            sender,
            CanFrame::fd_data(
                CanIdentifier::extended(0x18ff_50aa).expect("fixed ID is valid"),
                &[0x10; 16],
                CanFdFlags::new(true, ErrorStateIndicator::ErrorActive),
            )
            .expect("fixed CAN-FD frame is valid"),
        )
        .map_err(RecordingDemoError::Write)?;
    recording
        .drain(&mut session)
        .map_err(RecordingDemoError::Write)?;
    let finalization = recording
        .finalize(&mut session)
        .map_err(RecordingDemoError::Finalize)?;
    let recovery = recover(directory).map_err(RecordingDemoError::Recover)?;
    let (recording_id, final_sequence, fact_count) = match (finalization, recovery) {
        (
            LocalRecordingFinalization::FileSyncAllSucceeded {
                recording_id,
                final_sequence,
                fact_count,
            },
            LocalRecordingRecovery::Finalized {
                recording_id: recovered_id,
                final_sequence: recovered_sequence,
                fact_count: recovered_count,
                ..
            },
        ) if recording_id == recovered_id
            && final_sequence == recovered_sequence
            && fact_count == recovered_count =>
        {
            (recording_id.value(), final_sequence, fact_count)
        }
        _ => return Err(RecordingDemoError::RecoveryDidNotMatchFinalization),
    };
    Ok(RecordingDemoReport {
        recording_id,
        final_sequence,
        fact_count,
    })
}

/// Compact result of the virtual durable-recording CLI demo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordingDemoReport {
    recording_id: u64,
    final_sequence: u64,
    fact_count: u64,
}

impl RecordingDemoReport {
    #[must_use]
    pub const fn recording_id(self) -> u64 {
        self.recording_id
    }
    #[must_use]
    pub const fn final_sequence(self) -> u64 {
        self.final_sequence
    }
    #[must_use]
    pub const fn fact_count(self) -> u64 {
        self.fact_count
    }
}

/// Failure while composing the fixed virtual recording demonstration.
#[derive(Debug)]
pub enum RecordingDemoError {
    Session(cansim_core::VirtualCanSessionError),
    Start(LocalRecordingStartError),
    Write(LocalRecordingError),
    Finalize(LocalRecordingFinalizeError),
    Recover(cansim_recording_local::LocalRecoveryError),
    RecoveryDidNotMatchFinalization,
}

impl fmt::Display for RecordingDemoError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "virtual recording demo failed: {self:?}")
    }
}

impl Error for RecordingDemoError {}

/// Runs the default all-virtual forward motor tracer demonstration.
///
/// The controller sends one enabled 100% forward Classic-CAN command at time
/// zero. The scenario advances to one virtual second and returns a structured
/// report of the final mechanics plus every observed command/status frame.
pub fn run_motor_demo() -> Result<MotorDemoReport, MotorDemoError> {
    run_motor_demo_preset(MotorDemoPreset::Forward)
}

/// Runs one named, deterministic virtual motor demonstration preset.
///
/// Presets are deliberately application-owned examples rather than a general
/// panel or scripting API. They exercise the same virtual transport and
/// produce the same presentation-neutral report as the default demonstration.
pub fn run_motor_demo_preset(preset: MotorDemoPreset) -> Result<MotorDemoReport, MotorDemoError> {
    MotorDemoSession::start(preset)?.report()
}

/// A completed, deterministic virtual motor demonstration session.
///
/// The session owns the fixture scenario so a presentation adapter can request
/// bounded, passive observation pages without reaching into the domain journal.
/// It is not a general session registry, workspace, recorder, or live runtime.
pub struct MotorDemoSession {
    preset: MotorDemoPreset,
    scenario: MotorScenario,
}

impl MotorDemoSession {
    /// Builds and deterministically completes one named virtual motor preset.
    pub fn start(preset: MotorDemoPreset) -> Result<Self, MotorDemoError> {
        Ok(Self {
            preset,
            scenario: build_motor_demo_scenario(preset)?,
        })
    }

    /// Returns the fixed preset that produced this virtual session.
    #[must_use]
    pub const fn preset(&self) -> MotorDemoPreset {
        self.preset
    }

    /// Returns compact completed-session data without projecting trace rows.
    #[must_use]
    pub fn summary(&self) -> MotorDemoSessionSummary {
        let state = self.scenario.motor_state();
        MotorDemoSessionSummary {
            preset: self.preset,
            duration_nanos: MOTOR_DEMO_DURATION_NANOS,
            final_state: MotorDemoMotorState {
                position_ticks: state.position_ticks(),
                moving: state.moving(),
                direction: state.direction(),
                at_min_end_stop: state.at_min_end_stop(),
                at_max_end_stop: state.at_max_end_stop(),
            },
        }
    }

    /// Returns the completed scenario's presentation-neutral tutorial report.
    pub fn report(&self) -> Result<MotorDemoReport, MotorDemoError> {
        let trace_rows = self
            .scenario
            .journal()
            .entries()
            .iter()
            .filter_map(|entry| match entry.payload() {
                CanJournalPayload::FrameObserved(observation) => Some(
                    MotorDemoTraceRow::from_observation(entry.at().as_nanos(), observation),
                ),
                CanJournalPayload::RecordingStarted(_)
                | CanJournalPayload::RecordingBackpressureChanged(_)
                | CanJournalPayload::RecordingWriteFailed(_)
                | CanJournalPayload::RecordingPersistenceGap(_)
                | CanJournalPayload::TransmitIntent(_)
                | CanJournalPayload::TransmitAccepted(_)
                | CanJournalPayload::TransmitRejected(_)
                | CanJournalPayload::TransmitCompleted(_) => None,
            })
            .collect::<Result<Vec<_>, _>>()?;
        let summary = self.summary();

        Ok(MotorDemoReport {
            preset: summary.preset,
            duration_nanos: summary.duration_nanos,
            final_state: summary.final_state,
            trace_rows,
        })
    }

    /// Reads a bounded raw-observation page without changing this session.
    #[must_use]
    pub fn query_trace(&self, query: MotorTraceQuery) -> MotorTracePage {
        query_motor_v1_trace(&self.scenario, query)
    }

    /// Reads latest raw identities/counts at this completed session's virtual
    /// time, independently of which trace pages a presentation has loaded.
    pub fn latest_messages(
        &self,
        limit: usize,
    ) -> Result<VirtualLatestMessageSnapshot, VirtualLatestMessageError> {
        query_virtual_latest_messages(self.scenario.journal(), self.scenario.now(), limit)
    }

    /// Reads a bounded raw-observation page with the Cansim-owned embedded DBC
    /// projection. It remains a passive view of this completed virtual session.
    pub fn query_dbc_trace(
        &self,
        query: MotorTraceQuery,
    ) -> Result<MotorDbcTracePage, MotorDbcTraceError> {
        query_motor_v1_dbc_trace(&self.scenario, query)
    }
}

/// Compact completed-session data for a desktop or automation presentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorDemoSessionSummary {
    preset: MotorDemoPreset,
    duration_nanos: u64,
    final_state: MotorDemoMotorState,
}

impl MotorDemoSessionSummary {
    /// Returns the fixed input preset used to produce this session.
    #[must_use]
    pub const fn preset(self) -> MotorDemoPreset {
        self.preset
    }

    /// Returns the explicit virtual duration completed by this session.
    #[must_use]
    pub const fn duration_nanos(self) -> u64 {
        self.duration_nanos
    }

    /// Returns the final effective mechanical state.
    #[must_use]
    pub const fn final_state(self) -> MotorDemoMotorState {
        self.final_state
    }
}

/// Opaque application-owned identity for one completed motor demonstration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MotorDemoSessionId(u64);

impl MotorDemoSessionId {
    /// Returns this ID only for a typed external continuation request.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// One started motor session and its compact summary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorDemoSessionStarted {
    session_id: MotorDemoSessionId,
    summary: MotorDemoSessionSummary,
}

impl MotorDemoSessionStarted {
    /// Returns the opaque handle required to continue this session's trace.
    #[must_use]
    pub const fn session_id(self) -> MotorDemoSessionId {
        self.session_id
    }

    /// Returns compact completed-session data without raw trace projection.
    #[must_use]
    pub const fn summary(self) -> MotorDemoSessionSummary {
        self.summary
    }
}

/// Application-owned fixed-demo session service for the desktop tracer probe.
///
/// The service bounds retained completed sessions and stores trace continuation
/// state beside the session. A presentation adapter supplies the opaque ID; it
/// cannot replace or page another session through ambient global state.
pub struct MotorDemoWorkspace {
    next_session_id: u64,
    sessions: BTreeMap<MotorDemoSessionId, MotorDemoWorkspaceSession>,
}

struct MotorDemoWorkspaceSession {
    session: MotorDemoSession,
    next_cursor: Option<MotorTraceCursor>,
    next_dbc_cursor: Option<MotorTraceCursor>,
}

const MAX_RETAINED_MOTOR_DEMO_SESSIONS: usize = 8;

impl Default for MotorDemoWorkspace {
    fn default() -> Self {
        Self {
            next_session_id: 1,
            sessions: BTreeMap::new(),
        }
    }
}

impl MotorDemoWorkspace {
    /// Parses a decimal continuation token without asserting that it exists.
    ///
    /// Existence is checked by [`Self::next_trace_page`]; zero is reserved so
    /// a malformed/default UI token cannot name a started session.
    #[must_use]
    pub const fn session_id_from_token(value: u64) -> Option<MotorDemoSessionId> {
        if value == 0 {
            None
        } else {
            Some(MotorDemoSessionId(value))
        }
    }

    /// Starts a bounded completed virtual demo session and returns its handle.
    pub fn start(
        &mut self,
        preset: MotorDemoPreset,
    ) -> Result<MotorDemoSessionStarted, MotorDemoWorkspaceError> {
        let session = MotorDemoSession::start(preset).map_err(MotorDemoWorkspaceError::Start)?;
        let summary = session.summary();
        let session_id = MotorDemoSessionId(self.next_session_id);
        self.next_session_id = self
            .next_session_id
            .checked_add(1)
            .ok_or(MotorDemoWorkspaceError::SessionIdExhausted)?;
        self.sessions.insert(
            session_id,
            MotorDemoWorkspaceSession {
                session,
                next_cursor: None,
                next_dbc_cursor: None,
            },
        );
        while self.sessions.len() > MAX_RETAINED_MOTOR_DEMO_SESSIONS {
            let oldest = *self.sessions.first_key_value().expect("non-empty map").0;
            self.sessions.remove(&oldest);
        }

        Ok(MotorDemoSessionStarted {
            session_id,
            summary,
        })
    }

    /// Reads a selected completed session without consuming either trace cursor.
    pub fn latest_messages(
        &self,
        session_id: MotorDemoSessionId,
        limit: usize,
    ) -> Result<VirtualLatestMessageSnapshot, MotorDemoWorkspaceError> {
        self.sessions
            .get(&session_id)
            .ok_or(MotorDemoWorkspaceError::UnknownSession { session_id })?
            .session
            .latest_messages(limit)
            .map_err(MotorDemoWorkspaceError::LatestMessages)
    }

    /// Continues one identified completed session's bounded observation view.
    pub fn next_trace_page(
        &mut self,
        session_id: MotorDemoSessionId,
        limit: usize,
    ) -> Result<MotorTracePage, MotorDemoWorkspaceError> {
        let session = self
            .sessions
            .get_mut(&session_id)
            .ok_or(MotorDemoWorkspaceError::UnknownSession { session_id })?;
        let query = match session.next_cursor {
            Some(cursor) => MotorTraceQuery::after(cursor, limit),
            None => MotorTraceQuery::first(limit),
        }
        .map_err(MotorDemoWorkspaceError::TraceQuery)?;
        let page = session.session.query_trace(query);
        session.next_cursor = Some(page.next_cursor());
        Ok(page)
    }

    /// Continues one identified completed session as raw evidence plus the
    /// fixed embedded DBC projection. Its bounded cursor is distinct from the
    /// raw-trace cursor so opening one read-only projection cannot silently
    /// consume observations from the other.
    pub fn next_dbc_trace_page(
        &mut self,
        session_id: MotorDemoSessionId,
        limit: usize,
    ) -> Result<MotorDbcTracePage, MotorDemoWorkspaceError> {
        let session = self
            .sessions
            .get_mut(&session_id)
            .ok_or(MotorDemoWorkspaceError::UnknownSession { session_id })?;
        let query = match session.next_dbc_cursor {
            Some(cursor) => MotorTraceQuery::after(cursor, limit),
            None => MotorTraceQuery::first(limit),
        }
        .map_err(MotorDemoWorkspaceError::TraceQuery)?;
        let page = session
            .session
            .query_dbc_trace(query)
            .map_err(MotorDemoWorkspaceError::DbcTrace)?;
        session.next_dbc_cursor = Some(page.next_cursor());
        Ok(page)
    }
}

/// Errors from the application-owned completed-demo session service.
#[derive(Debug)]
pub enum MotorDemoWorkspaceError {
    /// A fixed virtual preset could not build or complete.
    Start(MotorDemoError),
    /// The requested completed-session handle is absent or has been evicted.
    UnknownSession { session_id: MotorDemoSessionId },
    /// The bounded trace page request was invalid.
    TraceQuery(MotorTraceQueryError),
    /// The built-in DBC profile could not be decoded into a passive projection.
    DbcTrace(MotorDbcTraceError),
    /// The passive latest-message request was invalid.
    LatestMessages(VirtualLatestMessageError),
    /// The finite opaque session-handle space was exhausted.
    SessionIdExhausted,
}

impl fmt::Display for MotorDemoWorkspaceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Start(error) => write!(formatter, "could not start virtual motor demo: {error}"),
            Self::UnknownSession { session_id } => write!(
                formatter,
                "unknown or expired virtual motor session {}",
                session_id.value()
            ),
            Self::TraceQuery(error) => {
                write!(formatter, "virtual motor trace query error: {error}")
            }
            Self::DbcTrace(error) => write!(formatter, "virtual motor DBC trace failed: {error}"),
            Self::LatestMessages(error) => {
                write!(formatter, "virtual latest-message query failed: {error}")
            }
            Self::SessionIdExhausted => {
                write!(formatter, "virtual motor session ID space exhausted")
            }
        }
    }
}

impl Error for MotorDemoWorkspaceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Start(error) => Some(error),
            Self::TraceQuery(error) => Some(error),
            Self::DbcTrace(error) => Some(error),
            Self::LatestMessages(error) => Some(error),
            Self::UnknownSession { .. } | Self::SessionIdExhausted => None,
        }
    }
}

/*
 * The fixed presets remain application-owned examples. A future general panel
 * or scripting lane must use its own configuration and safety contract rather
 * than extending this completed tutorial session with arbitrary commands.
 */
fn build_motor_demo_scenario(preset: MotorDemoPreset) -> Result<MotorScenario, MotorDemoError> {
    let mut scenario = MotorScenario::new();
    match preset {
        MotorDemoPreset::Forward => {
            scenario.send_controller_command(built_in_command(
                true,
                MotorDirection::Forward,
                100,
            ))?;
        }
        MotorDemoPreset::ForwardStopReverse => {
            scenario.send_controller_command(built_in_command(
                true,
                MotorDirection::Forward,
                100,
            ))?;
            scenario.advance_to(VirtualInstant::from_nanos(400_000_000))?;
            scenario.send_controller_command(built_in_command(false, MotorDirection::Stop, 0))?;
            scenario.advance_to(VirtualInstant::from_nanos(700_000_000))?;
            scenario.send_controller_command(built_in_command(
                true,
                MotorDirection::Reverse,
                100,
            ))?;
        }
    }
    scenario.advance_to(VirtualInstant::from_nanos(MOTOR_DEMO_DURATION_NANOS))?;

    Ok(scenario)
}

fn built_in_command(enabled: bool, direction: MotorDirection, speed_percent: u8) -> MotorCommand {
    MotorCommand::new(enabled, direction, speed_percent)
        .expect("the built-in motor demo command is valid")
}

/// One deliberately small, named virtual motor input sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorDemoPreset {
    /// One enabled 100% forward command at virtual time zero.
    Forward,
    /// Forward at zero, disabled stop at 400 ms, then reverse at 700 ms.
    ForwardStopReverse,
}

impl MotorDemoPreset {
    /// Returns the stable CLI token for this built-in preset.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Forward => "forward",
            Self::ForwardStopReverse => "forward-stop-reverse",
        }
    }

    /// Returns a concise, user-visible description of the fixed sequence.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::Forward => "enabled forward at 100 percent",
            Self::ForwardStopReverse => "forward at 0 ms; stop at 400 ms; reverse at 700 ms",
        }
    }

    /// Parses a stable built-in preset token.
    #[must_use]
    pub fn from_token(token: &str) -> Option<Self> {
        match token {
            "forward" => Some(Self::Forward),
            "forward-stop-reverse" => Some(Self::ForwardStopReverse),
            _ => None,
        }
    }
}

/// A structured result for the built-in virtual motor tracer demonstration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorDemoReport {
    preset: MotorDemoPreset,
    duration_nanos: u64,
    final_state: MotorDemoMotorState,
    trace_rows: Vec<MotorDemoTraceRow>,
}

impl MotorDemoReport {
    /// Returns the fixed input preset used to produce this report.
    #[must_use]
    pub const fn preset(&self) -> MotorDemoPreset {
        self.preset
    }

    /// Returns the explicit virtual duration advanced by the demonstration.
    #[must_use]
    pub const fn duration_nanos(&self) -> u64 {
        self.duration_nanos
    }

    /// Returns the final effective mechanical state.
    #[must_use]
    pub const fn final_state(&self) -> MotorDemoMotorState {
        self.final_state
    }

    /// Returns command and status observations in canonical trace order.
    #[must_use]
    pub fn trace_rows(&self) -> &[MotorDemoTraceRow] {
        &self.trace_rows
    }
}

/// Presentation-neutral final motor state returned by the demo application
/// operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorDemoMotorState {
    position_ticks: u16,
    moving: bool,
    direction: MotorDirection,
    at_min_end_stop: bool,
    at_max_end_stop: bool,
}

impl MotorDemoMotorState {
    /// Returns the floored published mechanical position.
    #[must_use]
    pub const fn position_ticks(self) -> u16 {
        self.position_ticks
    }

    /// Returns whether the motor was physically moving after the demo.
    #[must_use]
    pub const fn moving(self) -> bool {
        self.moving
    }

    /// Returns the effective physical direction after the demo.
    #[must_use]
    pub const fn direction(self) -> MotorDirection {
        self.direction
    }

    /// Returns whether the final state is at the minimum end stop.
    #[must_use]
    pub const fn at_min_end_stop(self) -> bool {
        self.at_min_end_stop
    }

    /// Returns whether the final state is at the maximum end stop.
    #[must_use]
    pub const fn at_max_end_stop(self) -> bool {
        self.at_max_end_stop
    }
}

/// One raw-and-decoded trace row returned by the built-in motor demonstration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorDemoTraceRow {
    at_nanos: u64,
    identifier: u32,
    raw_form: MotorDemoRawFrameForm,
    raw_payload: Box<[u8]>,
    kind: MotorDemoTraceKind,
}

impl MotorDemoTraceRow {
    fn from_observation(
        at_nanos: u64,
        observation: &CanFrameObserved,
    ) -> Result<Self, MotorDemoError> {
        let identifier = observation.frame().identifier().raw();
        let kind = match identifier {
            MOTOR_COMMAND_ID => match decode_motor_command(observation.frame()) {
                MotorCommandFrameDisposition::Accepted(command) => {
                    MotorDemoTraceKind::Command(MotorDemoCommand {
                        enabled: command.enabled(),
                        direction: command.direction(),
                        speed_percent: command.speed_percent(),
                    })
                }
                disposition => {
                    return Err(MotorDemoError::UnexpectedMotorCommandDisposition { disposition });
                }
            },
            MOTOR_STATUS_FD_ID => {
                let status = decode_motor_status(observation.frame())?;
                MotorDemoTraceKind::Status(MotorDemoStatus {
                    position_ticks: status.position_ticks(),
                    moving: status.moving(),
                    direction: status.direction(),
                    speed_percent: status.speed_percent(),
                    at_min_end_stop: status.at_min_end_stop(),
                    at_max_end_stop: status.at_max_end_stop(),
                    rolling_counter: status.rolling_counter(),
                })
            }
            _ => return Err(MotorDemoError::UnexpectedTraceIdentifier { identifier }),
        };
        let raw_form = match observation.frame().form() {
            CanFrameForm::ClassicData => MotorDemoRawFrameForm::ClassicCanData,
            CanFrameForm::FdData => MotorDemoRawFrameForm::CanFdData,
            actual => return Err(MotorDemoError::UnexpectedTraceFrameForm { actual }),
        };
        let raw_payload = observation
            .frame()
            .payload()
            .ok_or(MotorDemoError::UnexpectedPayloadlessTraceFrame { identifier })?
            .into();

        Ok(Self {
            at_nanos,
            identifier,
            raw_form,
            raw_payload,
            kind,
        })
    }

    /// Returns the virtual timestamp of this observation in nanoseconds.
    #[must_use]
    pub const fn at_nanos(&self) -> u64 {
        self.at_nanos
    }

    /// Returns the raw standard CAN identifier used by this fixture row.
    #[must_use]
    pub const fn identifier(&self) -> u32 {
        self.identifier
    }

    /// Returns the original validated raw frame form.
    #[must_use]
    pub const fn raw_form(&self) -> MotorDemoRawFrameForm {
        self.raw_form
    }

    /// Returns the exact immutable raw CAN payload bytes.
    #[must_use]
    pub fn raw_payload(&self) -> &[u8] {
        &self.raw_payload
    }

    /// Returns the decoded, fixture-local row meaning.
    #[must_use]
    pub const fn kind(&self) -> &MotorDemoTraceKind {
        &self.kind
    }
}

/// Raw CAN frame form represented in the closed built-in demo trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorDemoRawFrameForm {
    /// A Classic CAN data frame.
    ClassicCanData,
    /// A CAN FD data frame.
    CanFdData,
}

/// Decoded meaning for one motor-demo trace row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorDemoTraceKind {
    /// A Classic-CAN controller command.
    Command(MotorDemoCommand),
    /// A CAN-FD motor status publication.
    Status(MotorDemoStatus),
}

/// Decoded logical fields of the Classic-CAN motor command row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorDemoCommand {
    enabled: bool,
    direction: MotorDirection,
    speed_percent: u8,
}

impl MotorDemoCommand {
    /// Returns the decoded command enable bit.
    #[must_use]
    pub const fn enabled(self) -> bool {
        self.enabled
    }

    /// Returns the decoded requested direction.
    #[must_use]
    pub const fn direction(self) -> MotorDirection {
        self.direction
    }

    /// Returns the decoded requested speed percentage.
    #[must_use]
    pub const fn speed_percent(self) -> u8 {
        self.speed_percent
    }
}

/// Decoded logical fields of the CAN-FD motor-status row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorDemoStatus {
    position_ticks: u16,
    moving: bool,
    direction: MotorDirection,
    speed_percent: u8,
    at_min_end_stop: bool,
    at_max_end_stop: bool,
    rolling_counter: u8,
}

impl MotorDemoStatus {
    /// Returns the decoded published position.
    #[must_use]
    pub const fn position_ticks(self) -> u16 {
        self.position_ticks
    }

    /// Returns whether the motor was physically moving when published.
    #[must_use]
    pub const fn moving(self) -> bool {
        self.moving
    }

    /// Returns the effective physical direction when published.
    #[must_use]
    pub const fn direction(self) -> MotorDirection {
        self.direction
    }

    /// Returns the effective published speed percentage.
    #[must_use]
    pub const fn speed_percent(self) -> u8 {
        self.speed_percent
    }

    /// Returns the minimum end-stop indicator.
    #[must_use]
    pub const fn at_min_end_stop(self) -> bool {
        self.at_min_end_stop
    }

    /// Returns the maximum end-stop indicator.
    #[must_use]
    pub const fn at_max_end_stop(self) -> bool {
        self.at_max_end_stop
    }

    /// Returns the decoded eight-bit rolling counter.
    #[must_use]
    pub const fn rolling_counter(self) -> u8 {
        self.rolling_counter
    }
}

/// A failure while building the known-good built-in motor demo report.
#[derive(Debug)]
pub enum MotorDemoError {
    /// The deterministic virtual scenario could not advance or transmit.
    Scenario(MotorScenarioError),
    /// A trace row using the command identifier failed fixture decoding.
    UnexpectedMotorCommandDisposition {
        /// The unexpected fixture decoder result.
        disposition: MotorCommandFrameDisposition,
    },
    /// A trace row using the status identifier failed fixture decoding.
    Status(MotorStatusFrameError),
    /// The closed built-in demo produced a frame outside its two known IDs.
    UnexpectedTraceIdentifier {
        /// The raw unrecognized identifier.
        identifier: u32,
    },
    /// The closed built-in demo produced a raw frame form it does not expose.
    UnexpectedTraceFrameForm {
        /// The unexpected raw CAN frame form.
        actual: CanFrameForm,
    },
    /// The closed built-in demo produced a payloadless frame observation.
    UnexpectedPayloadlessTraceFrame {
        /// The raw identifier on the invalid observation.
        identifier: u32,
    },
}

impl fmt::Display for MotorDemoError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scenario(error) => write!(formatter, "motor demo scenario error: {error}"),
            Self::UnexpectedMotorCommandDisposition { disposition } => write!(
                formatter,
                "built-in motor demo produced an unexpected command decode result: {disposition:?}"
            ),
            Self::Status(error) => write!(formatter, "motor demo status decode error: {error}"),
            Self::UnexpectedTraceIdentifier { identifier } => write!(
                formatter,
                "built-in motor demo produced unexpected CAN identifier {identifier:#x}"
            ),
            Self::UnexpectedTraceFrameForm { actual } => write!(
                formatter,
                "built-in motor demo produced unexpected CAN frame form {actual:?}"
            ),
            Self::UnexpectedPayloadlessTraceFrame { identifier } => write!(
                formatter,
                "built-in motor demo produced payloadless CAN frame {identifier:#x}"
            ),
        }
    }
}

impl Error for MotorDemoError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Scenario(error) => Some(error),
            Self::Status(error) => Some(error),
            Self::UnexpectedMotorCommandDisposition { .. }
            | Self::UnexpectedTraceIdentifier { .. }
            | Self::UnexpectedTraceFrameForm { .. }
            | Self::UnexpectedPayloadlessTraceFrame { .. } => None,
        }
    }
}

impl From<MotorScenarioError> for MotorDemoError {
    fn from(error: MotorScenarioError) -> Self {
        Self::Scenario(error)
    }
}

impl From<MotorStatusFrameError> for MotorDemoError {
    fn from(error: MotorStatusFrameError) -> Self {
        Self::Status(error)
    }
}
mod background_duplex;
pub use background_duplex::{
    BackgroundMotorH2Owner, DuplexCommandContext, DuplexDispatchError, DuplexDispatchResult,
    DuplexOwnerError, DuplexSnapshot, DuplexSubmitError, MAX_DUPLEX_BATCH, MAX_DUPLEX_MAILBOX,
    MotorH2Command, MotorH2CommandTicket, MotorH2ConnectionHandle, MotorH2DuplexPort,
    MotorH2Intake,
};
pub use live_motor_h2::LiveMotorH2Reader;

pub use virtual_motor_project::{
    MotorProjectBinding, ProjectMotorResult, VirtualMotorProjectDefinition,
    VirtualMotorProjectReport, VirtualMotorProjectRun, bundled_two_motor_project,
};

mod configured_node_measurement;
pub use configured_node_measurement::{
    ConfiguredNodeDecision, ConfiguredNodeMeasurement, ConfiguredNodeObservation,
    ConfiguredNodeReceiver, ConfiguredNodeReport,
};

mod trace_interchange;
pub use trace_interchange::{
    CanTraceCodec, CanTraceExport, ImportedCanTrace, MAX_TRACE_FRAMES, MAX_TRACE_SOURCE_BYTES,
    ParsedCanTrace, TraceDirection, TraceLoss, TraceRecord, export_can_trace, inspect_can_trace,
};

pub use trace_interchange::{
    BinaryCanTraceCodec, BinaryCanTraceExport, TraceSource, export_binary_can_trace,
    inspect_binary_can_trace,
};

mod shared_configured_run;
pub use shared_configured_run::{ConfiguredRunOperation, ConfiguredRunScope, SharedConfiguredRun};

mod configured_scenario;
pub use configured_scenario::{
    ScenarioAssertion, ScenarioCheck, ScenarioReport, ScenarioStep, run_configured_scenario,
    validate_configured_scenario,
};

mod configured_history;
pub use configured_history::{
    ConfiguredHistoryFilter, ConfiguredHistoryPage, query_configured_history,
};

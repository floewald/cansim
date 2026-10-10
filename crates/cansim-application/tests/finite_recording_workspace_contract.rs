use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use cansim_application::{
    FinitePhysicalRecordingWorkspace, FiniteRecordingWorkspaceError, MAX_FINITE_RECORDING_ATTEMPTS,
    PhysicalStreamCaptureFailureKind, PhysicalStreamCaptureState, PhysicalStreamRecordingAnalysis,
    PhysicalStreamSourceFailure, RecordingStorageSettings,
};
use cansim_core::{
    AdapterId, CanCapturePoint, CanFdFlags, CanFrame, CanIdentifier, ErrorStateIndicator,
};
use cansim_physical::{
    DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayStreamSequence, HostDataLoss,
    HostDataLossReason, HostEventMetadata, HostReceiptTimeUs, PhysicalCanFrameObserved,
    PhysicalChannelId, PhysicalConfigEpoch, PhysicalDataLossQuantity, PhysicalEventMetadata,
    PhysicalGatewayEvent, PhysicalHistorySource, PhysicalTimeUs,
};

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cansim-finite-workspace-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn settings(&self, name: &str) -> RecordingStorageSettings {
        RecordingStorageSettings::resolve(self.0.join(name), None).unwrap()
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn source() -> PhysicalHistorySource {
    PhysicalHistorySource::FakeGatewayTest {
        adapter: AdapterId::new(1),
        channel: PhysicalChannelId::new(0),
    }
}
fn event(adapter: u64, fd: bool) -> PhysicalGatewayEvent {
    let metadata = PhysicalEventMetadata::new(
        AdapterId::new(adapter),
        PhysicalChannelId::new(0),
        GatewayBootId::new(7),
        PhysicalConfigEpoch::new(3),
        GatewayStreamSequence::new(11),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(123),
            DeviceTimestampProvenance::SoftwareReceive,
        ),
        HostReceiptTimeUs::new(456),
    );
    let frame = if fd {
        CanFrame::fd_data(
            CanIdentifier::extended(0x18ff50aa).unwrap(),
            &[0xaa; 64],
            CanFdFlags::new(true, ErrorStateIndicator::ErrorActive),
        )
        .unwrap()
    } else {
        CanFrame::classic_data(
            CanIdentifier::standard(0x101).unwrap(),
            &[125, 0, 0xd5, 2, 3, 1, 100, 0],
        )
        .unwrap()
    };
    PhysicalGatewayEvent::CanFrameObserved(
        PhysicalCanFrameObserved::new(metadata, CanCapturePoint::AdapterBusCapture, frame).unwrap(),
    )
}

#[test]
fn source_failure_is_owned_reopenable_and_does_not_block_an_explicit_new_attempt() {
    let directory = Directory::new();
    let settings = directory.settings("root");
    let mut owner = FinitePhysicalRecordingWorkspace::new("source_owner").unwrap();
    let mut foreign = FinitePhysicalRecordingWorkspace::new("other_owner").unwrap();
    let active = owner.start(&settings, source()).unwrap();
    let foreign_id = foreign.start(&settings, source()).unwrap().id();
    assert!(matches!(
        owner.fail_source(foreign_id, PhysicalStreamSourceFailure::Read),
        Err(FiniteRecordingWorkspaceError::UnknownAttempt)
    ));
    assert_eq!(owner.status(active.id()).unwrap(), active);
    owner.record(active.id(), event(1, false)).unwrap();
    owner.record(active.id(), event(1, true)).unwrap();
    let failed = owner
        .fail_source(active.id(), PhysicalStreamSourceFailure::Read)
        .unwrap();
    assert_eq!(failed.health().state, PhysicalStreamCaptureState::Failed);
    assert_eq!(
        failed.health().failure.unwrap().kind,
        PhysicalStreamCaptureFailureKind::Source(PhysicalStreamSourceFailure::Read)
    );
    assert_eq!(failed.health().coordinator.sink_accepted_facts, 2);
    assert!(owner.finish(active.id()).is_err());
    assert!(owner.stop(active.id()).is_err());
    assert!(owner.record(active.id(), event(1, false)).is_err());
    let prefix = owner.open_analysis(active.id()).unwrap();
    assert_eq!(prefix.facts()[0].event(), &event(1, false));
    assert_eq!(prefix.facts()[1].event(), &event(1, true));
    assert!(prefix.current_values().is_none());
    assert!(
        !failed
            .destination()
            .join("physical_stream_manifest.v1")
            .exists()
    );
    let next = owner.start(&settings, source()).unwrap();
    assert_ne!(next.id(), active.id());
    assert_eq!(owner.status(active.id()).unwrap(), failed);
    owner.stop(next.id()).unwrap();
    let stopped = owner.status(next.id()).unwrap();
    assert!(
        owner
            .fail_source(next.id(), PhysicalStreamSourceFailure::Read)
            .is_err()
    );
    assert_eq!(owner.status(next.id()).unwrap(), stopped);
    owner.finish(next.id()).unwrap();
    let finalized = owner.status(next.id()).unwrap();
    assert!(
        owner
            .fail_source(next.id(), PhysicalStreamSourceFailure::Read)
            .is_err()
    );
    assert_eq!(owner.status(next.id()).unwrap(), finalized);
}

#[test]
fn start_binds_destination_and_source_then_stop_finish_reopen_preserve_exact_facts() {
    let directory = Directory::new();
    let original = directory.settings("default");
    let changed = RecordingStorageSettings::resolve(
        original.default_directory(),
        directory.0.join("custom").to_str(),
    )
    .unwrap();
    let mut workspace = FinitePhysicalRecordingWorkspace::new("run_a").unwrap();
    assert!(!original.effective_directory().exists());
    let started = workspace.start(&original, source()).unwrap();
    let id = started.id();
    assert!(
        started
            .destination()
            .starts_with(original.effective_directory())
    );
    assert_eq!(
        started.health().state,
        PhysicalStreamCaptureState::Capturing
    );
    assert_eq!(started.health().coordinator.context.source, source());
    assert_eq!(
        started.health().coordinator.context.recording_id.value(),
        id.value()
    );
    for raw in [event(1, false), event(1, true)] {
        workspace.record(id, raw).unwrap();
    }
    assert!(matches!(
        workspace.open_analysis(id),
        Err(FiniteRecordingWorkspaceError::CaptureStillActive)
    ));
    workspace.stop(id).unwrap();
    assert_eq!(
        workspace.status(id).unwrap().health().state,
        PhysicalStreamCaptureState::Stopped
    );
    let prefix = workspace.open_analysis(id).unwrap();
    assert_eq!(prefix.facts().len(), 2);
    assert!(prefix.current_values().is_none());
    assert!(workspace.record(id, event(1, false)).is_err());
    assert!(matches!(
        workspace.start(&changed, source()),
        Err(FiniteRecordingWorkspaceError::UnfinishedAttempt)
    ));
    workspace.finish(id).unwrap();
    let analysis = workspace.open_analysis(id).unwrap();
    assert_eq!(analysis.facts()[0].event(), &event(1, false));
    assert_eq!(analysis.facts()[1].event(), &event(1, true));
    assert_eq!(analysis.source_history_exhausted(), None);
    assert_eq!(
        workspace.status(id).unwrap().destination(),
        started.destination()
    );
    let next = workspace.start(&changed, source()).unwrap();
    assert_ne!(next.id(), id);
    assert!(
        next.destination()
            .starts_with(changed.effective_directory())
    );
    assert_eq!(
        workspace.status(id).unwrap().health().state,
        PhysicalStreamCaptureState::Finalized
    );
}

#[test]
fn unfinished_and_capacity_refusals_do_not_create_output_or_evict_evidence() {
    let directory = Directory::new();
    let settings = directory.settings("root");
    let untouched = directory.settings("untouched");
    let mut workspace = FinitePhysicalRecordingWorkspace::new("bounded").unwrap();
    let first = workspace.start(&settings, source()).unwrap();
    assert!(matches!(
        workspace.start(&untouched, source()),
        Err(FiniteRecordingWorkspaceError::UnfinishedAttempt)
    ));
    assert!(matches!(
        workspace.forget(first.id()),
        Err(FiniteRecordingWorkspaceError::UnfinishedAttempt)
    ));
    assert!(!untouched.effective_directory().exists());
    workspace.stop(first.id()).unwrap();
    assert!(workspace.forget(first.id()).is_err());
    workspace.finish(first.id()).unwrap();
    for _ in 1..MAX_FINITE_RECORDING_ATTEMPTS {
        let attempt = workspace.start(&settings, source()).unwrap();
        workspace.finish(attempt.id()).unwrap();
    }
    assert_eq!(workspace.list().len(), MAX_FINITE_RECORDING_ATTEMPTS);
    assert!(matches!(
        workspace.start(&untouched, source()),
        Err(FiniteRecordingWorkspaceError::CapacityReached)
    ));
    assert!(!untouched.effective_directory().exists());
    workspace.forget(first.id()).unwrap();
    assert!(
        first.destination().exists(),
        "forget is metadata-only, never file deletion"
    );
    assert!(matches!(
        workspace.status(first.id()),
        Err(FiniteRecordingWorkspaceError::UnknownAttempt)
    ));
    assert!(PhysicalStreamRecordingAnalysis::open(first.destination()).is_ok());
    assert!(workspace.start(&untouched, source()).is_ok());
}

#[test]
fn foreign_handle_cannot_stop_record_finish_forget_or_reopen_another_workspace() {
    let directory = Directory::new();
    let settings = directory.settings("root");
    let mut own = FinitePhysicalRecordingWorkspace::new("own").unwrap();
    let mut other = FinitePhysicalRecordingWorkspace::new("other").unwrap();
    let original = own.start(&settings, source()).unwrap();
    let foreign = other.start(&settings, source()).unwrap().id();
    assert!(matches!(
        own.record(foreign, event(1, false)),
        Err(FiniteRecordingWorkspaceError::UnknownAttempt)
    ));
    assert!(own.stop(foreign).is_err());
    assert!(own.finish(foreign).is_err());
    assert!(own.forget(foreign).is_err());
    assert!(own.open_analysis(foreign).is_err());
    assert_eq!(own.status(original.id()).unwrap(), original);
    assert_eq!(own.list().len(), 1);
}

#[test]
fn failed_capture_keeps_health_and_prefix_while_a_new_attempt_can_start() {
    for storage_fault in [false, true] {
        let directory = Directory::new();
        let settings = directory.settings("root");
        let mut workspace = FinitePhysicalRecordingWorkspace::new("failure").unwrap();
        let started = workspace.start(&settings, source()).unwrap();
        workspace.record(started.id(), event(1, false)).unwrap();
        if storage_fault {
            std::fs::write(
                started
                    .destination()
                    .join("physical_stream_chunks")
                    .join("00000000000000000002.chunk.v1"),
                b"blocked",
            )
            .unwrap();
        }
        let error = workspace
            .record(
                started.id(),
                event(if storage_fault { 1 } else { 99 }, false),
            )
            .unwrap_err();
        assert_eq!(error.destination(), Some(started.destination()));
        let failed = workspace.status(started.id()).unwrap();
        assert_eq!(failed.health().state, PhysicalStreamCaptureState::Failed);
        assert!(workspace.finish(started.id()).is_err());
        assert!(workspace.record(started.id(), event(1, false)).is_err());
        assert_eq!(workspace.status(started.id()).unwrap(), failed);
        let prefix = workspace.open_analysis(started.id()).unwrap();
        assert_eq!(prefix.facts().len(), 1);
        assert!(prefix.current_values().is_none());
        assert!(
            workspace.start(&settings, source()).is_ok(),
            "application health, not raw coordinator Capturing, defines active ownership"
        );
        assert_eq!(workspace.status(started.id()).unwrap(), failed);
    }
}

#[test]
fn creation_errors_keep_recovery_path_and_never_overwrite_existing_artifacts() {
    let directory = Directory::new();
    let settings = directory.settings("root");
    std::fs::create_dir(settings.effective_directory()).unwrap();
    let destination = settings.effective_directory().join("recording-conflict-1");
    std::fs::create_dir(&destination).unwrap();
    std::fs::write(destination.join("user-data"), b"preserve").unwrap();
    let mut workspace = FinitePhysicalRecordingWorkspace::new("conflict").unwrap();
    let error = workspace.start(&settings, source()).unwrap_err();
    assert_eq!(error.destination(), Some(destination.as_path()));
    assert_eq!(
        std::fs::read(destination.join("user-data")).unwrap(),
        b"preserve"
    );
    assert!(workspace.list().is_empty());
    let root_file = directory.0.join("file-not-directory");
    std::fs::write(&root_file, b"unchanged").unwrap();
    let settings = RecordingStorageSettings::resolve(root_file.clone(), None).unwrap();
    let error = workspace.start(&settings, source()).unwrap_err();
    assert!(error.destination().unwrap().starts_with(&root_file));
    assert_eq!(std::fs::read(root_file).unwrap(), b"unchanged");
    assert!(workspace.list().is_empty());
}

#[test]
fn namespace_validation_prevents_path_escape_without_filesystem_work() {
    for invalid in [
        "",
        "../escape",
        "nested/name",
        "nested\\name",
        ".",
        "💾",
        &"a".repeat(65),
    ] {
        assert!(matches!(
            FinitePhysicalRecordingWorkspace::new(invalid),
            Err(FiniteRecordingWorkspaceError::InvalidNamespace)
        ));
    }
    assert!(FinitePhysicalRecordingWorkspace::new("safe_run-1").is_ok());
}

#[test]
fn complete_with_source_loss_and_drop_without_finish_do_not_invent_current_values() {
    let directory = Directory::new();
    let mut workspace = FinitePhysicalRecordingWorkspace::new("loss").unwrap();
    let started = workspace
        .start(&directory.settings("root"), source())
        .unwrap();
    let raw = event(1, false);
    let scope = raw.gateway_metadata().unwrap().scope();
    workspace.record(started.id(), raw).unwrap();
    let loss = PhysicalGatewayEvent::HostDataLoss(
        HostDataLoss::new(
            HostEventMetadata::new(Some(scope), HostReceiptTimeUs::new(457)),
            PhysicalDataLossQuantity::Unknown,
            HostDataLossReason::GatewaySequenceGap,
        )
        .unwrap(),
    );
    workspace.record(started.id(), loss.clone()).unwrap();
    workspace.finish(started.id()).unwrap();
    let analysis = workspace.open_analysis(started.id()).unwrap();
    assert_eq!(analysis.facts()[1].event(), &loss);
    assert!(analysis.current_values().is_none());
    assert_eq!(
        workspace.status(started.id()).unwrap().health().state,
        PhysicalStreamCaptureState::Finalized
    );
    let interrupted = workspace
        .start(&directory.settings("root"), source())
        .unwrap();
    workspace.record(interrupted.id(), event(1, false)).unwrap();
    drop(workspace);
    let prefix = PhysicalStreamRecordingAnalysis::open(interrupted.destination()).unwrap();
    assert_eq!(prefix.facts().len(), 1);
    assert!(prefix.current_values().is_none());
    assert!(
        !interrupted
            .destination()
            .join("physical_stream_manifest.v1")
            .exists()
    );
}

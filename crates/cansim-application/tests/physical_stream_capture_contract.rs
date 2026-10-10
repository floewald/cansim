use cansim_application::{
    MAX_PHYSICAL_STREAM_FACTS, PhysicalStreamCapture, PhysicalStreamCaptureFailureKind,
    PhysicalStreamCaptureOperation, PhysicalStreamCaptureState, PhysicalStreamRecordingAnalysis,
    PhysicalStreamSourceFailure,
};
use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanIdentifier, RecordingId};
use cansim_physical::recording::{
    PhysicalRecordingContext, PhysicalRecordingError, PhysicalRecordingFailure,
    PhysicalRecordingState,
};
use cansim_physical::{
    DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayStreamSequence, HostDataLoss,
    HostDataLossReason, HostEventMetadata, HostReceiptTimeUs, PhysicalCanFrameObserved,
    PhysicalChannelId, PhysicalConfigEpoch, PhysicalDataLossQuantity, PhysicalEventMetadata,
    PhysicalGatewayEvent, PhysicalHistorySource, PhysicalTimeUs,
};

struct Directory(std::path::PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Self(std::env::temp_dir().join(format!(
            "cansim-app-stream-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        )))
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn context() -> PhysicalRecordingContext {
    PhysicalRecordingContext {
        recording_id: RecordingId::new(1),
        source: PhysicalHistorySource::FakeGatewayTest {
            adapter: AdapterId::new(1),
            channel: PhysicalChannelId::new(0),
        },
    }
}
fn status(adapter: u64, sequence: u64) -> PhysicalGatewayEvent {
    let metadata = PhysicalEventMetadata::new(
        AdapterId::new(adapter),
        PhysicalChannelId::new(0),
        GatewayBootId::new(7),
        PhysicalConfigEpoch::new(3),
        GatewayStreamSequence::new(sequence),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(123),
            DeviceTimestampProvenance::SoftwareReceive,
        ),
        HostReceiptTimeUs::new(456),
    );
    let frame = CanFrame::classic_data(
        CanIdentifier::standard(0x101).unwrap(),
        &[0xee, 2, 0xd5, 2, 3, 1, 100, 0],
    )
    .unwrap();
    PhysicalGatewayEvent::CanFrameObserved(
        PhysicalCanFrameObserved::new(metadata, CanCapturePoint::AdapterBusCapture, frame).unwrap(),
    )
}

#[test]
fn source_failure_closes_intake_without_changing_acknowledged_prefix_or_finalizing() {
    for reason in [
        PhysicalStreamSourceFailure::Open,
        PhysicalStreamSourceFailure::Handshake,
        PhysicalStreamSourceFailure::Read,
    ] {
        for has_fact in [false, true] {
            let directory = Directory::new();
            let mut capture = PhysicalStreamCapture::create(&directory.0, context()).unwrap();
            if has_fact {
                capture.record(status(1, 10)).unwrap();
            }
            let before = capture.health().coordinator;
            capture.fail_source(reason).unwrap();
            let failed = capture.health();
            assert_eq!(failed.state, PhysicalStreamCaptureState::Failed);
            assert_eq!(
                failed.coordinator, before,
                "source failure is not a fabricated raw fact or sink write"
            );
            let failure = failed.failure.unwrap();
            assert_eq!(failure.operation, PhysicalStreamCaptureOperation::Source);
            assert_eq!(
                failure.kind,
                PhysicalStreamCaptureFailureKind::Source(reason)
            );
            assert!(capture.record(status(1, 11)).is_err());
            assert!(capture.stop().is_err());
            assert!(capture.finish().is_err());
            assert!(
                capture
                    .fail_source(PhysicalStreamSourceFailure::Read)
                    .is_err()
            );
            assert_eq!(capture.health(), failed);
            assert!(!directory.0.join("physical_stream_manifest.v1").exists());
            let prefix = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
            assert_eq!(prefix.facts().len(), usize::from(has_fact));
            if has_fact {
                assert_eq!(prefix.facts()[0].event(), &status(1, 10));
            }
            assert!(prefix.current_values().is_none());
        }
    }
}

#[test]
fn source_failure_cannot_relabel_closed_receipts_or_prior_storage_uncertainty() {
    for finalize in [false, true] {
        let directory = Directory::new();
        let mut capture = PhysicalStreamCapture::create(&directory.0, context()).unwrap();
        capture.record(status(1, 10)).unwrap();
        capture.stop().unwrap();
        if finalize {
            capture.finish().unwrap();
        }
        let closed = capture.health();
        assert!(
            capture
                .fail_source(PhysicalStreamSourceFailure::Read)
                .is_err()
        );
        assert_eq!(capture.health(), closed);
    }
    let directory = Directory::new();
    let mut capture = PhysicalStreamCapture::create(&directory.0, context()).unwrap();
    std::fs::write(
        directory
            .0
            .join("physical_stream_chunks")
            .join("00000000000000000001.chunk.v1"),
        b"blocked",
    )
    .unwrap();
    assert!(capture.record(status(1, 10)).is_err());
    let failed = capture.health();
    assert_eq!(
        failed.failure.unwrap().kind,
        PhysicalStreamCaptureFailureKind::WriterIndeterminate
    );
    assert!(
        capture
            .fail_source(PhysicalStreamSourceFailure::Read)
            .is_err()
    );
    assert_eq!(capture.health(), failed);
    assert!(!directory.0.join("physical_stream_manifest.v1").exists());
}

#[test]
fn accepted_facts_are_on_disk_before_finish_and_offline_projection_uses_existing_codec() {
    let directory = Directory::new();
    let mut capture = PhysicalStreamCapture::create(&directory.0, context()).unwrap();
    capture.record(status(1, 10)).unwrap();
    let prefix = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
    assert_eq!(prefix.facts()[0].event(), &status(1, 10));
    assert_eq!(prefix.samples().len(), 1);
    assert!(
        prefix.current_values().is_none(),
        "unclean tail cannot establish latest continuity"
    );
    capture.record(status(1, 11)).unwrap();
    capture.finish().unwrap();
    assert_eq!(capture.status().state, PhysicalRecordingState::Complete);
    let analysis = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
    assert_eq!(analysis.context(), context());
    assert_eq!(analysis.source_history_exhausted(), None);
    assert_eq!(
        analysis.current_values().unwrap().actual_position_ticks(),
        750
    );
    assert_eq!(
        analysis.current_values().unwrap().target_position_ticks(),
        725
    );
    let cursor = analysis.page(None, 1).unwrap().next_cursor().unwrap();
    assert_eq!(
        analysis.page(Some(cursor), 1).unwrap().facts()[0]
            .append_sequence()
            .value(),
        2
    );
    let other = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
    assert!(other.page(Some(cursor), 1).is_err());
    assert!(analysis.page(None, 257).is_err());
}

#[test]
fn foreign_admission_and_storage_errors_latch_capture_and_forbid_clean_finish() {
    for storage_fault in [false, true] {
        let directory = Directory::new();
        let mut capture = PhysicalStreamCapture::create(&directory.0, context()).unwrap();
        if storage_fault {
            std::fs::write(
                directory
                    .0
                    .join("physical_stream_chunks")
                    .join("00000000000000000001.chunk.v1"),
                b"blocked",
            )
            .unwrap();
        }
        assert!(
            capture
                .record(status(if storage_fault { 1 } else { 99 }, 10))
                .is_err()
        );
        assert!(capture.failed());
        assert!(capture.record(status(1, 11)).is_err());
        assert!(capture.finish().is_err());
        assert!(!directory.0.join("physical_stream_manifest.v1").exists());
    }
}

#[test]
fn interrupted_capture_and_corrupt_tail_preserve_samples_but_not_latest_value() {
    let directory = Directory::new();
    {
        let mut capture = PhysicalStreamCapture::create(&directory.0, context()).unwrap();
        capture.record(status(1, 10)).unwrap();
        capture.record(status(1, 11)).unwrap();
        // Drop models an intake failure/abort. Cleanup must not finish.
    }
    std::fs::write(
        directory
            .0
            .join("physical_stream_chunks")
            .join("00000000000000000002.chunk.v1"),
        b"partial",
    )
    .unwrap();
    let analysis = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
    assert_eq!(analysis.facts().len(), 1);
    assert_eq!(analysis.samples().len(), 1);
    assert!(analysis.current_values().is_none());
}

#[test]
fn finalized_source_loss_is_not_mistaken_for_recording_or_motor_success() {
    let directory = Directory::new();
    let mut capture = PhysicalStreamCapture::create(&directory.0, context()).unwrap();
    let status = status(1, 10);
    let scope = status.gateway_metadata().unwrap().scope();
    capture.record(status).unwrap();
    let loss = PhysicalGatewayEvent::HostDataLoss(
        HostDataLoss::new(
            HostEventMetadata::new(Some(scope), HostReceiptTimeUs::new(457)),
            PhysicalDataLossQuantity::Unknown,
            HostDataLossReason::GatewaySequenceGap,
        )
        .unwrap(),
    );
    capture.record(loss.clone()).unwrap();
    capture.finish().unwrap();
    assert_eq!(
        capture.health().state,
        PhysicalStreamCaptureState::Finalized
    );
    let analysis = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
    assert_eq!(analysis.facts()[1].event(), &loss);
    assert!(analysis.current_values().is_none());
    assert_eq!(analysis.samples().len(), 1);
}

#[test]
fn explicit_stop_closes_intake_but_only_finish_finalizes_the_artifact() {
    let directory = Directory::new();
    let mut capture = PhysicalStreamCapture::create(&directory.0, context()).unwrap();
    let initial = capture.health();
    assert_eq!(initial.state, PhysicalStreamCaptureState::Capturing);
    assert_eq!(initial.coordinator.context, context());
    assert_eq!(initial.fact_limit, MAX_PHYSICAL_STREAM_FACTS);
    assert_eq!(initial.coordinator.admitted_facts, 0);
    assert_eq!(initial.failure, None);

    capture.record(status(1, 10)).unwrap();
    capture.stop().unwrap();
    let stopped = capture.health();
    assert_eq!(stopped.state, PhysicalStreamCaptureState::Stopped);
    assert_eq!(stopped.coordinator.admitted_facts, 1);
    assert_eq!(stopped.coordinator.sink_accepted_facts, 1);
    assert_eq!(stopped.coordinator.pending_facts, 0);
    assert!(capture.record(status(1, 11)).is_err());
    assert!(capture.stop().is_err());
    assert_eq!(capture.health(), stopped);
    assert!(!directory.0.join("physical_stream_manifest.v1").exists());
    let prefix = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
    assert_eq!(prefix.facts().len(), 1);
    assert!(prefix.current_values().is_none());

    capture.finish().unwrap();
    let finalized = capture.health();
    assert_eq!(finalized.state, PhysicalStreamCaptureState::Finalized);
    assert_eq!(finalized.failure, None);
    assert!(capture.finish().is_err());
    assert!(capture.stop().is_err());
    assert!(capture.record(status(1, 11)).is_err());
    assert_eq!(capture.health(), finalized);
    assert!(
        PhysicalStreamRecordingAnalysis::open(&directory.0)
            .unwrap()
            .current_values()
            .is_some()
    );
}

#[test]
fn health_exposes_foreign_source_abort_even_when_coordinator_is_still_capturing() {
    let directory = Directory::new();
    let mut capture = PhysicalStreamCapture::create(&directory.0, context()).unwrap();
    capture.record(status(1, 10)).unwrap();
    assert!(capture.record(status(99, 11)).is_err());
    let health = capture.health();
    // Domain admission rejection is non-mutating; application intake is aborted.
    assert_eq!(health.coordinator.state, PhysicalRecordingState::Capturing);
    assert_eq!(health.state, PhysicalStreamCaptureState::Failed);
    let failure = health.failure.unwrap();
    assert_eq!(failure.operation, PhysicalStreamCaptureOperation::Record);
    assert_eq!(
        failure.kind,
        PhysicalStreamCaptureFailureKind::ForeignSource
    );
    assert_eq!(health.coordinator.admitted_facts, 1);
    assert_eq!(health.coordinator.sink_accepted_facts, 1);
    assert!(capture.stop().is_err());
    assert!(capture.finish().is_err());
    assert!(capture.record(status(1, 12)).is_err());
    assert_eq!(
        capture.health(),
        health,
        "first failure must not be overwritten"
    );
}

#[test]
fn health_keeps_uncertain_append_distinct_from_acknowledged_facts() {
    let directory = Directory::new();
    let mut capture = PhysicalStreamCapture::create(&directory.0, context()).unwrap();
    capture.record(status(1, 10)).unwrap();
    std::fs::write(
        directory
            .0
            .join("physical_stream_chunks")
            .join("00000000000000000002.chunk.v1"),
        b"blocked",
    )
    .unwrap();
    assert!(capture.record(status(1, 11)).is_err());
    let health = capture.health();
    assert_eq!(health.state, PhysicalStreamCaptureState::Failed);
    assert_eq!(health.coordinator.admitted_facts, 2);
    assert_eq!(health.coordinator.sink_accepted_facts, 1);
    assert_eq!(health.coordinator.pending_facts, 1);
    let failure = health.failure.unwrap();
    assert_eq!(failure.operation, PhysicalStreamCaptureOperation::Record);
    assert_eq!(
        failure.kind,
        PhysicalStreamCaptureFailureKind::WriterIndeterminate
    );
    assert!(capture.finish().is_err());
    assert_eq!(capture.health(), health);
}

#[test]
fn health_reports_finish_failure_without_inventing_success_or_retrying() {
    let directory = Directory::new();
    let mut capture = PhysicalStreamCapture::create(&directory.0, context()).unwrap();
    capture.record(status(1, 10)).unwrap();
    capture.stop().unwrap();
    std::fs::create_dir(directory.0.join("physical_stream_manifest.v1")).unwrap();
    assert!(capture.finish().is_err());
    let health = capture.health();
    assert_eq!(health.state, PhysicalStreamCaptureState::Failed);
    assert_eq!(health.coordinator.sink_accepted_facts, 1);
    assert_eq!(health.coordinator.pending_facts, 0);
    let failure = health.failure.unwrap();
    assert_eq!(failure.operation, PhysicalStreamCaptureOperation::Finish);
    assert_eq!(
        failure.kind,
        PhysicalStreamCaptureFailureKind::WriterIndeterminate
    );
    assert!(capture.finish().is_err());
    assert_eq!(capture.health(), health);
    let prefix = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
    assert_eq!(prefix.facts().len(), 1);
    assert!(prefix.current_values().is_none());
}

#[test]
fn finite_fact_limit_is_a_definite_rejection_not_an_uncertain_write() {
    let directory = Directory::new();
    let mut capture = PhysicalStreamCapture::create(&directory.0, context()).unwrap();
    for sequence in 0..MAX_PHYSICAL_STREAM_FACTS as u64 {
        capture.record(status(1, sequence)).unwrap();
    }
    // Use the real bound: unlike an obstructed file, the writer knows this
    // refused fact was never written. Admission is still not acknowledgement.
    let error = capture
        .record(status(1, MAX_PHYSICAL_STREAM_FACTS as u64))
        .unwrap_err();
    assert!(matches!(
        error,
        cansim_application::PhysicalStreamCaptureError::Operation(
            PhysicalRecordingError::WriterRejected(
                cansim_recording_local::PhysicalStreamWriterError::FactLimitReached
            )
        )
    ));
    let health = capture.health();
    assert_eq!(health.state, PhysicalStreamCaptureState::Failed);
    assert_eq!(
        health.coordinator.state,
        PhysicalRecordingState::Failed(PhysicalRecordingFailure::AppendRejected)
    );
    assert_eq!(
        health.coordinator.admitted_facts,
        MAX_PHYSICAL_STREAM_FACTS as u64 + 1
    );
    assert_eq!(
        health.coordinator.sink_accepted_facts,
        MAX_PHYSICAL_STREAM_FACTS as u64
    );
    assert_eq!(health.coordinator.pending_facts, 1);
    let failure = health.failure.unwrap();
    assert_eq!(failure.operation, PhysicalStreamCaptureOperation::Record);
    assert_eq!(
        failure.kind,
        PhysicalStreamCaptureFailureKind::WriterRejected
    );
    assert!(capture.record(status(1, 9999)).is_err());
    assert!(capture.stop().is_err());
    assert!(capture.finish().is_err());
    assert_eq!(capture.health(), health);
    assert!(!directory.0.join("physical_stream_manifest.v1").exists());
}

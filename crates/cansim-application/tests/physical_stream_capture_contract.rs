use cansim_application::{PhysicalStreamCapture, PhysicalStreamRecordingAnalysis};
use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanIdentifier, RecordingId};
use cansim_physical::recording::{PhysicalRecordingContext, PhysicalRecordingState};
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
    let analysis = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
    assert_eq!(analysis.facts()[1].event(), &loss);
    assert!(analysis.current_values().is_none());
    assert_eq!(analysis.samples().len(), 1);
}

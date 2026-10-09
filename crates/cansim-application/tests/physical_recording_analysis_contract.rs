use cansim_application::{
    PhysicalRecordingAnalysis, PhysicalRecordingAnalysisError, PhysicalSessionInspection,
    save_physical_history_snapshot,
};
use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanIdentifier, RecordingId};
use cansim_physical::{
    DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayStreamSequence,
    HostReceiptTimeUs, PhysicalCanFrameObserved, PhysicalChannelId, PhysicalConfigEpoch,
    PhysicalEventMetadata, PhysicalGatewayEvent, PhysicalTimeUs,
};

const ADAPTER: AdapterId = AdapterId::new(7);
const CHANNEL: PhysicalChannelId = PhysicalChannelId::new(0);

fn directory() -> std::path::PathBuf {
    // Wall-clock resolution is insufficient when parallel tests ask for a path
    // in the same tick. Preserve both process and per-attempt identity.
    static NEXT_DIRECTORY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let attempt = NEXT_DIRECTORY.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "cansim-physical-analysis-{}-{nonce}-{attempt}",
        std::process::id()
    ))
}

#[test]
fn test_output_paths_are_unique_under_fast_repeated_allocation() {
    let paths = (0..128)
        .map(|_| directory())
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(paths.len(), 128);
}

fn status(actual: u16, target: u16, sequence: u64) -> PhysicalGatewayEvent {
    let [a0, a1] = actual.to_le_bytes();
    let [t0, t1] = target.to_le_bytes();
    let frame = CanFrame::classic_data(
        CanIdentifier::standard(0x101).unwrap(),
        &[a0, a1, t0, t1, 0b11, 1, 100, 0],
    )
    .unwrap();
    let metadata = PhysicalEventMetadata::new(
        ADAPTER,
        CHANNEL,
        GatewayBootId::new(1),
        PhysicalConfigEpoch::new(1),
        GatewayStreamSequence::new(sequence),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(sequence),
            DeviceTimestampProvenance::HardwareCapture,
        ),
        HostReceiptTimeUs::new(1_000 + sequence),
    );
    PhysicalGatewayEvent::CanFrameObserved(
        PhysicalCanFrameObserved::new(metadata, CanCapturePoint::AdapterBusCapture, frame).unwrap(),
    )
}

#[test]
fn save_reopen_pages_raw_facts_and_rebuilds_the_motor_projection() {
    let mut inspection = PhysicalSessionInspection::fake_gateway(ADAPTER, CHANNEL, 2).unwrap();
    inspection.ingest(status(210, 725, 1)).unwrap();
    inspection.ingest(status(211, 725, 2)).unwrap();
    assert!(inspection.ingest(status(212, 725, 3)).is_err());
    let directory = directory();
    save_physical_history_snapshot(&inspection, &directory, RecordingId::new(99)).unwrap();
    let analysis = PhysicalRecordingAnalysis::open(&directory).unwrap();
    let page = analysis.page(None, 1).unwrap();
    assert_eq!(page.facts().len(), 1);
    assert!(page.source_history_exhausted());
    assert!(analysis.current_values().is_none());
    assert_eq!(analysis.samples().len(), 2);
    let cursor = page.next_cursor().unwrap();
    assert_eq!(analysis.page(Some(cursor), 1).unwrap().facts().len(), 1);
    let other = PhysicalRecordingAnalysis::open(&directory).unwrap();
    assert!(matches!(
        other.page(Some(cursor), 1),
        Err(PhysicalRecordingAnalysisError::ForeignCursor)
    ));
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn live_source_round_trip_preserves_raw_frame_scope_and_both_clocks() {
    // Exercise the same application/storage boundary as the new passive CLI,
    // without treating constructed test events as actual HIL evidence.
    let mut inspection =
        PhysicalSessionInspection::live_esp32_gateway(ADAPTER, CHANNEL, 3).unwrap();
    inspection.ingest(status(500, 500, 91)).unwrap();
    inspection.ingest(status(501, 725, 92)).unwrap();
    let expected = inspection.snapshot();
    let directory = directory();
    save_physical_history_snapshot(&inspection, &directory, RecordingId::new(101)).unwrap();
    let analysis = PhysicalRecordingAnalysis::open(&directory).unwrap();
    assert_eq!(analysis.snapshot(), &expected);
    assert_eq!(analysis.samples(), inspection.samples());
    assert_eq!(
        analysis.page(None, 1).unwrap().facts(),
        &expected.facts()[..1]
    );
    std::fs::remove_dir_all(directory).unwrap();
}

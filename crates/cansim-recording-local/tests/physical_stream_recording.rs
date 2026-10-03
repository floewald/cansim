use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use cansim_core::{
    AdapterId, CanCapturePoint, CanFdFlags, CanFrame, CanIdentifier, ErrorStateIndicator,
    RecordingId,
};
use cansim_physical::recording::{
    PhysicalRecordingContext, PhysicalRecordingCoordinator, PhysicalRecordingFailure,
    PhysicalRecordingSink, PhysicalRecordingSinkResult, PhysicalRecordingState,
};
use cansim_physical::{
    DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayStreamSequence, HostDataLoss,
    HostDataLossReason, HostEventMetadata, HostReceiptTimeUs, PhysicalCanFrameObserved,
    PhysicalChannelId, PhysicalConfigEpoch, PhysicalDataLossQuantity, PhysicalEventMetadata,
    PhysicalGatewayEvent, PhysicalHistoryFact, PhysicalHistorySequence, PhysicalHistorySource,
    PhysicalTimeUs,
};
use cansim_recording_local::{
    MAX_PHYSICAL_STREAM_FACTS, PhysicalRecordingDisposition, PhysicalRecordingReadError,
    PhysicalRecordingReader, PhysicalStreamRecordingReader, PhysicalStreamWriter,
    PhysicalStreamWriterError,
};

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Self(std::env::temp_dir().join(format!(
            "cansim-stream-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )))
    }
    fn chunk(&self, sequence: u64) -> PathBuf {
        self.0
            .join("physical_stream_chunks")
            .join(format!("{sequence:020}.chunk.v1"))
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn context(live: bool) -> PhysicalRecordingContext {
    let adapter = AdapterId::new(7);
    let channel = PhysicalChannelId::new(1);
    PhysicalRecordingContext {
        recording_id: RecordingId::new(51),
        source: if live {
            PhysicalHistorySource::LiveEsp32Gateway { adapter, channel }
        } else {
            PhysicalHistorySource::FakeGatewayTest { adapter, channel }
        },
    }
}

fn fact(sequence: u64) -> PhysicalHistoryFact {
    let metadata = PhysicalEventMetadata::new(
        AdapterId::new(7),
        PhysicalChannelId::new(1),
        GatewayBootId::new(19),
        PhysicalConfigEpoch::new(3),
        GatewayStreamSequence::new(sequence + 100),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(sequence * 2),
            DeviceTimestampProvenance::SoftwareReceive,
        ),
        HostReceiptTimeUs::new(1000 + sequence),
    );
    let frame = CanFrame::classic_data(
        CanIdentifier::standard(0x101).unwrap(),
        &[1, 2, 3, 4, 5, 6, 7, 8],
    )
    .unwrap();
    PhysicalHistoryFact::new(
        PhysicalHistorySequence::from_recorded(sequence).unwrap(),
        PhysicalGatewayEvent::CanFrameObserved(
            PhysicalCanFrameObserved::new(metadata, CanCapturePoint::AdapterBusCapture, frame)
                .unwrap(),
        ),
    )
}

fn finalized(directory: &Directory, count: u64) {
    let writer = PhysicalStreamWriter::create(&directory.0, context(false)).unwrap();
    let mut coordinator = PhysicalRecordingCoordinator::new(context(false), 2, writer).unwrap();
    for sequence in 1..=count {
        coordinator.accept(&fact(sequence)).unwrap();
        coordinator.pump_one().unwrap();
    }
    coordinator.stop().unwrap();
    coordinator.finish().unwrap();
    assert_eq!(coordinator.status().state, PhysicalRecordingState::Complete);
}

#[test]
fn facts_are_recoverable_between_appends_and_drop_does_not_finalize() {
    let directory = Directory::new();
    let mut writer = PhysicalStreamWriter::create(&directory.0, context(true)).unwrap();
    for sequence in 1..=2 {
        assert!(matches!(
            writer.append(context(true), &fact(sequence)),
            PhysicalRecordingSinkResult::Accepted
        ));
        let reader = PhysicalStreamRecordingReader::open(&directory.0).unwrap();
        assert_eq!(reader.context(), context(true));
        assert_eq!(reader.facts(), (1..=sequence).map(fact).collect::<Vec<_>>());
        assert_eq!(
            reader.disposition(),
            PhysicalRecordingDisposition::RecoverableUncleanPrefix {
                verified_through: Some(sequence),
                fact_count: sequence
            }
        );
    }
    drop(writer);
    let reader = PhysicalStreamRecordingReader::open(&directory.0).unwrap();
    assert_eq!(reader.facts().len(), 2);
    assert!(matches!(
        reader.disposition(),
        PhysicalRecordingDisposition::RecoverableUncleanPrefix { .. }
    ));
    // Snapshot-v1 must not silently reinterpret the new container.
    assert!(PhysicalRecordingReader::open(&directory.0).is_err());
}

#[test]
fn coordinator_stop_and_finish_preserve_typed_evidence_and_bounded_pages() {
    let directory = Directory::new();
    finalized(&directory, 3);
    let reader = PhysicalStreamRecordingReader::open(&directory.0).unwrap();
    assert_eq!(reader.context(), context(false));
    assert_eq!(reader.facts(), &[fact(1), fact(2), fact(3)]);
    assert_eq!(
        reader.disposition(),
        PhysicalRecordingDisposition::Finalized {
            final_sequence: Some(3),
            fact_count: 3
        }
    );
    assert_eq!(reader.page_from(2, 1).unwrap(), &[fact(2)]);
    assert!(reader.page_from(0, 1).is_err());
    assert!(reader.page_from(1, 257).is_err());
    assert!(reader.page_from(5, 1).is_err());
    assert!(reader.page_from(4, 1).unwrap().is_empty());
}

#[test]
fn missing_or_truncated_chunk_stops_recovery_before_later_facts() {
    for truncate in [false, true] {
        let directory = Directory::new();
        finalized(&directory, 3);
        if truncate {
            std::fs::write(directory.chunk(2), b"partial").unwrap();
        } else {
            std::fs::remove_file(directory.chunk(2)).unwrap();
        }
        let reader = PhysicalStreamRecordingReader::open(&directory.0).unwrap();
        assert_eq!(reader.facts(), &[fact(1)]);
        assert_eq!(
            reader.disposition(),
            PhysicalRecordingDisposition::RecoverableUncleanPrefix {
                verified_through: Some(1),
                fact_count: 1
            }
        );
    }
}

#[test]
fn corrupt_and_out_of_order_chunks_cannot_finalize() {
    for swap in [false, true] {
        let directory = Directory::new();
        finalized(&directory, 3);
        let bytes = if swap {
            std::fs::read(directory.chunk(3)).unwrap()
        } else {
            let mut bytes = std::fs::read(directory.chunk(2)).unwrap();
            bytes[30] ^= 0x01;
            bytes
        };
        std::fs::write(directory.chunk(2), bytes).unwrap();
        let reader = PhysicalStreamRecordingReader::open(&directory.0).unwrap();
        assert_eq!(reader.facts(), &[fact(1)]);
        assert!(matches!(
            reader.disposition(),
            PhysicalRecordingDisposition::RecoverableUncleanPrefix { .. }
        ));
    }
}

#[test]
fn pending_marker_bad_manifest_and_chunks_beyond_a_gap_prevent_clean_completion() {
    for case in 0..3 {
        let directory = Directory::new();
        finalized(&directory, 1);
        match case {
            0 => {
                std::fs::write(directory.0.join("physical_stream_pending.v1"), b"pending").unwrap()
            }
            1 => std::fs::write(directory.0.join("physical_stream_manifest.v1"), b"bad").unwrap(),
            // A scanner that stops at missing chunk 2 must still notice this tail.
            _ => {
                std::fs::copy(directory.chunk(1), directory.chunk(3)).unwrap();
            }
        }
        let reader = PhysicalStreamRecordingReader::open(&directory.0).unwrap();
        assert_eq!(reader.facts(), &[fact(1)]);
        assert!(matches!(
            reader.disposition(),
            PhysicalRecordingDisposition::RecoverableUncleanPrefix { .. }
        ));
    }
}

#[test]
fn empty_capture_can_be_explicitly_finalized() {
    let directory = Directory::new();
    finalized(&directory, 0);
    let reader = PhysicalStreamRecordingReader::open(&directory.0).unwrap();
    assert!(reader.facts().is_empty());
    assert_eq!(
        reader.disposition(),
        PhysicalRecordingDisposition::Finalized {
            final_sequence: None,
            fact_count: 0
        }
    );
}

#[test]
fn existing_directory_and_invalid_context_sequence_or_finish_count_are_refused() {
    let directory = Directory::new();
    let mut writer = PhysicalStreamWriter::create(&directory.0, context(false)).unwrap();
    assert!(PhysicalStreamWriter::create(&directory.0, context(false)).is_err());
    assert!(matches!(
        writer.append(context(true), &fact(1)),
        PhysicalRecordingSinkResult::Rejected(_)
    ));
    assert!(!directory.chunk(1).exists());
    assert!(matches!(
        writer.append(context(false), &fact(1)),
        PhysicalRecordingSinkResult::Rejected(_)
    ));
    for finish in [false, true] {
        let directory = Directory::new();
        let mut writer = PhysicalStreamWriter::create(&directory.0, context(false)).unwrap();
        let result = if finish {
            writer.finish(context(false), 1)
        } else {
            writer.append(context(false), &fact(2))
        };
        assert!(matches!(result, PhysicalRecordingSinkResult::Rejected(_)));
        assert!(!directory.chunk(1).exists());
        assert!(matches!(
            writer.finish(context(false), 0),
            PhysicalRecordingSinkResult::Rejected(_)
        ));
    }
}

#[test]
fn append_storage_fault_latches_failure_without_overwriting_or_retrying() {
    let directory = Directory::new();
    let writer = PhysicalStreamWriter::create(&directory.0, context(false)).unwrap();
    // Deterministically refuse create-new without requiring disk-full simulation.
    std::fs::write(directory.chunk(1), b"existing evidence").unwrap();
    let mut coordinator = PhysicalRecordingCoordinator::new(context(false), 1, writer).unwrap();
    coordinator.accept(&fact(1)).unwrap();
    assert!(coordinator.pump_one().is_err());
    assert_eq!(
        coordinator.status().state,
        PhysicalRecordingState::Failed(PhysicalRecordingFailure::AppendIndeterminate)
    );
    assert!(coordinator.pump_one().is_err());
    assert!(coordinator.finish().is_err());
    assert_eq!(
        std::fs::read(directory.chunk(1)).unwrap(),
        b"existing evidence"
    );
    assert!(matches!(
        PhysicalStreamRecordingReader::open(&directory.0)
            .unwrap()
            .disposition(),
        PhysicalRecordingDisposition::RecoverableUncleanPrefix { fact_count: 0, .. }
    ));
}

#[test]
fn finalization_storage_fault_keeps_the_verified_prefix_unclean() {
    let directory = Directory::new();
    let mut writer = PhysicalStreamWriter::create(&directory.0, context(false)).unwrap();
    assert!(matches!(
        writer.append(context(false), &fact(1)),
        PhysicalRecordingSinkResult::Accepted
    ));
    std::fs::write(directory.0.join("physical_stream_manifest.v1"), b"existing").unwrap();
    assert!(matches!(
        writer.finish(context(false), 1),
        PhysicalRecordingSinkResult::Indeterminate(_)
    ));
    assert!(matches!(
        writer.finish(context(false), 1),
        PhysicalRecordingSinkResult::Rejected(PhysicalStreamWriterError::InvalidState)
    ));
    let reader = PhysicalStreamRecordingReader::open(&directory.0).unwrap();
    assert_eq!(reader.facts(), &[fact(1)]);
    assert!(matches!(
        reader.disposition(),
        PhysicalRecordingDisposition::RecoverableUncleanPrefix { .. }
    ));
}

#[test]
fn foreign_recording_chunk_and_valid_manifest_for_another_count_are_not_clean() {
    let directory = Directory::new();
    finalized(&directory, 2);
    let other = Directory::new();
    let mut foreign_context = context(false);
    foreign_context.recording_id = RecordingId::new(52);
    let mut writer = PhysicalStreamWriter::create(&other.0, foreign_context).unwrap();
    for sequence in 1..=2 {
        assert!(matches!(
            writer.append(foreign_context, &fact(sequence)),
            PhysicalRecordingSinkResult::Accepted
        ));
    }
    std::fs::copy(other.chunk(2), directory.chunk(2)).unwrap();
    let reader = PhysicalStreamRecordingReader::open(&directory.0).unwrap();
    assert_eq!(reader.facts(), &[fact(1)]);
    assert!(matches!(
        reader.disposition(),
        PhysicalRecordingDisposition::RecoverableUncleanPrefix { .. }
    ));

    let short = Directory::new();
    finalized(&short, 1);
    let long = Directory::new();
    finalized(&long, 2);
    std::fs::copy(
        short.0.join("physical_stream_manifest.v1"),
        long.0.join("physical_stream_manifest.v1"),
    )
    .unwrap();
    let reader = PhysicalStreamRecordingReader::open(&long.0).unwrap();
    assert_eq!(reader.facts(), &[fact(1), fact(2)]);
    assert!(matches!(
        reader.disposition(),
        PhysicalRecordingDisposition::RecoverableUncleanPrefix { .. }
    ));
}

#[test]
fn source_mismatch_is_refused_before_creating_a_chunk() {
    let directory = Directory::new();
    let mut wrong_source = context(false);
    wrong_source.source = PhysicalHistorySource::FakeGatewayTest {
        adapter: AdapterId::new(99),
        channel: PhysicalChannelId::new(1),
    };
    let mut writer = PhysicalStreamWriter::create(&directory.0, wrong_source).unwrap();
    assert!(matches!(
        writer.append(wrong_source, &fact(1)),
        PhysicalRecordingSinkResult::Rejected(PhysicalStreamWriterError::SourceMismatch)
    ));
    assert!(!directory.chunk(1).exists());
    assert!(matches!(
        writer.finish(wrong_source, 0),
        PhysicalRecordingSinkResult::Rejected(PhysicalStreamWriterError::InvalidState)
    ));
}

#[test]
fn oversized_chunk_and_unexpected_directory_entry_cannot_appear_clean() {
    for oversized in [false, true] {
        let directory = Directory::new();
        finalized(&directory, 2);
        if oversized {
            std::fs::write(directory.chunk(2), [0u8; 512]).unwrap();
        } else {
            std::fs::write(
                directory.0.join("physical_stream_chunks").join("extra"),
                b"unexpected",
            )
            .unwrap();
        }
        let reader = PhysicalStreamRecordingReader::open(&directory.0).unwrap();
        assert_eq!(reader.facts().len(), if oversized { 1 } else { 2 });
        assert!(matches!(
            reader.disposition(),
            PhysicalRecordingDisposition::RecoverableUncleanPrefix { .. }
        ));
    }
}

#[test]
fn maximum_fd_payload_and_source_loss_round_trip_without_becoming_writer_failure() {
    let directory = Directory::new();
    let base = fact(1);
    let metadata = base.event().gateway_metadata().unwrap();
    let frame = CanFrame::fd_data(
        CanIdentifier::extended(0x101).unwrap(),
        &[0xA5; 64],
        CanFdFlags::new(true, ErrorStateIndicator::ErrorPassive),
    )
    .unwrap();
    let fd = PhysicalHistoryFact::new(
        base.append_sequence(),
        PhysicalGatewayEvent::CanFrameObserved(
            PhysicalCanFrameObserved::new(metadata, CanCapturePoint::AdapterBusCapture, frame)
                .unwrap(),
        ),
    );
    let loss = PhysicalHistoryFact::new(
        PhysicalHistorySequence::from_recorded(2).unwrap(),
        PhysicalGatewayEvent::HostDataLoss(
            HostDataLoss::new(
                HostEventMetadata::new(Some(metadata.scope()), HostReceiptTimeUs::new(1002)),
                PhysicalDataLossQuantity::Unknown,
                HostDataLossReason::GatewaySequenceGap,
            )
            .unwrap(),
        ),
    );
    let writer = PhysicalStreamWriter::create(&directory.0, context(false)).unwrap();
    let mut coordinator = PhysicalRecordingCoordinator::new(context(false), 2, writer).unwrap();
    for fact in [&fd, &loss] {
        coordinator.accept(fact).unwrap();
        coordinator.pump_one().unwrap();
    }
    coordinator.stop().unwrap();
    coordinator.finish().unwrap();
    let reader = PhysicalStreamRecordingReader::open(&directory.0).unwrap();
    assert_eq!(reader.facts(), &[fd, loss]);
    assert!(matches!(
        reader.disposition(),
        PhysicalRecordingDisposition::Finalized { fact_count: 2, .. }
    ));
}

#[test]
fn directory_entry_limit_applies_even_when_chunks_are_malformed() {
    let directory = Directory::new();
    finalized(&directory, 0);
    for sequence in 1..=MAX_PHYSICAL_STREAM_FACTS as u64 + 1 {
        std::fs::File::create(directory.chunk(sequence)).unwrap();
    }
    assert!(matches!(
        PhysicalStreamRecordingReader::open(&directory.0),
        Err(PhysicalRecordingReadError::BoundsExceeded)
    ));
}

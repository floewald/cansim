use cansim_physical::{HostReceiptTimeUs, recording_size::*, session_v2_recording::*};
use cansim_recording_local::{
    RxSessionV2SegmentedWriter as Writer, SegmentedAppendOutcome as Append,
    SegmentedPrefixRecovery as Recovery, read_rx_v2_segmented_page as read,
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        for _ in 0..128 {
            let p = std::env::temp_dir().join(format!(
                "cansim-segmented-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&p) {
                Ok(()) => return Self(p),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("{e}"),
            }
        }
        panic!("test directory capacity exhausted");
    }
    fn run(&self) -> PathBuf {
        self.0.join("run")
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn source() -> RxSessionV2ArchiveSource {
    RxSessionV2ArchiveSource {
        origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
        adapter: 1,
        channel: 0,
    }
}
fn policy(trace: u64, run: u64, linked: bool) -> RecordingSizePolicy {
    RecordingSizePolicy::new(
        trace,
        run,
        if linked {
            TraceLimitBehavior::ContinueLinkedTrace
        } else {
            TraceLimitBehavior::StopRecording
        },
    )
    .unwrap()
}
fn record(n: u64) -> RxSessionV2Record {
    RxSessionV2Record::Read {
        at: HostReceiptTimeUs::new(n),
        bytes: n.to_le_bytes().to_vec(),
    }
}
fn segment(n: u64) -> String {
    format!("segment-{n:020}.csrg")
}

#[test]
fn incremental_growth_beyond_old_cap_reopens_only_a_bounded_tail_page() {
    let f = Fixture::new();
    let mut w = Writer::create(f.run(), [7; 16], source(), policy(8192, 1_000_000, true)).unwrap();
    for n in 0..8300 {
        assert_eq!(
            w.append(&record(n)).unwrap(),
            Append::Persisted { record_index: n }
        );
    }
    assert_eq!(w.acknowledged_records(), 8300);
    assert!(w.segment_index() > 0);
    w.close_prefix().unwrap();
    let page = read(f.run(), 8180, 128).unwrap();
    assert_eq!(page.records, (8180..8300).map(record).collect::<Vec<_>>());
    assert_eq!(page.verified_records, 8300);
    assert_eq!(page.source, source());
    assert_eq!(page.run_id, [7; 16]);
    assert_eq!(page.recovery, Recovery::Incomplete);
    assert_eq!(page.next_record, None);
    assert_eq!(page.verified_bytes, w.stored_bytes());
    assert!(f.run().join("run.pending").exists());
    assert!(read(f.run(), 0, 0).is_err());
    assert!(read(f.run(), 0, 257).is_err());
    // The byte cap includes run.pending on the first trace, not on every trace.
    let marker = fs::metadata(f.run().join("run.pending")).unwrap().len();
    let mut sum = marker;
    for i in 0..=w.segment_index() {
        let size = fs::metadata(f.run().join(segment(i))).unwrap().len();
        assert!(size + if i == 0 { marker } else { 0 } <= 8192);
        sum += size;
    }
    assert_eq!(sum, w.stored_bytes());
    assert!(sum <= 1_000_000);
}

#[test]
fn explicit_limit_stops_record_admission_without_fabricating_source_stop() {
    for (p, expected) in [
        (
            policy(256, 100_000, false),
            RecordingSizeStopReason::TraceSizeLimit,
        ),
        (
            policy(256, 300, true),
            RecordingSizeStopReason::TotalRunBudget,
        ),
    ] {
        let f = Fixture::new();
        let mut w = Writer::create(f.run(), [2; 16], source(), p).unwrap();
        let mut n = 0;
        loop {
            match w.append(&record(n)).unwrap() {
                Append::Persisted { record_index } => {
                    assert_eq!(record_index, n);
                    n += 1;
                }
                Append::LimitReached(reason) => {
                    assert_eq!(reason, expected);
                    break;
                }
            }
        }
        assert!(n > 0);
        assert_eq!(w.limit_reason(), Some(expected));
        assert!(w.first_failure().is_none());
        assert!(w.append(&record(n)).is_err());
        w.close_prefix().unwrap();
        let page = read(f.run(), 0, 256).unwrap();
        assert_eq!(page.records, (0..n).map(record).collect::<Vec<_>>());
        assert_eq!(page.recovery, Recovery::Incomplete);
        assert!(page.verified_bytes <= p.max_run_bytes());
    }
}

#[test]
fn invalid_preflight_and_existing_runs_never_create_or_overwrite_evidence() {
    let f = Fixture::new();
    assert!(Writer::create(f.run(), [1; 16], source(), policy(100, 1000, true)).is_err());
    assert!(!f.run().exists());
    assert!(Writer::create(f.run(), [0; 16], source(), policy(1000, 10000, true)).is_err());
    assert!(!f.run().exists());
    let mut w = Writer::create(f.run(), [1; 16], source(), policy(1000, 10000, true)).unwrap();
    w.append(&record(1)).unwrap();
    let original = fs::read(f.run().join(segment(0))).unwrap();
    assert!(Writer::create(f.run(), [2; 16], source(), policy(1000, 10000, true)).is_err());
    assert_eq!(fs::read(f.run().join(segment(0))).unwrap(), original);
}

#[test]
fn dropping_an_active_prefix_remains_readable_but_never_finalized() {
    let f = Fixture::new();
    let mut w = Writer::create(f.run(), [1; 16], source(), policy(1000, 10000, true)).unwrap();
    w.append(&record(10)).unwrap();
    assert_eq!(read(f.run(), 0, 1).unwrap().records, vec![record(10)]);
    drop(w);
    assert_eq!(read(f.run(), 0, 1).unwrap().recovery, Recovery::Incomplete);
}

#[test]
fn growing_run_seals_only_matching_producer_content_and_preserves_failed_source() {
    for wrong in 0..5 {
        let f = Fixture::new();
        let mut w =
            Writer::create_growing(f.run(), [3; 16], source(), policy(2048, 10000, true)).unwrap();
        let mut producer = w.producer().unwrap();
        if wrong == 3 {
            let foreign = Writer::create_growing(
                f.0.join("foreign"),
                [4; 16],
                source(),
                policy(2048, 10000, true),
            )
            .unwrap();
            producer = foreign.producer().unwrap();
        }
        for n in 0..20 {
            w.append(&record(n)).unwrap();
            if wrong != 2 || n != 19 {
                producer
                    .observe(&record(n + u64::from(wrong == 1)))
                    .unwrap();
            }
        }
        let summary = RxSessionV2Summary {
            state: RxSessionV2State::Failed,
            stop_confirmed: wrong == 4,
            frames: 4,
            first_fault: Some("source disconnected".into()),
            omitted_records: 0,
            omitted_bytes: 0,
        };
        let result = producer.close(summary.clone()).and_then(|t| w.finish(t));
        let page = read(f.run(), 15, 5).unwrap();
        if wrong != 0 {
            assert!(result.is_err());
            assert_eq!(page.recovery, Recovery::Incomplete);
            assert!(page.summary.is_none());
            assert!(f.run().join("run.pending").exists());
        } else {
            result.unwrap();
            assert_eq!(page.recovery, Recovery::Finalized);
            assert_eq!(page.summary, Some(summary));
            assert_eq!(page.records, (15..20).map(record).collect::<Vec<_>>());
            assert!(!f.run().join("run.pending").exists());
            assert!(w.append(&record(20)).is_err());
        }
    }
}

#[test]
fn gaps_foreign_segments_and_bad_trailing_entries_do_not_reconnect_a_tail() {
    for damage in 0..4 {
        let f = Fixture::new();
        let mut w = Writer::create(f.run(), [1; 16], source(), policy(256, 10000, true)).unwrap();
        for n in 0..10 {
            w.append(&record(n)).unwrap();
        }
        w.close_prefix().unwrap();
        let complete = read(f.run(), 0, 256).unwrap();
        let bad = f.run().join(segment(1));
        match damage {
            0 => {
                fs::rename(&bad, f.run().join(segment(99))).unwrap();
            }
            1 => {
                fs::copy(f.run().join(segment(2)), &bad).unwrap();
            }
            2 => {
                let mut bytes = fs::read(&bad).unwrap();
                let end = bytes.len();
                bytes[end - 1] ^= 1;
                fs::write(&bad, bytes).unwrap();
            }
            _ => {
                use std::io::Write;
                fs::OpenOptions::new()
                    .append(true)
                    .open(&bad)
                    .unwrap()
                    .write_all(b"tail")
                    .unwrap();
            }
        }
        let prefix = read(f.run(), 0, 256).unwrap();
        assert_eq!(prefix.recovery, Recovery::Damaged);
        assert!(prefix.verified_records < complete.verified_records);
        assert_eq!(prefix.records, complete.records[..prefix.records.len()]);
    }
}

#[test]
fn a_later_gap_preserves_every_earlier_contiguous_segment() {
    let f = Fixture::new();
    let mut w = Writer::create(f.run(), [1; 16], source(), policy(256, 100_000, true)).unwrap();
    let mut boundary = None;
    for n in 0..30 {
        w.append(&record(n)).unwrap();
        if w.segment_index() == 5 && boundary.is_none() {
            boundary = Some(n);
        }
    }
    w.close_prefix().unwrap();
    fs::rename(f.run().join(segment(5)), f.run().join(segment(99))).unwrap();
    let page = read(f.run(), 0, 256).unwrap();
    assert_eq!(page.recovery, Recovery::Damaged);
    assert_eq!(page.verified_records, boundary.unwrap());
    assert_eq!(
        page.records,
        (0..boundary.unwrap()).map(record).collect::<Vec<_>>()
    );
}

#[test]
fn actual_c_evidence_survives_real_admission_and_segmented_storage() {
    use cansim_physical::{
        GatewayRequestId,
        gateway_capture_admission_v2::{CaptureAdmissionKindV2, CaptureAdmissionV2},
        gateway_packet_v2::GatewayPacketV2StreamDecoder,
        gateway_session_payload_v2::CaptureProposalV2,
    };
    let mut admission = CaptureAdmissionV2::new(
        GatewayRequestId::new(99),
        CaptureProposalV2 {
            boot: 7,
            predecessor_epoch: 0,
            nonce: [0x11; 16],
        },
        500000,
    )
    .unwrap();
    // Committed portable-C producer output, not a separately handwritten peer.
    let bytes: Vec<u8> = include_str!("../../../hil/fixtures/gateway-rx-runtime-v2.hex")
        .lines()
        .filter(|l| l.starts_with("cold."))
        .flat_map(|l| {
            l.split_once(' ')
                .unwrap()
                .1
                .as_bytes()
                .chunks_exact(2)
                .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
        })
        .collect();
    let mut parser = GatewayPacketV2StreamDecoder::new();
    let records: Vec<_> = bytes
        .chunks(7)
        .flat_map(|b| parser.push(b))
        .enumerate()
        .map(|(i, p)| {
            RxSessionV2Record::Admission(
                admission.ingest(p.unwrap(), HostReceiptTimeUs::new(i as u64 + 1)),
            )
        })
        .collect();
    assert_eq!(records.len(), 3);
    assert!(matches!(&records[2], RxSessionV2Record::Admission(r)
        if matches!(r.classification,CaptureAdmissionKindV2::Evidence { concern:None,.. })));
    let f = Fixture::new();
    let mut w = Writer::create(f.run(), [9; 16], source(), policy(400, 10000, true)).unwrap();
    for (i, r) in records.iter().enumerate() {
        assert_eq!(
            w.append(r).unwrap(),
            Append::Persisted {
                record_index: i as u64
            }
        );
    }
    w.close_prefix().unwrap();
    let page = read(f.run(), 0, 3).unwrap();
    assert_eq!(page.records, records);
    assert_eq!(page.source, source());
    assert_eq!(page.recovery, Recovery::Incomplete);
}

#[test]
fn exact_fit_one_byte_short_and_oversized_entry_have_distinct_outcomes() {
    for (cap, fits) in [(195, true), (194, false)] {
        let f = Fixture::new();
        let mut w = Writer::create(f.run(), [1; 16], source(), policy(cap, 10000, false)).unwrap();
        let outcome = w.append(&record(0)).unwrap();
        assert_eq!(
            outcome,
            if fits {
                Append::Persisted { record_index: 0 }
            } else {
                Append::LimitReached(RecordingSizeStopReason::TraceSizeLimit)
            }
        );
        w.close_prefix().unwrap();
        assert!(w.stored_bytes() <= cap);
        assert_eq!(
            read(f.run(), 0, 1).unwrap().verified_records,
            u64::from(fits)
        );
    }
    let f = Fixture::new();
    let mut w = Writer::create(f.run(), [1; 16], source(), policy(256, 10000, true)).unwrap();
    let original = w.stored_bytes();
    let huge = RxSessionV2Record::Read {
        at: HostReceiptTimeUs::new(1),
        bytes: vec![0; 200],
    };
    assert!(w.append(&huge).is_err());
    assert_eq!(w.stored_bytes(), original);
    assert_eq!(w.segment_index(), 0);
    assert!(w.first_failure().is_some());
}

#[test]
fn every_partial_frame_and_corrupt_byte_exposes_only_an_exact_prefix() {
    let f = Fixture::new();
    let mut w = Writer::create(f.run(), [1; 16], source(), policy(1000, 10000, true)).unwrap();
    for n in 0..3 {
        w.append(&record(n)).unwrap();
    }
    w.close_prefix().unwrap();
    drop(w);
    let path = f.run().join(segment(0));
    let original = fs::read(&path).unwrap();
    let expected: Vec<_> = (0..3).map(record).collect();
    for cut in 0..original.len() {
        fs::write(&path, &original[..cut]).unwrap();
        let p = read(f.run(), 0, 3).unwrap();
        assert_eq!(p.records, expected[..p.records.len()]);
        // An exact record boundary is a valid incomplete prefix, not damage.
        if cut < 71 || (cut - 71) % 36 != 0 {
            assert_eq!(p.recovery, Recovery::Damaged);
        }
    }
    for byte in 0..original.len() {
        let mut corrupt = original.clone();
        corrupt[byte] ^= 1;
        fs::write(&path, corrupt).unwrap();
        let p = read(f.run(), 0, 3).unwrap();
        assert_eq!(p.records, expected[..p.records.len()]);
        assert_eq!(p.recovery, Recovery::Damaged);
    }
    fs::write(&path, &original).unwrap();
    fs::write(f.run().join("unrecognized-file"), b"foreign").unwrap();
    let p = read(f.run(), 0, 1).unwrap();
    assert_eq!(p.recovery, Recovery::Damaged);
    assert_eq!(p.records, expected[..1]);
    assert_eq!(p.verified_records, 3);
    assert_eq!(p.next_record, Some(1));
    let marker = f.run().join("run.pending");
    let mut unsupported = fs::read(&marker).unwrap();
    unsupported[7] = b'2';
    fs::write(&marker, unsupported).unwrap();
    assert!(read(f.run(), 0, 1).is_err());
}

#[cfg(unix)]
#[test]
fn root_marker_and_segment_symlinks_are_not_followed() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    let mut w = Writer::create(f.run(), [1; 16], source(), policy(1000, 10000, true)).unwrap();
    w.append(&record(0)).unwrap();
    drop(w);
    let alias = f.0.join("alias");
    symlink(f.run(), &alias).unwrap();
    assert!(read(&alias, 0, 1).is_err());
    for file in ["run.pending".to_owned(), segment(0)] {
        let path = f.run().join(&file);
        let backup = f.0.join(&file);
        fs::rename(&path, &backup).unwrap();
        symlink(&backup, &path).unwrap();
        if file == "run.pending" {
            assert!(read(f.run(), 0, 1).is_err());
        } else {
            let p = read(f.run(), 0, 1).unwrap();
            assert_eq!(p.recovery, Recovery::Damaged);
            assert!(p.records.is_empty());
        }
        fs::remove_file(path).unwrap();
        fs::rename(backup, f.run().join(file)).unwrap();
    }
}

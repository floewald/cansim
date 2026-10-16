use cansim_physical::{HostReceiptTimeUs, session_v2_recording::*};
use cansim_recording_local::{
    RxSessionV2StreamWriter, read_rx_v2_archive, read_rx_v2_archive_page, save_rx_v2_archive,
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

fn path() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "cansim-v2-pages-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    dir.join("capture")
}
fn source() -> RxSessionV2ArchiveSource {
    RxSessionV2ArchiveSource {
        origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
        adapter: 9,
        channel: 2,
    }
}
fn receipt(count: usize) -> RxSessionV2Receipt {
    RxSessionV2Receipt {
        state: RxSessionV2State::Failed,
        stop_confirmed: false,
        frames: 0,
        records: (0..count)
            .map(|i| RxSessionV2Record::Read {
                at: HostReceiptTimeUs::new((i as u64) * 10),
                bytes: (i as u64).to_le_bytes().to_vec(),
            })
            .collect(),
        first_fault: Some("original source fault".into()),
        omitted_records: 2,
        omitted_bytes: 3,
    }
}

#[test]
fn actual_writers_page_without_changing_typed_evidence_or_summary() {
    for stream in [false, true] {
        // Many archive records exercise page retention; a tiny real stream
        // exercises the same boundary without hundreds of filesystem syncs.
        let r = receipt(if stream { 5 } else { 600 });
        let limit = if stream { 2 } else { 127 };
        let p = path();
        if stream {
            let mut w = RxSessionV2StreamWriter::create(&p, source()).unwrap();
            for record in &r.records {
                w.append(record).unwrap();
            }
            w.finish(&r).unwrap();
        } else {
            save_rx_v2_archive(&p, source(), &r).unwrap();
        }
        let original = fs::read(&p).unwrap();
        let mut offset = 0;
        let mut joined = Vec::new();
        loop {
            let page = read_rx_v2_archive_page(&p, offset, limit).unwrap();
            assert_eq!(page.source, source());
            assert_eq!(page.start_record, offset);
            assert_eq!(page.verified_records, r.records.len());
            assert_eq!(page.recovery, RxSessionV2ArchiveRecovery::Finalized);
            assert_eq!(page.summary, Some(r.summary()));
            assert!(page.records.len() <= limit);
            joined.extend(page.records);
            match page.next_record {
                Some(next) => {
                    assert!(next > offset);
                    offset = next;
                }
                None => break,
            }
        }
        assert_eq!(joined, r.records);
        assert_eq!(read_rx_v2_archive(&p).unwrap().records, joined);
        assert_eq!(fs::read(p).unwrap(), original, "inspection is immutable");
    }
}

#[test]
fn invalid_limits_refuse_and_tail_offsets_are_empty_not_wrapped() {
    let p = path();
    let r = receipt(3);
    save_rx_v2_archive(&p, source(), &r).unwrap();
    for limit in [0, 257, usize::MAX] {
        assert!(read_rx_v2_archive_page(&p, 0, limit).is_err());
    }
    for start in [3, 4, usize::MAX] {
        let page = read_rx_v2_archive_page(&p, start, 256).unwrap();
        assert!(page.records.is_empty());
        assert_eq!(page.verified_records, 3);
        assert_eq!(page.next_record, None);
        assert_eq!(page.recovery, RxSessionV2ArchiveRecovery::Finalized);
    }
}

#[test]
fn damage_after_selected_page_still_prevents_finalized_claim() {
    let p = path();
    let r = receipt(4);
    save_rx_v2_archive(&p, source(), &r).unwrap();
    let clean = fs::read(&p).unwrap();
    // A one-record page cannot skip verification of the unselected tail/footer.
    for cut in 20..clean.len() {
        fs::write(&p, &clean[..cut]).unwrap();
        let full = read_rx_v2_archive(&p).unwrap();
        let page = read_rx_v2_archive_page(&p, 0, 1).unwrap();
        assert_ne!(page.recovery, RxSessionV2ArchiveRecovery::Finalized);
        assert_eq!(page.recovery, full.recovery);
        assert_eq!(page.verified_records, full.records.len());
        assert_eq!(page.records, full.records[..full.records.len().min(1)]);
        assert!(page.summary.is_none());
    }
    for i in 20..clean.len() {
        let mut damaged = clean.clone();
        damaged[i] ^= 0x20;
        fs::write(&p, damaged).unwrap();
        let page = read_rx_v2_archive_page(&p, 2, 1).unwrap();
        assert_ne!(page.recovery, RxSessionV2ArchiveRecovery::Finalized);
        assert!(page.summary.is_none());
        assert!(page.verified_records <= r.records.len());
        let expected = r
            .records
            .get(2..page.verified_records.min(3))
            .unwrap_or(&[]);
        assert_eq!(page.records, expected);
    }
}

#[test]
fn active_and_pending_stream_never_gain_completion_from_a_page() {
    let p = path();
    let r = receipt(4);
    let mut writer = RxSessionV2StreamWriter::create(&p, source()).unwrap();
    let empty = read_rx_v2_archive_page(&p, 0, 2).unwrap();
    assert_eq!(empty.verified_records, 0);
    for record in &r.records {
        writer.append(record).unwrap();
    }
    let pending = PathBuf::from(format!("{}.pending", p.display()));
    let marker = fs::read(&pending).unwrap();
    let page = read_rx_v2_archive_page(&p, 1, 2).unwrap();
    assert_eq!(page.records, r.records[1..3]);
    assert_eq!(page.next_record, Some(3));
    assert_eq!(page.recovery, RxSessionV2ArchiveRecovery::Incomplete);
    writer.finish(&r).unwrap();
    // Simulate a visible footer whose acknowledgement/seal is still uncertain.
    fs::write(pending, marker).unwrap();
    let page = read_rx_v2_archive_page(p, 1, 2).unwrap();
    assert_eq!(page.recovery, RxSessionV2ArchiveRecovery::Incomplete);
    assert!(page.summary.is_none());
}

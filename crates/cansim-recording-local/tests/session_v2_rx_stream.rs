use cansim_physical::HostReceiptTimeUs;
use cansim_physical::session_v2_recording::*;
use cansim_recording_local::{RxSessionV2StreamWriter, read_rx_v2_archive};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
fn path() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    path_in(&std::env::temp_dir(), std::process::id(), &NEXT).unwrap()
}
fn path_in(root: &Path, pid: u32, next: &AtomicU64) -> io::Result<PathBuf> {
    // PIDs can be reused while old test artifacts remain. Atomically claim a
    // fresh directory; never delete/reuse an occupied candidate to pass a test.
    for _ in 0..128 {
        let dir = root.join(format!(
            "cansim-v2-stream-{}-{}",
            pid,
            next.fetch_add(1, Ordering::Relaxed)
        ));
        match fs::create_dir(&dir) {
            Ok(()) => return Ok(dir.join("capture.csrs")),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "128 occupied test-directory candidates",
    ))
}

#[test]
fn occupied_test_directory_names_do_not_reuse_or_modify_old_artifacts() {
    // Model PID reuse deterministically; this is test setup, not writer retry.
    let parent = path().parent().unwrap().to_path_buf();
    let old = parent.join("cansim-v2-stream-7-0");
    fs::create_dir(&old).unwrap();
    fs::write(old.join("capture.csrs"), b"preserved old evidence").unwrap();
    // A same-name file must also be skipped without replacing its contents.
    fs::write(parent.join("cansim-v2-stream-7-1"), b"occupied file").unwrap();
    let next = AtomicU64::new(0);
    let fresh = path_in(&parent, 7, &next).unwrap();
    assert_eq!(fresh, parent.join("cansim-v2-stream-7-2/capture.csrs"));
    assert!(!fresh.exists());
    assert_eq!(
        fs::read(old.join("capture.csrs")).unwrap(),
        b"preserved old evidence"
    );
    assert_eq!(
        fs::read(parent.join("cansim-v2-stream-7-1")).unwrap(),
        b"occupied file"
    );
}

#[test]
fn non_collision_test_directory_error_is_not_retried() {
    let parent = path().parent().unwrap().to_path_buf();
    let file = parent.join("not-a-directory");
    fs::write(&file, b"keep me").unwrap();
    let next = AtomicU64::new(0);
    assert!(path_in(&file, 7, &next).is_err());
    assert_eq!(next.load(Ordering::Relaxed), 1);
    assert_eq!(fs::read(&file).unwrap(), b"keep me");
}

#[test]
fn test_directory_collision_search_is_bounded() {
    let parent = path().parent().unwrap().to_path_buf();
    for i in 0..128 {
        fs::create_dir(parent.join(format!("cansim-v2-stream-7-{i}"))).unwrap();
    }
    let next = AtomicU64::new(0);
    assert_eq!(
        path_in(&parent, 7, &next).unwrap_err().kind(),
        io::ErrorKind::AlreadyExists
    );
    assert_eq!(next.load(Ordering::Relaxed), 128);
    assert!(!parent.join("cansim-v2-stream-7-128").exists());
}
fn source() -> RxSessionV2ArchiveSource {
    RxSessionV2ArchiveSource {
        origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
        adapter: 1,
        channel: 0,
    }
}
fn receipt() -> RxSessionV2Receipt {
    RxSessionV2Receipt {
        state: RxSessionV2State::Capturing,
        stop_confirmed: false,
        frames: 0,
        records: vec![
            RxSessionV2Record::Read {
                at: HostReceiptTimeUs::new(10),
                bytes: vec![1, 2, 0],
            },
            RxSessionV2Record::Read {
                at: HostReceiptTimeUs::new(11),
                bytes: vec![3, 4],
            },
        ],
        first_fault: None,
        omitted_records: 0,
        omitted_bytes: 0,
    }
}
#[test]
fn entries_reopen_before_finish_and_drop_never_finalizes() {
    let p = path();
    let r = receipt();
    let mut w = RxSessionV2StreamWriter::create(&p, source()).unwrap();
    assert!(read_rx_v2_archive(&p).unwrap().records.is_empty());
    for (i, record) in r.records.iter().enumerate() {
        w.append(record).unwrap();
        let h = read_rx_v2_archive(&p).unwrap();
        assert_eq!(h.records, r.records[..i + 1]);
        assert!(h.summary.is_none());
        assert_eq!(h.recovery, RxSessionV2ArchiveRecovery::Incomplete);
    }
    assert_eq!(w.acknowledged_records(), 2);
    drop(w);
    assert_eq!(
        read_rx_v2_archive(p).unwrap().recovery,
        RxSessionV2ArchiveRecovery::Incomplete
    );
}
#[test]
fn explicit_finish_preserves_unconfirmed_state_and_refuses_further_writes() {
    let p = path();
    let r = receipt();
    let mut w = RxSessionV2StreamWriter::create(&p, source()).unwrap();
    for record in &r.records {
        w.append(record).unwrap();
    }
    w.finish(&r).unwrap();
    let h = read_rx_v2_archive(&p).unwrap();
    assert_eq!(h.recovery, RxSessionV2ArchiveRecovery::Finalized);
    assert_eq!(h.summary, Some(r.summary()));
    let bytes = fs::read(&p).unwrap();
    assert!(w.append(&r.records[0]).is_err());
    assert!(w.finish(&r).is_err());
    assert_eq!(fs::read(p).unwrap(), bytes);
}
#[test]
fn wrong_receipt_latches_and_cannot_be_repaired_by_retry() {
    for wrong_count in [false, true] {
        let p = path();
        let r = receipt();
        let mut w = RxSessionV2StreamWriter::create(&p, source()).unwrap();
        for record in &r.records {
            w.append(record).unwrap();
        }
        let mut wrong = r.clone();
        if wrong_count {
            wrong.records.pop();
        } else {
            wrong.records.reverse();
        }
        assert!(w.finish(&wrong).is_err());
        assert!(w.first_failure().is_some());
        assert!(w.finish(&r).is_err());
        assert!(w.append(&r.records[0]).is_err());
        let h = read_rx_v2_archive(p).unwrap();
        assert_eq!(h.records, r.records);
        assert!(h.summary.is_none());
    }
}
#[test]
fn existing_artifacts_are_not_modified_by_preflight() {
    let p = path();
    let r = receipt();
    let mut w = RxSessionV2StreamWriter::create(&p, source()).unwrap();
    for record in &r.records {
        w.append(record).unwrap();
    }
    w.finish(&r).unwrap();
    drop(w);
    let bytes = fs::read(&p).unwrap();
    assert!(RxSessionV2StreamWriter::create(&p, source()).is_err());
    assert_eq!(fs::read(&p).unwrap(), bytes);
    assert_eq!(
        read_rx_v2_archive(p).unwrap().recovery,
        RxSessionV2ArchiveRecovery::Finalized
    );
}

#[test]
fn stream_damage_and_truncation_preserve_only_the_verified_prefix() {
    let p = path();
    let r = receipt();
    let mut w = RxSessionV2StreamWriter::create(&p, source()).unwrap();
    for record in &r.records {
        w.append(record).unwrap();
    }
    w.finish(&r).unwrap();
    drop(w);
    let bytes = fs::read(&p).unwrap();
    for cut in 0..bytes.len() {
        fs::write(&p, &bytes[..cut]).unwrap();
        if let Ok(h) = read_rx_v2_archive(&p) {
            assert_ne!(h.recovery, RxSessionV2ArchiveRecovery::Finalized);
            assert!(h.summary.is_none());
            assert_eq!(h.records, r.records[..h.records.len()]);
        }
    }
    for index in 0..bytes.len() {
        let mut damaged = bytes.clone();
        damaged[index] ^= 0x20;
        fs::write(&p, damaged).unwrap();
        if let Ok(h) = read_rx_v2_archive(&p) {
            assert_ne!(h.recovery, RxSessionV2ArchiveRecovery::Finalized);
            assert!(h.summary.is_none());
            assert_eq!(h.records, r.records[..h.records.len()]);
        }
    }
}

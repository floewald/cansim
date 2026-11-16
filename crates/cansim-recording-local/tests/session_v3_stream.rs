use cansim_physical::{HostReceiptTimeUs, session_v3_recording::*};
use cansim_recording_local::*;
use std::path::PathBuf;
fn path() -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let dir = std::env::temp_dir().join(format!(
            "cansim-v3-stream-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match std::fs::create_dir(&dir) {
            Ok(()) => return dir.join("stream.csr3"),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("cannot create temporary recording directory: {error}"),
        }
    }
}
fn source() -> RxSessionV3ArchiveSource {
    RxSessionV3ArchiveSource {
        origin: RxSessionV3ArchiveOrigin::SyntheticCFixture,
        adapter: 1,
        channel: 0,
    }
}
fn record(i: u64) -> RxSessionV3Record {
    RxSessionV3Record::Read {
        at: HostReceiptTimeUs::new(i),
        bytes: vec![42; 64],
    }
}
fn summary() -> RxSessionV3Summary {
    RxSessionV3Summary {
        state: RxSessionV3State::Stopped,
        selected_profile: cansim_physical::gateway_capabilities_v3::GatewayCapabilitiesV3 {
            nominal_bitrate_bps: 500000,
            supports_classic_can: true,
            supports_can_fd: true,
            data_bitrate_bps: Some(2000000),
        },
        stop_confirmed: true,
        frames: 10000,
        first_fault: None,
    }
}
#[test]
fn grows_beyond_finite_limits_and_pages_exactly() {
    let p = path();
    let mut w = RxSessionV3StreamWriter::create(&p, [1; 16], source(), 2_000_000).unwrap();
    let mut producer = w.producer().unwrap();
    for i in 0..10000 {
        let r = record(i);
        producer.observe(&r).unwrap();
        assert!(matches!(
            w.append(&r).unwrap(),
            RxSessionV3StreamAppendOutcome::Persisted { .. }
        ));
    }
    w.finish(producer.close(summary()).unwrap()).unwrap();
    let page = read_rx_v3_stream_page(&p, 9990, 20).unwrap();
    assert_eq!(page.records, (9990..10000).map(record).collect::<Vec<_>>());
    assert_eq!(page.summary, Some(summary()));
    assert_eq!(page.recovery, RxSessionV3StreamRecovery::Finalized);
    assert!(RxSessionV3StreamWriter::create(&p, [9; 16], source(), 4096).is_err());
    assert_eq!(
        read_rx_v3_stream_page(&p, 0, 1).unwrap().recovery,
        RxSessionV3StreamRecovery::Finalized
    );
    assert!(std::fs::metadata(&p).unwrap().len() > 262144);
    std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
}

fn fixture_record() -> RxSessionV3Record {
    use cansim_physical::gateway_capture_admission_v3::{
        CaptureAdmissionKindV3, CaptureAdmissionRecordV3,
    };
    use cansim_physical::gateway_evidence_payload_v3::EvidencePayloadV3;
    use cansim_physical::gateway_packet_v3::GatewayPacketV3Codec;
    let line = include_str!("../../../hil/fixtures/gateway-rx-runtime-v3.hex")
        .lines()
        .find(|l| l.starts_with("runtime_fd64 "))
        .unwrap()
        .split_once(' ')
        .unwrap()
        .1;
    let bytes: Vec<u8> = line
        .as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect();
    let packet = GatewayPacketV3Codec::decode_framed(&bytes).unwrap();
    let value = EvidencePayloadV3::decode(&packet).unwrap();
    RxSessionV3Record::Admission(CaptureAdmissionRecordV3 {
        packet,
        received_at: HostReceiptTimeUs::new(200),
        classification: CaptureAdmissionKindV3::Evidence {
            value,
            concern: None,
        },
    })
}
#[test]
fn fixture_fd64_and_failed_source_summary_roundtrip() {
    let p = path();
    let mut w = RxSessionV3StreamWriter::create(&p, [2; 16], source(), 4096).unwrap();
    let mut producer = w.producer().unwrap();
    let r = fixture_record();
    producer.observe(&r).unwrap();
    w.append(&r).unwrap();
    let mut s = summary();
    s.state = RxSessionV3State::Failed;
    s.stop_confirmed = false;
    s.first_fault = Some("source loss".into());
    s.frames = 1;
    w.finish(producer.close(s.clone()).unwrap()).unwrap();
    let page = read_rx_v3_stream_page(&p, 0, 1).unwrap();
    assert_eq!(page.records, vec![r]);
    assert_eq!(page.summary, Some(s));
    assert_eq!(page.recovery, RxSessionV3StreamRecovery::Finalized);
    std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
}
#[test]
fn wrong_producer_count_and_content_never_finalize() {
    for case in 0..3 {
        let p = path();
        let mut w = RxSessionV3StreamWriter::create(&p, [3; 16], source(), 4096).unwrap();
        let mut producer = w.producer().unwrap();
        w.append(&record(1)).unwrap();
        if case == 1 {
            producer.observe(&record(2)).unwrap()
        } else if case == 2 {
            producer.observe(&record(1)).unwrap();
            producer.observe(&record(2)).unwrap()
        }
        if case == 0 {
            let other = path();
            let other_w = RxSessionV3StreamWriter::create(&other, [4; 16], source(), 4096).unwrap();
            producer = other_w.producer().unwrap();
            producer.observe(&record(1)).unwrap();
            std::fs::remove_dir_all(other.parent().unwrap()).unwrap();
        }
        assert!(w.finish(producer.close(summary()).unwrap()).is_err());
        let page = read_rx_v3_stream_page(&p, 0, 10).unwrap();
        assert_eq!(page.recovery, RxSessionV3StreamRecovery::Incomplete);
        assert_eq!(page.summary, None);
        assert!(w.append(&record(3)).is_err());
        std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
    }
}
#[test]
fn corruption_truncation_budget_and_limits_preserve_only_verified_prefix() {
    let p = path();
    let mut w = RxSessionV3StreamWriter::create(&p, [5; 16], source(), 4096).unwrap();
    let mut producer = w.producer().unwrap();
    let mut n = 0;
    loop {
        let r = record(n);
        producer.observe(&r).unwrap();
        if w.append(&r).unwrap() == RxSessionV3StreamAppendOutcome::LimitReached {
            break;
        }
        n += 1;
    }
    assert!(n > 0);
    assert!(w.finish(producer.close(summary()).unwrap()).is_err());
    let page = read_rx_v3_stream_page(&p, 0, 2).unwrap();
    assert_eq!(page.recovery, RxSessionV3StreamRecovery::Incomplete);
    assert_eq!(page.verified_records, n);
    assert_eq!(page.next_record, Some(2));
    assert!(read_rx_v3_stream_page(&p, 0, 257).is_err());
    drop(w);
    let original = std::fs::read(&p).unwrap();
    let mut damaged = original.clone();
    let last = damaged.len() - 1;
    damaged[last] ^= 1;
    std::fs::write(&p, damaged).unwrap();
    let page = read_rx_v3_stream_page(&p, 0, 2).unwrap();
    assert_eq!(page.recovery, RxSessionV3StreamRecovery::Damaged);
    assert_eq!(page.verified_records, n - 1);
    assert_eq!(page.summary, None);
    std::fs::write(&p, &original[..original.len() - 1]).unwrap();
    let page = read_rx_v3_stream_page(&p, 0, 2).unwrap();
    assert_eq!(page.recovery, RxSessionV3StreamRecovery::Damaged);
    assert_eq!(page.verified_records, n - 1);
    assert!(RxSessionV3StreamWriter::create(&p, [5; 16], source(), 4096).is_err());
    assert!(
        RxSessionV3StreamWriter::create(p.with_extension("small"), [5; 16], source(), 4095)
            .is_err()
    );
    std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
}

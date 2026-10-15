use cansim_physical::session_v2_recording::*;
use cansim_physical::{GatewayPacketDecodeError, HostReceiptTimeUs};
use cansim_recording_local::{read_rx_v2_archive, save_rx_v2_archive};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

fn path() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let root = std::env::temp_dir().join(format!(
        "cansim-rx-archive-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&root).unwrap();
    root.join("session.csra")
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
        state: RxSessionV2State::Failed,
        stop_confirmed: false,
        frames: 0,
        records: vec![
            RxSessionV2Record::Write {
                at: HostReceiptTimeUs::new(10),
                finished_at: Some(HostReceiptTimeUs::new(11)),
                bytes: vec![1, 2, 0],
                outcome: RxSessionV2WriteOutcome::Uncertain("short write".into()),
            },
            RxSessionV2Record::Read {
                at: HostReceiptTimeUs::new(12),
                bytes: vec![0xff, 0],
            },
            RxSessionV2Record::Framing {
                at: HostReceiptTimeUs::new(12),
                error: GatewayPacketDecodeError::CobsMalformed,
                bootstrap: true,
            },
        ],
        first_fault: Some("retention exhausted".into()),
        omitted_records: 2,
        omitted_bytes: 19,
    }
}
#[test]
fn finalized_file_does_not_launder_fault_or_missing_evidence() {
    let p = path();
    let r = receipt();
    save_rx_v2_archive(&p, source(), &r).unwrap();
    let h = read_rx_v2_archive(&p).unwrap();
    assert_eq!(h.source, source());
    assert_eq!(h.recovery, RxSessionV2ArchiveRecovery::Finalized);
    assert_eq!(h.records, r.records);
    assert_eq!(h.summary, Some(r.summary()));
    assert!(!h.summary.unwrap().stop_confirmed);
    // Create-new is important: a second save cannot silently replace evidence.
    let original = fs::read(&p).unwrap();
    assert!(save_rx_v2_archive(&p, source(), &r).is_err());
    assert_eq!(fs::read(&p).unwrap(), original);
}
#[test]
fn every_truncated_tail_retains_only_verified_ordered_prefix() {
    let p = path();
    let r = receipt();
    save_rx_v2_archive(&p, source(), &r).unwrap();
    let bytes = fs::read(&p).unwrap();
    for cut in 0..bytes.len() {
        fs::write(&p, &bytes[..cut]).unwrap();
        if let Ok(h) = read_rx_v2_archive(&p) {
            assert_ne!(h.recovery, RxSessionV2ArchiveRecovery::Finalized);
            assert!(h.summary.is_none());
            assert_eq!(h.records, r.records[..h.records.len()]);
        }
    }
}
#[test]
fn trailing_corruption_and_unsupported_header_are_not_clean() {
    let p = path();
    save_rx_v2_archive(&p, source(), &receipt()).unwrap();
    let original = fs::read(&p).unwrap();
    let mut bytes = original.clone();
    bytes.push(0);
    fs::write(&p, &bytes).unwrap();
    let h = read_rx_v2_archive(&p).unwrap();
    assert_eq!(h.recovery, RxSessionV2ArchiveRecovery::Damaged);
    assert!(h.summary.is_none());
    bytes = original.clone();
    bytes[8] = 99; // Explicit private schema version, not wire version.
    fs::write(&p, &bytes).unwrap();
    assert!(read_rx_v2_archive(&p).is_err());
    for index in 18..original.len() {
        bytes = original.clone();
        bytes[index] ^= 0x40;
        fs::write(&p, &bytes).unwrap();
        if let Ok(h) = read_rx_v2_archive(&p) {
            assert_ne!(h.recovery, RxSessionV2ArchiveRecovery::Finalized);
            assert!(h.summary.is_none());
            assert_eq!(h.records, receipt().records[..h.records.len()]);
        }
    }
}

#[test]
fn every_record_category_fault_detail_and_closed_state_round_trips() {
    use cansim_physical::gateway_capture_admission_v2::{
        CaptureAdmissionFaultV2 as F, CaptureAdmissionKindV2 as K, CaptureAdmissionRecordV2,
    };
    use cansim_physical::gateway_packet_v2::{GatewayPacketV2, GatewayPacketV2Type};
    use cansim_physical::{GatewayProtocolVersion, GatewayRequestId};
    let faults = [
        F::InvalidPayload,
        F::EnvelopeFault,
        F::MismatchedReady,
        F::ForeignScope,
        F::UnexpectedPacket,
        F::StartRefused,
        F::SequenceGap {
            expected: 42,
            observed: 99,
        },
        F::SequenceOrder {
            expected: u64::MAX,
            observed: 0,
        },
        F::CounterExhausted,
        F::DeviceClock,
        F::SourceLoss,
        F::SourceFault,
        F::ProfileChanged,
        F::StopBoundary,
        F::TxBoundary,
        F::ControllerUnknown,
    ];
    let errors = [
        GatewayPacketDecodeError::EmptyPacket,
        GatewayPacketDecodeError::MissingDelimiter,
        GatewayPacketDecodeError::CobsMalformed,
        GatewayPacketDecodeError::DecodedPacketTooLarge {
            actual: 400,
            max: 256,
        },
        GatewayPacketDecodeError::EncodedPacketTooLarge { max: 256 },
        GatewayPacketDecodeError::PacketTooShort { actual: 1, min: 14 },
        GatewayPacketDecodeError::CrcMismatch {
            expected: 123,
            actual: 456,
        },
        GatewayPacketDecodeError::UnsupportedVersion {
            actual: GatewayProtocolVersion::new(99, 3),
        },
        GatewayPacketDecodeError::UnknownPacketType { value: 255 },
        GatewayPacketDecodeError::UnsupportedFlags { flags: 4 },
        GatewayPacketDecodeError::LengthMismatch {
            declared: 1,
            actual: 20,
        },
    ];
    // This envelope deliberately has no valid body. Historical rejection must
    // survive: requiring a valid payload would lose precisely the fault evidence.
    let malformed = GatewayPacketV2::new(
        GatewayPacketV2Type::Evidence,
        GatewayRequestId::new(0),
        vec![255],
    )
    .unwrap();
    let mut r = receipt();
    for error in errors {
        for bootstrap in [false, true] {
            r.records.push(RxSessionV2Record::Framing {
                at: HostReceiptTimeUs::new(u64::MAX),
                error,
                bootstrap,
            });
        }
    }
    for fault in faults {
        for classification in [
            K::Bootstrap {
                concern: Some(fault),
            },
            K::Fault(fault),
        ] {
            r.records
                .push(RxSessionV2Record::Admission(CaptureAdmissionRecordV2 {
                    packet: malformed.clone(),
                    received_at: HostReceiptTimeUs::new(5),
                    classification,
                }));
        }
    }
    r.records.push(RxSessionV2Record::Unadmitted {
        at: HostReceiptTimeUs::new(1),
        packet: malformed,
    });
    for outcome in [
        RxSessionV2WriteOutcome::Pending,
        RxSessionV2WriteOutcome::LocallyAccepted,
    ] {
        r.records.push(RxSessionV2Record::Write {
            at: HostReceiptTimeUs::new(4),
            finished_at: None,
            bytes: vec![0xff],
            outcome,
        });
    }
    // Saving while a capture was unconfirmed/unfinished must not normalize it
    // into a Stopped receipt merely because the file has a valid terminal entry.
    for state in [
        RxSessionV2State::Discovering,
        RxSessionV2State::AwaitingReady,
        RxSessionV2State::Capturing,
        RxSessionV2State::Stopping,
        RxSessionV2State::Stopped,
        RxSessionV2State::Failed,
    ] {
        r.state = state;
        let p = path();
        save_rx_v2_archive(&p, source(), &r).unwrap();
        let h = read_rx_v2_archive(p).unwrap();
        assert_eq!(h.records, r.records);
        assert_eq!(h.summary, Some(r.summary()));
    }
}

#[test]
fn missing_swapped_and_foreign_entries_never_bridge_a_gap() {
    let p = path();
    save_rx_v2_archive(&p, source(), &receipt()).unwrap();
    let original = fs::read(&p).unwrap();
    let mut offset = 20;
    let mut entries = Vec::new();
    while offset < original.len() {
        let n = u32::from_le_bytes(original[offset..offset + 4].try_into().unwrap()) as usize;
        entries.push(original[offset..offset + n + 8].to_vec());
        offset += n + 8;
    }
    for entries in [
        vec![&entries[1], &entries[2], &entries[3]],
        vec![&entries[1], &entries[0], &entries[2], &entries[3]],
        vec![&entries[0], &entries[2], &entries[3]],
    ] {
        let bytes = [
            original[..20].to_vec(),
            entries.into_iter().flat_map(|v| v.clone()).collect(),
        ]
        .concat();
        fs::write(&p, bytes).unwrap();
        let h = read_rx_v2_archive(&p).unwrap();
        assert_eq!(h.recovery, RxSessionV2ArchiveRecovery::Damaged);
        assert!(h.summary.is_none());
        assert!(h.records.len() <= 1);
    }
    // A valid header from another source cannot validate this chain's entries.
    let other = path();
    let mut foreign = source();
    foreign.adapter = 8;
    foreign.origin = RxSessionV2ArchiveOrigin::LiveEsp32Gateway;
    save_rx_v2_archive(&other, foreign, &receipt()).unwrap();
    let foreign = fs::read(other).unwrap();
    fs::write(&p, [&foreign[..20], &original[20..]].concat()).unwrap();
    let h = read_rx_v2_archive(p).unwrap();
    assert_eq!(h.recovery, RxSessionV2ArchiveRecovery::Damaged);
    assert!(h.records.is_empty());
}

#[test]
fn bounds_refuse_before_creation_and_reader_rejects_oversize_input() {
    let p = path();
    let mut r = receipt();
    r.first_fault = Some("x".repeat(257));
    assert!(save_rx_v2_archive(&p, source(), &r).is_err());
    assert!(!p.exists());
    r = receipt();
    r.records = vec![r.records[0].clone(); 8193];
    assert!(save_rx_v2_archive(&p, source(), &r).is_err());
    assert!(!p.exists());
    r = receipt();
    r.records = vec![RxSessionV2Record::Read {
        at: HostReceiptTimeUs::new(0),
        bytes: vec![1; 4096],
    }];
    assert!(save_rx_v2_archive(&p, source(), &r).is_err());
    assert!(!p.exists());
    let file = fs::File::create(&p).unwrap();
    file.set_len(4 * 1024 * 1024 + 1).unwrap();
    assert!(read_rx_v2_archive(p).is_err());
}

#[test]
fn shared_payload_vectors_round_trip_without_a_second_wire_grammar() {
    use cansim_physical::gateway_capture_admission_v2::{
        CaptureAdmissionFaultV2 as F, CaptureAdmissionKindV2 as K, CaptureAdmissionRecordV2,
    };
    use cansim_physical::gateway_evidence_payload_v2::EvidencePayloadV2;
    use cansim_physical::gateway_packet_v2::GatewayPacketV2Codec;
    use cansim_physical::gateway_session_payload_v2::SessionPayloadV2;
    use cansim_physical::gateway_tx_payload_v2::TxResultPayloadV2;
    let mut r = receipt();
    for corpus in [
        include_str!("../../../hil/fixtures/gateway-session-payload-v2.hex"),
        include_str!("../../../hil/fixtures/gateway-evidence-payload-v2.hex"),
        include_str!("../../../hil/fixtures/gateway-tx-payload-v2.hex"),
    ] {
        for line in corpus.lines().filter(|s| !s.starts_with('#')) {
            let (_, hex) = line.split_once(' ').unwrap();
            let bytes = hex
                .as_bytes()
                .chunks_exact(2)
                .map(|v| u8::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap())
                .collect::<Vec<_>>();
            let packet = GatewayPacketV2Codec::decode_framed(&bytes).unwrap();
            let mut kinds = vec![K::Bootstrap { concern: None }];
            if let Ok(value) = SessionPayloadV2::decode(&packet) {
                kinds.push(K::Control(value));
                if let SessionPayloadV2::Ready(value) = value {
                    for duplicate in [false, true] {
                        kinds.push(K::Ready { value, duplicate });
                    }
                }
                if let SessionPayloadV2::Stopped { next_sequence, .. } = value {
                    for clean in [false, true] {
                        kinds.push(K::Stopped {
                            next_sequence,
                            clean,
                        });
                    }
                }
            }
            if let Ok(value) = EvidencePayloadV2::decode(&packet) {
                for concern in [None, Some(F::ForeignScope)] {
                    kinds.push(K::Evidence {
                        value: value.clone(),
                        concern,
                    });
                }
            }
            if let Ok(value) = TxResultPayloadV2::decode(&packet) {
                for concern in [None, Some(F::ControllerUnknown)] {
                    kinds.push(K::TxEvidence { value, concern });
                }
            }
            for classification in kinds {
                r.records
                    .push(RxSessionV2Record::Admission(CaptureAdmissionRecordV2 {
                        packet: packet.clone(),
                        received_at: HostReceiptTimeUs::new(u64::MAX),
                        classification,
                    }));
            }
        }
    }
    let p = path();
    save_rx_v2_archive(&p, source(), &r).unwrap();
    let h = read_rx_v2_archive(p).unwrap();
    assert_eq!(h.records, r.records);
    // Public derived values cannot disagree with their original packet: refuse
    // the invalid model rather than quietly serializing just one version of it.
    let record = r
        .records
        .iter_mut()
        .find_map(|r| match r {
            RxSessionV2Record::Admission(record)
                if matches!(
                    record.classification,
                    K::Control(SessionPayloadV2::DiscoveryReport(_))
                ) =>
            {
                Some(record)
            }
            _ => None,
        })
        .unwrap();
    record.classification = K::Control(SessionPayloadV2::Discover);
    let p = path();
    assert!(save_rx_v2_archive(&p, source(), &r).is_err());
    assert!(!p.exists());
}

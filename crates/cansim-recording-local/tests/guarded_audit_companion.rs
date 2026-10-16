//! Synthetic gateway-C results and real storage; never a port or live grant.
use cansim_physical::gateway_capture_admission_v2::*;
use cansim_physical::gateway_packet_v2::GatewayPacketV2Codec;
use cansim_physical::gateway_session_payload_v2::*;
use cansim_physical::gateway_tx_payload_v2::*;
use cansim_physical::guarded_audit_v1::*;
use cansim_physical::session_v2_recording::*;
use cansim_physical::{GatewayRequestId, HostReceiptTimeUs};
use cansim_recording_local::{GuardedAuditWriterV1, read_guarded_audit_v1};
use std::path::PathBuf;

fn path() -> PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "cansim-audit-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir(&dir).unwrap();
    dir.join("commands.csga")
}
fn context() -> GuardedAuditContextV1 {
    GuardedAuditContextV1 {
        run_id: [0x42; 16],
        source: RxSessionV2ArchiveSource {
            origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
        scope: TxScopeV2 {
            identity: CaptureIdentityV2 {
                boot: 7,
                capture_epoch: 1,
                nonce: [0x11; 16],
            },
            configuration: 11,
        },
    }
}
fn intent(id: u32) -> RxSessionV2Record {
    let packet = TxRequestPayloadV2 {
        scope: context().scope,
        control: TxControlV2::Arm,
    }
    .to_packet(GatewayRequestId::new(id))
    .unwrap();
    RxSessionV2Record::Write {
        at: HostReceiptTimeUs::new(100),
        finished_at: None,
        bytes: GatewayPacketV2Codec::encode(&packet),
        outcome: RxSessionV2WriteOutcome::Pending,
    }
}
fn dispatched(id: u32) -> RxSessionV2Record {
    let mut r = intent(id);
    if let RxSessionV2Record::Write {
        finished_at,
        outcome,
        ..
    } = &mut r
    {
        *finished_at = Some(HostReceiptTimeUs::new(150));
        *outcome = RxSessionV2WriteOutcome::LocallyAccepted;
    }
    r
}
fn actual_c() -> Vec<CaptureAdmissionRecordV2> {
    actual_c_scenario("mixed", 7)
}
fn actual_c_scenario(scenario: &str, count: usize) -> Vec<CaptureAdmissionRecordV2> {
    let mut admission = CaptureAdmissionV2::new_guarded(
        GatewayRequestId::new(99),
        CaptureProposalV2 {
            boot: 7,
            predecessor_epoch: 0,
            nonce: [0x11; 16],
        },
        500000,
    )
    .unwrap();
    include_str!("../../../hil/fixtures/gateway-guarded-runtime-v2.hex")
        .lines()
        .filter(|l| l.starts_with(&format!("{scenario}.")))
        .take(count)
        .enumerate()
        .map(|(i, l)| {
            let (_, hex) = l.split_once(' ').unwrap();
            let bytes: Vec<_> = hex
                .as_bytes()
                .chunks_exact(2)
                .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
                .collect();
            admission.ingest(
                GatewayPacketV2Codec::decode_framed(&bytes).unwrap(),
                HostReceiptTimeUs::new(200 + i as u64),
            )
        })
        .collect()
}
fn close() -> GuardedAuditCloseV1 {
    GuardedAuditCloseV1 {
        at: HostReceiptTimeUs::new(300),
        reason: GuardedAuditClosureV1::SourceClosed,
    }
}

#[test]
fn real_writer_reopens_original_intent_dispatch_gateway_and_host_facts() {
    let p = path();
    let mut writer = GuardedAuditWriterV1::create(&p, context()).unwrap();
    let r = actual_c();
    let entries = vec![
        GuardedAuditEntryV1::Intent { write: intent(10) },
        GuardedAuditEntryV1::Dispatch {
            intent: 0,
            write: dispatched(10),
        },
        GuardedAuditEntryV1::GatewayEvidence {
            intent: Some(0),
            record: r[1].clone(),
        },
        GuardedAuditEntryV1::GatewayEvidence {
            intent: Some(0),
            record: r[2].clone(),
        },
        GuardedAuditEntryV1::HostDecision {
            intent: Some(0),
            at: HostReceiptTimeUs::new(250),
            reason: GuardedAuditReasonV1::Canceled,
            detail: "operator canceled — not actuator stop".into(),
        },
    ];
    for (i, entry) in entries.iter().enumerate() {
        let ack = writer.append(entry).unwrap();
        assert_eq!(ack.run_id(), context().run_id);
        assert_eq!(ack.entry(), i as u32);
        assert_eq!(writer.acknowledged_entries(), i + 1);
        let reopened = read_guarded_audit_v1(&p).unwrap();
        assert_eq!(reopened.context, context());
        assert_eq!(reopened.entries, entries[..=i]);
        assert_eq!(reopened.recovery, GuardedAuditRecoveryV1::Incomplete);
        assert!(reopened.closed.is_none());
    }
    writer.finish(close()).unwrap();
    let reopened = read_guarded_audit_v1(&p).unwrap();
    assert_eq!(reopened.recovery, GuardedAuditRecoveryV1::Finalized);
    assert_eq!(reopened.closed, Some(close()));
    assert_eq!(reopened.entries, entries);
    assert!(writer.append(&entries[0]).is_err());
}

#[test]
fn uncertainty_and_drop_remain_historical_incomplete_not_success() {
    let p = path();
    let mut writer = GuardedAuditWriterV1::create(&p, context()).unwrap();
    writer
        .append(&GuardedAuditEntryV1::Intent { write: intent(10) })
        .unwrap();
    let mut write = dispatched(10);
    if let RxSessionV2Record::Write { outcome, .. } = &mut write {
        *outcome = RxSessionV2WriteOutcome::Uncertain("flush failed".into());
    }
    let entry = GuardedAuditEntryV1::Dispatch { intent: 0, write };
    writer.append(&entry).unwrap();
    drop(writer);
    let reopened = read_guarded_audit_v1(&p).unwrap();
    assert_eq!(reopened.entries[1], entry);
    assert_eq!(reopened.recovery, GuardedAuditRecoveryV1::Incomplete);
    assert!(reopened.closed.is_none());
}

#[test]
fn changed_intent_or_invalid_reference_latches_without_retry() {
    for variant in 0..7 {
        let p = path();
        let mut writer = GuardedAuditWriterV1::create(&p, context()).unwrap();
        writer
            .append(&GuardedAuditEntryV1::Intent { write: intent(10) })
            .unwrap();
        let mut entry = GuardedAuditEntryV1::Dispatch {
            intent: 0,
            write: dispatched(10),
        };
        match variant {
            0 => entry = GuardedAuditEntryV1::Intent { write: intent(10) },
            1 => {
                if let GuardedAuditEntryV1::Dispatch { intent, .. } = &mut entry {
                    *intent = 99;
                }
            }
            2 => {
                entry = GuardedAuditEntryV1::Dispatch {
                    intent: 0,
                    write: dispatched(11),
                }
            }
            3 => {
                if let GuardedAuditEntryV1::Dispatch {
                    write: RxSessionV2Record::Write { at, .. },
                    ..
                } = &mut entry
                {
                    *at = HostReceiptTimeUs::new(99);
                }
            }
            4 => {
                if let GuardedAuditEntryV1::Dispatch {
                    write: RxSessionV2Record::Write { finished_at, .. },
                    ..
                } = &mut entry
                {
                    *finished_at = Some(HostReceiptTimeUs::new(99));
                }
            }
            5 => {
                entry = GuardedAuditEntryV1::Dispatch {
                    intent: 0,
                    write: intent(10),
                }
            }
            _ => {
                writer.append(&entry).unwrap();
            }
        }
        assert!(writer.append(&entry).is_err());
        let first = writer.first_failure().unwrap().to_owned();
        assert!(
            writer
                .append(&GuardedAuditEntryV1::Intent { write: intent(12) })
                .is_err()
        );
        assert!(writer.finish(close()).is_err());
        assert_eq!(writer.first_failure(), Some(first.as_str()));
        assert_ne!(
            read_guarded_audit_v1(&p).unwrap().recovery,
            GuardedAuditRecoveryV1::Finalized
        );
    }
}

#[test]
fn public_classification_scope_and_foreign_result_do_not_launder_identity() {
    let r = actual_c();
    for variant in 0..3 {
        let p = path();
        let mut writer = GuardedAuditWriterV1::create(&p, context()).unwrap();
        writer
            .append(&GuardedAuditEntryV1::Intent { write: intent(10) })
            .unwrap();
        let mut record = r[1].clone();
        match variant {
            0 => {
                if let CaptureAdmissionKindV2::TxEvidence { ref mut value, .. } =
                    record.classification
                {
                    value.metadata.configuration += 1;
                }
            }
            1 => {
                let mut v = TxResultPayloadV2::decode(&record.packet).unwrap();
                v.metadata.configuration += 1;
                record.packet = v.to_packet(record.packet.request_id()).unwrap();
                record.classification = CaptureAdmissionKindV2::TxEvidence {
                    value: v,
                    concern: None,
                };
            }
            _ => {
                let v = TxResultPayloadV2::decode(&record.packet).unwrap();
                record.packet = v.to_packet(GatewayRequestId::new(999)).unwrap();
            }
        }
        assert!(
            writer
                .append(&GuardedAuditEntryV1::GatewayEvidence {
                    intent: Some(0),
                    record
                })
                .is_err()
        );
        assert_eq!(writer.acknowledged_entries(), 1);
    }
}

#[test]
fn every_truncation_and_corrupt_tail_retains_only_a_verified_prefix() {
    let p = path();
    let mut writer = GuardedAuditWriterV1::create(&p, context()).unwrap();
    writer
        .append(&GuardedAuditEntryV1::Intent { write: intent(10) })
        .unwrap();
    writer
        .append(&GuardedAuditEntryV1::Dispatch {
            intent: 0,
            write: dispatched(10),
        })
        .unwrap();
    writer.finish(close()).unwrap();
    let original = std::fs::read(&p).unwrap();
    let copy = path();
    for end in 0..original.len() {
        std::fs::write(&copy, &original[..end]).unwrap();
        if let Ok(a) = read_guarded_audit_v1(&copy) {
            assert_ne!(a.recovery, GuardedAuditRecoveryV1::Finalized);
            assert!(a.closed.is_none());
            assert!(a.entries.len() <= 2);
        }
    }
    for i in 0..original.len() {
        let mut bytes = original.clone();
        bytes[i] ^= 1;
        std::fs::write(&copy, bytes).unwrap();
        if let Ok(a) = read_guarded_audit_v1(&copy) {
            assert_ne!(a.recovery, GuardedAuditRecoveryV1::Finalized);
            assert!(a.closed.is_none());
        }
    }
    let mut trailing = original;
    trailing.push(0);
    std::fs::write(&copy, trailing).unwrap();
    assert_eq!(
        read_guarded_audit_v1(&copy).unwrap().recovery,
        GuardedAuditRecoveryV1::Damaged
    );
}

#[test]
fn invalid_header_overwrite_and_size_limits_refuse_before_success() {
    let p = path();
    let mut invalid = context();
    invalid.run_id = [0; 16];
    assert!(GuardedAuditWriterV1::create(&p, invalid).is_err());
    assert!(!p.exists());
    let mut writer = GuardedAuditWriterV1::create(&p, context()).unwrap();
    writer.finish(close()).unwrap();
    let before = std::fs::read(&p).unwrap();
    assert!(GuardedAuditWriterV1::create(&p, context()).is_err());
    assert_eq!(std::fs::read(&p).unwrap(), before);
    assert_eq!(
        read_guarded_audit_v1(&p).unwrap().recovery,
        GuardedAuditRecoveryV1::Finalized
    );
    let p = path();
    let mut writer = GuardedAuditWriterV1::create(&p, context()).unwrap();
    let oversized = GuardedAuditEntryV1::HostDecision {
        intent: None,
        at: HostReceiptTimeUs::new(1),
        reason: GuardedAuditReasonV1::SourceFault,
        detail: "x".repeat(257),
    };
    assert!(writer.append(&oversized).is_err());
    assert_eq!(writer.acknowledged_entries(), 0);
}

#[test]
fn finish_cannot_overwrite_a_partial_foreign_tail() {
    use std::io::Write;
    let p = path();
    let mut writer = GuardedAuditWriterV1::create(&p, context()).unwrap();
    writer
        .append(&GuardedAuditEntryV1::Intent { write: intent(10) })
        .unwrap();
    std::fs::OpenOptions::new()
        .append(true)
        .open(&p)
        .unwrap()
        .write_all(&[1])
        .unwrap();
    assert!(
        writer.finish(close()).is_err(),
        "finish must verify exact EOF, not silently overwrite a partial foreign tail"
    );
    assert_ne!(
        read_guarded_audit_v1(&p).unwrap().recovery,
        GuardedAuditRecoveryV1::Finalized
    );
}

#[test]
fn linked_raw_observation_must_have_the_intent_capture_scope() {
    use cansim_physical::gateway_evidence_payload_v2::EvidencePayloadV2;
    let p = path();
    let mut writer = GuardedAuditWriterV1::create(&p, context()).unwrap();
    writer
        .append(&GuardedAuditEntryV1::Intent { write: intent(10) })
        .unwrap();
    let mut record = actual_c()[2].clone();
    let mut value = EvidencePayloadV2::decode(&record.packet).unwrap();
    value.metadata.identity.capture_epoch += 1;
    record.packet = value.to_packet().unwrap();
    record.classification = CaptureAdmissionKindV2::Evidence {
        value,
        concern: None,
    };
    assert!(
        writer
            .append(&GuardedAuditEntryV1::GatewayEvidence {
                intent: Some(0),
                record
            })
            .is_err()
    );
}

#[test]
fn finite_intent_budget_cannot_grow_or_retry_after_exhaustion() {
    let p = path();
    let mut writer = GuardedAuditWriterV1::create(&p, context()).unwrap();
    for id in 1..=128 {
        writer
            .append(&GuardedAuditEntryV1::Intent { write: intent(id) })
            .unwrap();
    }
    assert!(
        writer
            .append(&GuardedAuditEntryV1::Intent { write: intent(129) })
            .is_err()
    );
    assert_eq!(writer.acknowledged_entries(), 128);
    assert!(writer.finish(close()).is_err());
    assert_eq!(read_guarded_audit_v1(&p).unwrap().entries.len(), 128);
}

#[test]
fn structurally_closed_file_preserves_unknown_and_its_later_terminal_as_evidence() {
    let p = path();
    let mut writer = GuardedAuditWriterV1::create(&p, context()).unwrap();
    let r = actual_c_scenario("unknown", 6);
    for record in [&r[4], &r[5]] {
        writer
            .append(&GuardedAuditEntryV1::GatewayEvidence {
                intent: None,
                record: record.clone(),
            })
            .unwrap();
    }
    writer
        .finish(GuardedAuditCloseV1 {
            at: HostReceiptTimeUs::new(300),
            reason: GuardedAuditClosureV1::AuditFault,
        })
        .unwrap();
    let archive = read_guarded_audit_v1(&p).unwrap();
    assert_eq!(
        archive.recovery,
        GuardedAuditRecoveryV1::Finalized,
        "structural closure does not normalize controller uncertainty"
    );
    assert_eq!(
        archive.entries[0],
        GuardedAuditEntryV1::GatewayEvidence {
            intent: None,
            record: r[4].clone()
        }
    );
    assert_eq!(
        archive.entries[1],
        GuardedAuditEntryV1::GatewayEvidence {
            intent: None,
            record: r[5].clone()
        }
    );
}

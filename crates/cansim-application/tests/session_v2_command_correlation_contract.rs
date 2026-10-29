//! Synthetic actual-C results, real codecs/admission and pure host intent.
//! This never writes a port or claims ECU motion. Companion tests separately
//! prove local audit persistence, not live authority restored from a recording.
use cansim_application::*;
use cansim_physical::gateway_capture_admission_v2::*;
use cansim_physical::gateway_packet_v2::GatewayPacketV2Codec;
use cansim_physical::gateway_session_payload_v2::*;
use cansim_physical::gateway_tx_payload_v2::*;
use cansim_physical::{GatewayRequestId, HostReceiptTimeUs};
use std::collections::BTreeMap;

// Process IDs can be reused while old test directories remain on disk. Claim a
// new directory atomically, preserving every pre-existing path and its contents.
fn reserve_test_dir(parent: &std::path::Path, prefix: &str) -> std::io::Result<std::path::PathBuf> {
    for index in 0..10_000 {
        let path = parent.join(format!("{prefix}-{index}"));
        match std::fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(std::io::Error::other("no unused audit test directory"))
}

#[test]
fn temporary_audit_directory_collision_preserves_existing_data() {
    let root = reserve_test_dir(
        &std::env::temp_dir(),
        &format!("cansim-audit-dir-test-{}", std::process::id()),
    )
    .unwrap();
    let first = reserve_test_dir(&root, "case").unwrap();
    std::fs::write(first.join("marker"), b"keep").unwrap();
    let second = reserve_test_dir(&root, "case").unwrap();
    assert_ne!(first, second);
    assert_eq!(std::fs::read(first.join("marker")).unwrap(), b"keep");
    std::fs::remove_dir_all(root).unwrap();
}

fn records(scenario: &str, count: usize) -> Vec<CaptureAdmissionRecordV2> {
    let rows: BTreeMap<_, _> = include_str!("../../../hil/fixtures/gateway-guarded-runtime-v2.hex")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| {
            let (key, hex) = l.split_once(' ').unwrap();
            let bytes: Vec<_> = hex
                .as_bytes()
                .chunks_exact(2)
                .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
                .collect();
            (key, bytes)
        })
        .collect();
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
    (0..count)
        .map(|i| {
            admission.ingest(
                GatewayPacketV2Codec::decode_framed(&rows[format!("{scenario}.{i}").as_str()])
                    .unwrap(),
                HostReceiptTimeUs::new(200 + i as u64),
            )
        })
        .collect()
}
fn scope() -> TxScopeV2 {
    TxScopeV2 {
        identity: CaptureIdentityV2 {
            boot: 7,
            capture_epoch: 1,
            nonce: [0x11; 16],
        },
        configuration: 11,
    }
}
fn write(control: TxControlV2, id: u32) -> RxSessionV2Record {
    let packet = TxRequestPayloadV2 {
        scope: scope(),
        control,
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
fn settled(mut r: RxSessionV2Record) -> RxSessionV2Record {
    let RxSessionV2Record::Write {
        finished_at,
        outcome,
        ..
    } = &mut r
    else {
        panic!()
    };
    *finished_at = Some(HostReceiptTimeUs::new(150));
    *outcome = RxSessionV2WriteOutcome::LocallyAccepted;
    r
}
fn command(control: TxControlV2, id: u32) -> GuardedCommandCorrelationV2 {
    let write = write(control, id);
    let mut c = GuardedCommandCorrelationV2::prepare(&write).unwrap();
    c.settle_dispatch(&settled(write)).unwrap();
    c
}
fn grant(r: &CaptureAdmissionRecordV2) -> [u8; 16] {
    let CaptureAdmissionKindV2::TxEvidence { value, .. } = r.classification else {
        panic!()
    };
    let TxResultBodyV2::Grant { grant_id, .. } = value.body else {
        panic!()
    };
    grant_id
}

#[test]
fn actual_c_enable_target_disable_chain_correlates_without_claiming_effect() {
    let r = records("mixed", 7);
    let mut enable = command(TxControlV2::Arm, 10);
    assert!(
        !enable.observe(&r[0]).unwrap(),
        "receive readiness is not a command reply"
    );
    assert!(enable.observe(&r[1]).unwrap());
    let snapshot = enable.snapshot();
    assert!(matches!(
        snapshot.phase,
        GuardedCommandPhaseV2::GrantObserved { .. }
    ));
    assert_eq!(snapshot.prepared_at, HostReceiptTimeUs::new(100));
    assert_eq!(
        snapshot.dispatch_finished_at,
        Some(HostReceiptTimeUs::new(150))
    );
    assert_eq!(snapshot.last_result.unwrap().received_at, r[1].received_at);
    let mut target = command(
        TxControlV2::MoveTo {
            grant_id: grant(&r[1]),
            target_ticks: 725,
        },
        11,
    );
    assert!(
        !target.observe(&r[2]).unwrap(),
        "periodic CAN status is not command acknowledgement"
    );
    target.observe(&r[3]).unwrap();
    assert_eq!(
        target.snapshot().phase,
        GuardedCommandPhaseV2::AwaitingController { tx_id: 1 }
    );
    assert!(!target.observe(&r[4]).unwrap());
    target.observe(&r[5]).unwrap();
    assert_eq!(
        target.snapshot().phase,
        GuardedCommandPhaseV2::TerminalObserved {
            tx_id: 1,
            outcome: SessionTerminalV2::ControllerSuccess
        }
    );
    assert!(target.snapshot().first_fault.is_none());
    let mut disable = command(
        TxControlV2::Disarm {
            grant_id: grant(&r[1]),
        },
        12,
    );
    disable.observe(&r[6]).unwrap();
    assert_eq!(
        disable.snapshot().phase,
        GuardedCommandPhaseV2::DisableObserved
    );
    assert!(
        target.observe(&r[5]).is_err(),
        "no new completion from duplicate result"
    );
}

#[test]
fn pending_or_changed_dispatch_cannot_be_used_as_success_evidence() {
    let r = records("mixed", 2);
    let pending = write(TxControlV2::Arm, 10);
    let mut c = GuardedCommandCorrelationV2::prepare(&pending).unwrap();
    assert!(c.observe(&r[1]).is_err());
    assert_eq!(
        c.snapshot().first_fault,
        Some(GuardedCommandFaultV2::ReplyBeforeDispatch)
    );
    assert!(c.settle_dispatch(&settled(pending.clone())).is_err());
    for variation in 0..5 {
        let mut c = GuardedCommandCorrelationV2::prepare(&pending).unwrap();
        let mut done = settled(pending.clone());
        if let RxSessionV2Record::Write {
            at,
            bytes,
            outcome,
            finished_at,
        } = &mut done
        {
            match variation {
                0 => bytes[0] ^= 1,
                1 => *at = HostReceiptTimeUs::new(99),
                2 => *finished_at = Some(HostReceiptTimeUs::new(99)),
                3 => *finished_at = None,
                _ => *outcome = RxSessionV2WriteOutcome::Uncertain("partial/flush failure".into()),
            }
        }
        assert!(c.settle_dispatch(&done).is_err());
        assert!(c.observe(&r[1]).is_err());
        assert!(c.snapshot().first_fault.is_some());
    }
    assert!(GuardedCommandCorrelationV2::prepare(&settled(pending)).is_err());
}

fn changed_result(
    r: &CaptureAdmissionRecordV2,
    change: impl FnOnce(&mut TxResultPayloadV2),
) -> CaptureAdmissionRecordV2 {
    let mut r = r.clone();
    let CaptureAdmissionKindV2::TxEvidence { mut value, concern } = r.classification else {
        panic!()
    };
    change(&mut value);
    r.packet = value.to_packet(r.packet.request_id()).unwrap();
    r.classification = CaptureAdmissionKindV2::TxEvidence { value, concern };
    r
}

#[test]
fn wrong_request_scope_or_public_classification_cannot_complete_an_enable() {
    let r = records("mixed", 2);
    for variation in 0..4 {
        let mut changed = r[1].clone();
        match variation {
            0 => {
                let value = TxResultPayloadV2::decode(&changed.packet).unwrap();
                changed.packet = value.to_packet(GatewayRequestId::new(999)).unwrap();
            }
            1 => changed = changed_result(&changed, |v| v.metadata.configuration += 1),
            2 => changed = changed_result(&changed, |v| v.metadata.identity.capture_epoch += 1),
            _ => {
                // Public receipt fields are not a sealed trust boundary.
                if let CaptureAdmissionKindV2::TxEvidence { ref mut value, .. } =
                    changed.classification
                {
                    value.metadata.configuration += 1;
                }
            }
        }
        let mut c = command(TxControlV2::Arm, 10);
        assert!(c.observe(&changed).is_err());
        let first = c.snapshot().first_fault;
        assert!(c.observe(&r[1]).is_err());
        assert_eq!(c.snapshot().first_fault, first);
    }
}

#[test]
fn terminal_needs_original_acceptance_and_matching_tx_id() {
    let r = records("mixed", 7);
    let control = TxControlV2::MoveTo {
        grant_id: grant(&r[1]),
        target_ticks: 725,
    };
    let mut c = command(control, 11);
    assert!(c.observe(&r[5]).is_err());
    let mut c = command(control, 11);
    c.observe(&r[3]).unwrap();
    let wrong = changed_result(&r[5], |v| {
        if let TxResultBodyV2::Terminal { ref mut tx_id, .. } = v.body {
            *tx_id = 2;
        }
    });
    assert!(c.observe(&wrong).is_err());
    assert_eq!(
        c.snapshot().phase,
        GuardedCommandPhaseV2::AwaitingController { tx_id: 1 },
        "failure does not erase admitted work"
    );
    let mut disable = command(
        TxControlV2::Disarm {
            grant_id: [0x77; 16],
        },
        12,
    );
    assert!(disable.observe(&r[6]).is_err());
}

#[test]
fn unknown_and_source_fault_latch_even_without_another_result() {
    let r = records("unknown", 6);
    let mut c = command(
        TxControlV2::MoveTo {
            grant_id: grant(&r[1]),
            target_ticks: 725,
        },
        11,
    );
    c.observe(&r[2]).unwrap();
    assert!(c.observe(&r[4]).is_err());
    assert_eq!(
        c.snapshot().phase,
        GuardedCommandPhaseV2::ControllerUnknown { tx_id: 1 }
    );
    let original = c.snapshot().first_fault;
    assert!(c.observe(&r[5]).is_err());
    assert_eq!(c.snapshot().first_fault, original);
    let mut enable = command(TxControlV2::Arm, 10);
    let mut fault = r[0].clone();
    fault.classification = CaptureAdmissionKindV2::Fault(CaptureAdmissionFaultV2::SourceLoss);
    assert!(enable.observe(&fault).is_err());
    assert!(enable.observe(&r[1]).is_err());
}

#[test]
fn rejection_without_matching_original_request_is_not_correlated_completion() {
    let r = records("stale", 2);
    for missing in [false, true] {
        let result = changed_result(&r[1], |v| {
            if let TxResultBodyV2::Rejected {
                ref mut request,
                ref mut reason,
            } = v.body
                && missing
            {
                *request = None;
                *reason = TxRejectionReasonV2::InvalidRequest;
            }
        });
        let mut c = command(TxControlV2::Arm, result.packet.request_id().value());
        assert!(
            c.observe(&result).is_err(),
            "foreign original scope or missing context cannot complete our request"
        );
    }
}

#[test]
fn matching_rejection_is_a_refusal_not_permission_and_wrong_operation_fails() {
    let r = records("stale", 2);
    for operation in [TxOperationV2::Arm, TxOperationV2::MoveTo] {
        let result = changed_result(&r[1], |v| {
            v.body = TxResultBodyV2::Rejected {
                reason: TxRejectionReasonV2::ControllerFault,
                request: Some(TxRequestContextV2 {
                    scope: scope(),
                    operation,
                }),
            };
        });
        let mut c = command(TxControlV2::Arm, result.packet.request_id().value());
        if operation == TxOperationV2::Arm {
            assert!(c.observe(&result).unwrap());
            assert_eq!(
                c.snapshot().phase,
                GuardedCommandPhaseV2::Rejected {
                    reason: TxRejectionReasonV2::ControllerFault
                }
            );
            assert!(c.snapshot().first_fault.is_none());
            assert_eq!(
                c.snapshot().last_result.unwrap().result,
                TxResultPayloadV2::decode(&result.packet).unwrap()
            );
        } else {
            assert_eq!(
                c.observe(&result),
                Err(GuardedCommandFaultV2::UncorrelatedRejection)
            );
        }
    }
}

#[test]
fn malformed_preparation_and_regressed_or_stopped_capture_fail_closed() {
    for bytes in [vec![], vec![1, 0], vec![1; 4096]] {
        let mut r = write(TxControlV2::Arm, 10);
        if let RxSessionV2Record::Write { bytes: b, .. } = &mut r {
            *b = bytes;
        }
        assert!(GuardedCommandCorrelationV2::prepare(&r).is_err());
    }
    let r = records("mixed", 2);
    let mut old = r[1].clone();
    old.received_at = HostReceiptTimeUs::new(149);
    let mut c = command(TxControlV2::Arm, 10);
    assert_eq!(
        c.observe(&old),
        Err(GuardedCommandFaultV2::HostClockRegression)
    );
    let mut stopped = r[0].clone();
    stopped.classification = CaptureAdmissionKindV2::Stopped {
        next_sequence: 0,
        clean: true,
    };
    let mut c = command(TxControlV2::Arm, 10);
    assert_eq!(
        c.observe(&stopped),
        Err(GuardedCommandFaultV2::CaptureStopped)
    );
    assert!(c.observe(&r[1]).is_err());
    let mut c = command(TxControlV2::Arm, 10);
    assert!(
        c.settle_dispatch(&settled(write(TxControlV2::Arm, 10)))
            .is_err(),
        "settlement is once only"
    );
}

#[test]
fn real_audit_companion_reopens_original_c_result_for_historical_correlation() {
    let dir = reserve_test_dir(
        &std::env::temp_dir(),
        &format!("cansim-audit-correlation-{}", std::process::id()),
    )
    .unwrap();
    let path = dir.join("commands.csga");
    let context = GuardedAuditContextV1 {
        run_id: [0x42; 16],
        source: RxSessionV2ArchiveSource {
            origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
        scope: scope(),
    };
    let mut audit = GuardedAuditRecordingV1::create(&path, context).unwrap();
    let pending = write(TxControlV2::Arm, 10);
    let r = records("mixed", 2);
    audit
        .append(&GuardedAuditEntryV1::Intent {
            write: pending.clone(),
        })
        .unwrap();
    audit
        .append(&GuardedAuditEntryV1::Dispatch {
            intent: 0,
            write: settled(pending),
        })
        .unwrap();
    audit
        .append(&GuardedAuditEntryV1::GatewayEvidence {
            intent: Some(0),
            record: r[1].clone(),
        })
        .unwrap();
    let before_finish = open_guarded_audit_v1(&path).unwrap();
    assert_eq!(before_finish.recovery, GuardedAuditRecoveryV1::Incomplete);
    audit
        .finish(GuardedAuditCloseV1 {
            at: HostReceiptTimeUs::new(300),
            reason: GuardedAuditClosureV1::SourceClosed,
        })
        .unwrap();
    let archive = open_guarded_audit_v1(&path).unwrap();
    assert_eq!(archive.entries, before_finish.entries);
    assert_eq!(archive.recovery, GuardedAuditRecoveryV1::Finalized);
    let GuardedAuditEntryV1::Intent { write } = &archive.entries[0] else {
        panic!()
    };
    let mut correlation = GuardedCommandCorrelationV2::prepare(write).unwrap();
    let GuardedAuditEntryV1::Dispatch { write, .. } = &archive.entries[1] else {
        panic!()
    };
    correlation.settle_dispatch(write).unwrap();
    let GuardedAuditEntryV1::GatewayEvidence { record, .. } = &archive.entries[2] else {
        panic!()
    };
    correlation.observe(record).unwrap();
    assert!(matches!(
        correlation.snapshot().phase,
        GuardedCommandPhaseV2::GrantObserved { .. }
    ));
    assert_eq!(
        correlation.snapshot().last_result.unwrap().result,
        TxResultPayloadV2::decode(&r[1].packet).unwrap()
    );
    // Neither the reader nor historical reducer owns a port or a live grant.
}

#[test]
fn actual_c_result_survives_worker_receipt_reopen_and_historical_correlation() {
    let dir = reserve_test_dir(
        &std::env::temp_dir(),
        &format!("cansim-audit-worker-correlation-{}", std::process::id()),
    )
    .unwrap();
    let path = dir.join("commands.csga");
    let context = GuardedAuditContextV1 {
        run_id: [0x43; 16],
        source: RxSessionV2ArchiveSource {
            origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
        scope: scope(),
    };
    let sink = GuardedAuditRecordingV1::create(&path, context).unwrap();
    let mut worker = GuardedAuditWorkerV1::start(4, sink).unwrap();
    let handle = worker.handle();
    let pending = write(TxControlV2::Arm, 10);
    let r = records("mixed", 2);
    let entries = [
        GuardedAuditEntryV1::Intent {
            write: pending.clone(),
        },
        GuardedAuditEntryV1::Dispatch {
            intent: 0,
            write: settled(pending),
        },
        GuardedAuditEntryV1::GatewayEvidence {
            intent: Some(0),
            record: r[1].clone(),
        },
    ];
    let tickets: Vec<_> = entries.iter().map(|e| worker.submit(e).unwrap()).collect();
    let done = worker
        .finish(GuardedAuditCloseV1 {
            at: HostReceiptTimeUs::new(300),
            reason: GuardedAuditClosureV1::SourceClosed,
        })
        .unwrap();
    assert!(done.finished && done.closed && !done.accepting);
    assert_eq!(done.acknowledged, 3);
    for (index, ticket) in tickets.iter().enumerate() {
        assert_eq!(ticket.record(), &entries[index]);
        let ack = handle.acknowledgement(ticket).unwrap().unwrap();
        assert_eq!(ack.entry() as usize, index);
        assert_eq!(ack.run_id(), context.run_id);
        assert!(ack.matches_entry(ticket.record()));
    }
    let archive = open_guarded_audit_v1(&path).unwrap();
    assert_eq!(archive.recovery, GuardedAuditRecoveryV1::Finalized);
    assert_eq!(archive.context, context);
    assert_eq!(archive.entries, entries);
    let GuardedAuditEntryV1::Intent { write } = &archive.entries[0] else {
        panic!()
    };
    let mut correlation = GuardedCommandCorrelationV2::prepare(write).unwrap();
    let GuardedAuditEntryV1::Dispatch { write, .. } = &archive.entries[1] else {
        panic!()
    };
    correlation.settle_dispatch(write).unwrap();
    let GuardedAuditEntryV1::GatewayEvidence { record, .. } = &archive.entries[2] else {
        panic!()
    };
    correlation.observe(record).unwrap();
    let snapshot = correlation.snapshot();
    assert!(matches!(
        snapshot.phase,
        GuardedCommandPhaseV2::GrantObserved { .. }
    ));
    assert_eq!(snapshot.prepared_at, HostReceiptTimeUs::new(100));
    assert_eq!(
        snapshot.dispatch_finished_at,
        Some(HostReceiptTimeUs::new(150))
    );
    let result = snapshot.last_result.unwrap();
    assert_eq!(result.received_at, r[1].received_at);
    assert_eq!(
        result.result,
        TxResultPayloadV2::decode(&r[1].packet).unwrap()
    );
    // These are historical receipts. Neither a finished file nor an observed
    // grant can authorize a new command on a currently connected gateway.
}

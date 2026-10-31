use cansim_physical::{
    GatewayRequestId,
    gateway_packet_v2::{GatewayPacketV2, GatewayPacketV2Codec},
    gateway_session_payload_v2::{
        CaptureIdentityV2, CaptureProposalV2, CaptureStateV2, RefusalReasonV2, SessionPayloadV2,
        SessionTerminalV2, TxDispositionV2,
    },
    gateway_tx_payload_v2::{
        TxControlV2, TxRejectionReasonV2, TxRequestPayloadV2, TxResultBodyV2, TxResultPayloadV2,
        TxScopeV2,
    },
};
use cansim_rust_gateway_experiment::{Fault, Guarded};

fn send(r: &mut Guarded, packet: GatewayPacketV2, now: u64) {
    for b in GatewayPacketV2Codec::encode(&packet) {
        r.receive_byte(b, now).unwrap();
    }
}
fn drain(r: &mut Guarded) -> Vec<GatewayPacketV2> {
    let mut packets = Vec::new();
    while let Some(bytes) = r.output() {
        packets.push(GatewayPacketV2Codec::decode_framed(&bytes).unwrap());
        r.complete_write(bytes.len()).unwrap();
    }
    packets
}
fn start_packet(epoch: u64, nonce: u8) -> GatewayPacketV2 {
    SessionPayloadV2::Start(CaptureProposalV2 {
        boot: 7,
        predecessor_epoch: epoch,
        nonce: [nonce; 16],
    })
    .to_packet(GatewayRequestId::new(1))
    .unwrap()
}
fn ready() -> (Guarded, TxScopeV2) {
    let mut r = Guarded::new(7, 11);
    send(&mut r, start_packet(0, 1), 0);
    assert_eq!(r.state(), CaptureStateV2::Starting);
    drain(&mut r);
    (
        r,
        TxScopeV2 {
            identity: CaptureIdentityV2 {
                boot: 7,
                capture_epoch: 1,
                nonce: [1; 16],
            },
            configuration: 11,
        },
    )
}
fn tx(r: &mut Guarded, scope: TxScopeV2, id: u32, control: TxControlV2, now: u64) {
    send(
        r,
        TxRequestPayloadV2 { scope, control }
            .to_packet(GatewayRequestId::new(id))
            .unwrap(),
        now,
    );
}
fn results(p: Vec<GatewayPacketV2>) -> Vec<TxResultBodyV2> {
    p.iter()
        .filter_map(|p| TxResultPayloadV2::decode(p).ok().map(|p| p.body))
        .collect()
}
fn arm(r: &mut Guarded, scope: TxScopeV2, now: u64) -> [u8; 16] {
    tx(r, scope, 10, TxControlV2::Arm, now);
    let values = results(drain(r));
    match values[0] {
        TxResultBodyV2::Grant {
            grant_id,
            expires_at_us,
        } => {
            assert_eq!(expires_at_us, now + 30_000_000);
            grant_id
        }
        _ => panic!("expected grant"),
    }
}
fn target(r: &mut Guarded, scope: TxScopeV2, grant_id: [u8; 16], now: u64) {
    tx(
        r,
        scope,
        11,
        TxControlV2::MoveTo {
            grant_id,
            target_ticks: 500,
        },
        now,
    );
}

#[test]
fn target_has_full_scope_one_use_fixed_payload_and_truthful_stop_disposition() {
    let (mut r, s) = ready();
    target(&mut r, s, [9; 16], 1);
    assert!(matches!(
        results(drain(&mut r))[0],
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::NotArmed,
            ..
        }
    ));
    let g = arm(&mut r, s, 2);
    let mut foreign = s;
    foreign.configuration += 1;
    target(&mut r, foreign, g, 3);
    assert!(matches!(
        results(drain(&mut r))[0],
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::StaleScope,
            ..
        }
    ));
    target(&mut r, s, g, 4);
    let mut calls = 0;
    assert!(
        r.dispatch(5, |frame| {
            calls += 1;
            assert_eq!(frame.identifier().raw(), 0x100);
            assert_eq!(frame.payload(), Some(&[244, 1, 1][..]));
            true
        })
        .unwrap()
    );
    assert_eq!(calls, 1);
    assert!(!r.dispatch(6, |_| panic!("must not retry")).unwrap());
    target(&mut r, s, g, 7);
    assert!(results(drain(&mut r)).iter().any(|v| matches!(
        v,
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::AlreadyConsumed,
            ..
        }
    )));
    assert!(
        !r.complete(99, Some(SessionTerminalV2::ControllerSuccess), 8)
            .unwrap()
    );
    assert_eq!(r.controller_tx_id(), Some(1));
    send(
        &mut r,
        SessionPayloadV2::Stop(s.identity)
            .to_packet(GatewayRequestId::new(20))
            .unwrap(),
        9,
    );
    assert_eq!(r.state(), CaptureStateV2::Stopping);
    assert!(drain(&mut r).is_empty());
    assert!(
        r.complete(1, Some(SessionTerminalV2::ControllerSuccess), 10)
            .unwrap()
    );
    let p = drain(&mut r);
    assert!(matches!(
        TxResultPayloadV2::decode(&p[0]).unwrap().body,
        TxResultBodyV2::Terminal { tx_id: 1, .. }
    ));
    assert!(matches!(
        SessionPayloadV2::decode(&p[1]).unwrap(),
        SessionPayloadV2::Stopped {
            disposition: TxDispositionV2::Terminal { tx_id: 1, .. },
            ..
        }
    ));
    assert_eq!(r.state(), CaptureStateV2::Stopped);
}

#[test]
fn final_expiry_and_queue_refusal_cannot_retry_or_orphan_intent() {
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    target(&mut r, s, g, 1);
    assert!(
        !r.dispatch(30_000_000, |_| panic!("expired at final boundary"))
            .unwrap()
    );
    assert!(matches!(
        results(drain(&mut r))[0],
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::Expired,
            ..
        }
    ));
    let g = arm(&mut r, s, 30_000_001);
    target(&mut r, s, g, 30_000_002);
    assert!(!r.dispatch(30_000_003, |_| false).unwrap());
    assert_eq!(r.controller_tx_id(), None);
    assert!(
        !r.dispatch(30_000_004, |_| panic!("queue refusal is not retryable"))
            .unwrap()
    );
    target(&mut r, s, g, 30_000_005);
    let v = results(drain(&mut r));
    assert!(v.iter().any(|v| matches!(
        v,
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::ControllerQueueUnavailable,
            ..
        }
    )));
    assert!(v.iter().any(|v| matches!(
        v,
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::AlreadyConsumed,
            ..
        }
    )));
}

#[test]
fn late_disarm_revokes_only_its_retained_grant_without_extending_move_permission() {
    for now in [29_999_999, 30_000_000, 40_000_000] {
        let (mut r, s) = ready();
        let g = arm(&mut r, s, 0);
        target(&mut r, s, g, 1);
        assert!(r.dispatch(2, |_| true).unwrap());
        drain(&mut r);
        r.complete(1, Some(SessionTerminalV2::ControllerSuccess), 3)
            .unwrap();
        drain(&mut r);
        tx(&mut r, s, 12, TxControlV2::Disarm { grant_id: g }, now);
        assert_eq!(
            results(drain(&mut r)),
            [TxResultBodyV2::Disarmed { grant_id: g }]
        );
        assert!(
            !r.dispatch(now, |_| panic!("revocation cannot send CAN"))
                .unwrap()
        );
        target(&mut r, s, g, now + 1);
        assert!(matches!(
            results(drain(&mut r))[0],
            TxResultBodyV2::Rejected {
                reason: TxRejectionReasonV2::NotArmed,
                ..
            }
        ));
        let next = arm(&mut r, s, now + 2);
        assert_ne!(next, g); // New permission needs an explicit fresh Arm/token.
    }
}

#[test]
fn late_wrong_token_or_scope_cannot_revoke_the_retained_grant() {
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    let mut foreign = s;
    foreign.identity.nonce = [2; 16];
    tx(
        &mut r,
        foreign,
        12,
        TxControlV2::Disarm { grant_id: g },
        30_000_000,
    );
    assert!(matches!(
        results(drain(&mut r))[0],
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::StaleScope,
            ..
        }
    ));
    let mut wrong = g;
    wrong[0] ^= 1;
    tx(
        &mut r,
        s,
        13,
        TxControlV2::Disarm { grant_id: wrong },
        30_000_001,
    );
    assert!(matches!(
        results(drain(&mut r))[0],
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::GrantMismatch,
            ..
        }
    ));
    tx(
        &mut r,
        s,
        14,
        TxControlV2::Disarm { grant_id: g },
        30_000_002,
    );
    assert_eq!(
        results(drain(&mut r)),
        [TxResultBodyV2::Disarmed { grant_id: g }]
    );
    assert!(
        !r.dispatch(30_000_003, |_| panic!("invalid or revoked grant"))
            .unwrap()
    );
}

#[test]
fn late_disarm_does_not_retire_live_controller_or_invent_a_discarded_grant() {
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    target(&mut r, s, g, 1);
    r.dispatch(2, |_| true).unwrap();
    drain(&mut r);
    tx(
        &mut r,
        s,
        12,
        TxControlV2::Disarm { grant_id: g },
        30_000_000,
    );
    assert_eq!(
        results(drain(&mut r)),
        [TxResultBodyV2::Disarmed { grant_id: g }]
    );
    assert_eq!(r.controller_tx_id(), Some(1));
    tx(&mut r, s, 13, TxControlV2::Arm, 30_000_001);
    assert!(matches!(
        results(drain(&mut r))[0],
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::ControllerFault,
            ..
        }
    ));

    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    target(&mut r, s, g, 30_000_000);
    assert!(matches!(
        results(drain(&mut r))[0],
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::Expired,
            ..
        }
    ));
    tx(
        &mut r,
        s,
        12,
        TxControlV2::Disarm { grant_id: g },
        30_000_001,
    );
    assert!(matches!(
        results(drain(&mut r))[0],
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::NotArmed,
            ..
        }
    ));
    assert!(
        !r.dispatch(30_000_002, |_| panic!("expired move cannot enqueue"))
            .unwrap()
    );
}

#[test]
fn wrong_disarm_reserves_only_its_rejection_not_a_foreign_intent_cancellation() {
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    target(&mut r, s, g, 1);
    let mut wrong = g;
    wrong[0] ^= 1;
    // Three rejections leave just one ordinary output slot. A wrong token
    // cannot cancel the pending target and needs only its own rejection slot.
    for id in 20..23 {
        tx(
            &mut r,
            s,
            id,
            TxControlV2::MoveTo {
                grant_id: wrong,
                target_ticks: 500,
            },
            2,
        );
    }
    tx(&mut r, s, 23, TxControlV2::Disarm { grant_id: wrong }, 3);
    assert_eq!(r.failure(), None);
    let packets = drain(&mut r);
    assert_eq!(packets.len(), 4);
    assert!(results(packets).iter().all(|v| matches!(
        v,
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::GrantMismatch,
            ..
        }
    )));
    // The legitimate grant/intent survived the foreign request.
    assert!(r.dispatch(4, |_| true).unwrap());
    assert_eq!(r.controller_tx_id(), Some(1));
}

#[test]
fn matching_disarm_still_reserves_cancellation_and_ack_before_mutation() {
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    target(&mut r, s, g, 1);
    let mut wrong = g;
    wrong[0] ^= 1;
    for id in 20..23 {
        tx(
            &mut r,
            s,
            id,
            TxControlV2::MoveTo {
                grant_id: wrong,
                target_ticks: 500,
            },
            2,
        );
    }
    let packet = TxRequestPayloadV2 {
        scope: s,
        control: TxControlV2::Disarm { grant_id: g },
    }
    .to_packet(GatewayRequestId::new(23))
    .unwrap();
    let result = GatewayPacketV2Codec::encode(&packet)
        .into_iter()
        .try_for_each(|b| r.receive_byte(b, 30_000_000));
    assert_eq!(result, Err(Fault::Capacity));
    assert_eq!(r.failure(), Some(Fault::Capacity));
    assert_eq!(r.controller_tx_id(), None);
    assert_eq!(
        r.dispatch(30_000_001, |_| panic!("capacity failure cannot enqueue")),
        Err(Fault::Capacity)
    );
}

#[test]
fn fresh_start_cancels_old_intent_before_new_floor_but_retry_does_not_revoke() {
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    target(&mut r, s, g, 1);
    send(&mut r, start_packet(0, 1), 2); // Exact active retry: immutable Ready, no revocation.
    drain(&mut r);
    send(&mut r, start_packet(1, 2), 3);
    let p = drain(&mut r);
    let cancellation = TxResultPayloadV2::decode(&p[0]).unwrap();
    assert_eq!(cancellation.metadata.identity, s.identity);
    assert!(matches!(
        cancellation.body,
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::SessionFenced,
            ..
        }
    ));
    let SessionPayloadV2::Ready(boundary) = SessionPayloadV2::decode(&p[1]).unwrap() else {
        panic!()
    };
    assert_eq!(
        boundary.next_sequence,
        cancellation.metadata.stream_sequence + 1
    );
    assert!(!r.dispatch(4, |_| panic!("canceled intent")).unwrap());
}

#[test]
fn unknown_keeps_controller_live_and_blocks_replacement_and_new_arm() {
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    target(&mut r, s, g, 1);
    r.dispatch(2, |_| true).unwrap();
    drain(&mut r);
    r.complete(1, None, 3).unwrap();
    drain(&mut r);
    send(&mut r, start_packet(1, 2), 4);
    assert!(matches!(
        SessionPayloadV2::decode(&drain(&mut r)[0]).unwrap(),
        SessionPayloadV2::Refused {
            reason: RefusalReasonV2::Busy,
            ..
        }
    ));
    tx(&mut r, s, 12, TxControlV2::Arm, 5);
    assert!(matches!(
        results(drain(&mut r))[0],
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::ControllerFault,
            ..
        }
    ));
    tx(
        &mut r,
        s,
        13,
        TxControlV2::Disarm { grant_id: g },
        30_000_000,
    );
    assert_eq!(
        results(drain(&mut r)),
        [TxResultBodyV2::Disarmed { grant_id: g }]
    );
    assert_eq!(r.controller_tx_id(), Some(1));
    assert!(
        !r.dispatch(30_000_001, |_| panic!("unknown cannot retry"))
            .unwrap()
    );
}

#[test]
fn source_fault_freezes_evidence_but_allows_only_failed_discovery_until_short_write() {
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    target(&mut r, s, g, 1);
    r.dispatch(2, |_| true).unwrap();
    r.source_failed(3);
    assert_eq!(r.failure(), Some(Fault::Source));
    assert_eq!(r.controller_tx_id(), Some(1));
    assert!(r.output().is_none()); // Accepted/Unknown remain frozen, not claimed delivered.
    send(
        &mut r,
        SessionPayloadV2::Discover
            .to_packet(GatewayRequestId::new(99))
            .unwrap(),
        4,
    );
    let bytes = r.output().unwrap();
    assert!(
        matches!(SessionPayloadV2::decode(&GatewayPacketV2Codec::decode_framed(&bytes).unwrap()).unwrap(),SessionPayloadV2::DiscoveryReport(v) if v.state==CaptureStateV2::Failed)
    );
    assert!(r.complete_write(bytes.len() - 1).is_err());
    r.source_failed(5);
    send(
        &mut r,
        SessionPayloadV2::Discover
            .to_packet(GatewayRequestId::new(100))
            .unwrap(),
        6,
    );
    assert!(r.output().is_none());
    assert_eq!(r.failure(), Some(Fault::Source));
}

#[test]
fn diagnostic_query_cannot_drain_frozen_accepted_unknown_or_retire_live_work() {
    use cansim_physical::gateway_fault_payload_v2::*;
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    target(&mut r, s, g, 1);
    r.dispatch(2, |_| true).unwrap();
    r.record_first_fault(FirstFault {
        reason: FaultReason::CanAlert,
        stage: FaultStage::Alerts,
        device_time_us: Some(3),
        error_code: -1102,
        alerts: Some(512), // Pinned HAL BusError bit, synthetic fault input.
        status: Err(259),
    });
    r.source_failed(3);
    assert!(r.output().is_none());
    send(&mut r, fault_request(GatewayRequestId::new(90)).unwrap(), 4);
    let bytes = r.output().unwrap();
    let report =
        FaultReport::decode(&GatewayPacketV2Codec::decode_framed(&bytes).unwrap()).unwrap();
    assert_eq!(report.capture_epoch, 1);
    assert!(report.first.is_some());
    r.complete_write(bytes.len()).unwrap();
    assert!(r.output().is_none());
    assert_eq!(r.controller_tx_id(), Some(1));
    assert_eq!(r.failure(), Some(Fault::Source));
    assert!(
        r.dispatch(5, |_| panic!("diagnostic cannot retry work"))
            .is_err()
    );
}

#[test]
fn capacity_and_backwards_clock_prevent_irreversible_enqueue() {
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    target(&mut r, s, g, 1);
    for i in 0..3 {
        send(
            &mut r,
            SessionPayloadV2::Discover
                .to_packet(GatewayRequestId::new(50 + i))
                .unwrap(),
            2,
        );
    }
    assert_eq!(
        r.dispatch(3, |_| panic!("must reserve Accepted and Terminal first")),
        Err(Fault::Capacity)
    );
    assert_eq!(r.controller_tx_id(), None);
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 10);
    target(&mut r, s, g, 11);
    assert_eq!(
        r.dispatch(9, |_| panic!("clock regression")),
        Err(Fault::Clock)
    );
    assert_eq!(r.controller_tx_id(), None);
}

#[test]
fn old_alert_is_drained_without_completing_future_work_and_conflict_is_unknown() {
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    target(&mut r, s, g, 1);
    r.controller_alerts(false, true, false, 2).unwrap(); // Old success before enqueue.
    r.dispatch(3, |_| true).unwrap();
    assert_eq!(r.controller_tx_id(), Some(1));
    assert!(matches!(
        results(drain(&mut r))[0],
        TxResultBodyV2::Accepted { tx_id: 1 }
    ));
    assert_eq!(
        r.controller_alerts(false, true, true, 4),
        Err(Fault::Source)
    );
    assert_eq!(r.controller_tx_id(), Some(1));
    assert_eq!(r.failure(), Some(Fault::Source));
    assert!(r.output().is_none());
}

#[test]
fn expiry_request_retires_original_intent_and_failed_parser_discards_old_partial() {
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    target(&mut r, s, g, 1);
    tx(
        &mut r,
        s,
        12,
        TxControlV2::Disarm { grant_id: g },
        30_000_000,
    );
    let packets = drain(&mut r);
    assert_eq!(
        packets
            .iter()
            .map(|p| p.request_id().value())
            .collect::<Vec<_>>(),
        [11, 12]
    );
    let values = results(packets);
    assert!(matches!(
        values[0],
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::Expired,
            ..
        }
    ));
    assert_eq!(values[1], TxResultBodyV2::Disarmed { grant_id: g });
    assert!(
        !r.dispatch(30_000_000, |_| panic!("expired intent was retired"))
            .unwrap()
    );
    let g = arm(&mut r, s, 30_000_001);
    target(&mut r, s, g, 30_000_002);
    assert!(r.dispatch(30_000_003, |_| true).unwrap());
    drain(&mut r);
    let p = SessionPayloadV2::Discover
        .to_packet(GatewayRequestId::new(80))
        .unwrap();
    let b = GatewayPacketV2Codec::encode(&p);
    for v in &b[..4] {
        r.receive_byte(*v, 30_000_004).unwrap();
    }
    r.source_failed(30_000_005);
    for v in &b[4..] {
        r.receive_byte(*v, 30_000_006).unwrap();
    }
    assert!(r.output().is_none());
    send(&mut r, p, 30_000_007);
    assert_eq!(drain(&mut r).len(), 1);
}

#[test]
fn sdk_write_error_on_failed_diagnostic_can_never_reopen_or_retry_output() {
    let (mut r, _) = ready();
    r.source_failed(1);
    send(
        &mut r,
        SessionPayloadV2::Discover
            .to_packet(GatewayRequestId::new(90))
            .unwrap(),
        2,
    );
    assert!(r.output().is_some());
    r.write_failed(); // SDK Err, not merely a known short count.
    assert!(r.output().is_none());
    r.source_failed(3);
    send(
        &mut r,
        SessionPayloadV2::Discover
            .to_packet(GatewayRequestId::new(91))
            .unwrap(),
        4,
    );
    assert!(r.output().is_none());
    assert_eq!(r.failure(), Some(Fault::Source));
}

#[test]
fn malformed_semantic_payload_cannot_consume_permission_and_disarm_cancels_before_reply() {
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    let valid = TxRequestPayloadV2 {
        scope: s,
        control: TxControlV2::MoveTo {
            grant_id: g,
            target_ticks: 500,
        },
    }
    .to_packet(GatewayRequestId::new(11))
    .unwrap();
    for (offset, value) in [(59, 0), (58, 4), (58, 255)] {
        let mut bytes = valid.payload().to_vec();
        bytes[offset] = value;
        let bad = GatewayPacketV2::new(valid.packet_type(), valid.request_id(), bytes).unwrap();
        send(&mut r, bad, 1);
        assert!(
            !r.dispatch(1, |_| panic!("invalid enabled/range must not enqueue"))
                .unwrap()
        );
        assert!(drain(&mut r).is_empty());
    }
    target(&mut r, s, g, 3);
    tx(&mut r, s, 12, TxControlV2::Disarm { grant_id: g }, 4);
    let values = results(drain(&mut r));
    assert!(matches!(
        values[0],
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::SessionFenced,
            ..
        }
    ));
    assert!(matches!(values[1], TxResultBodyV2::Disarmed { .. }));
    assert!(
        !r.dispatch(5, |_| panic!("Disarm canceled pending intent"))
            .unwrap()
    );
}

#[test]
fn stop_cancels_pre_controller_work_before_immutable_stopped_boundary() {
    let (mut r, s) = ready();
    let g = arm(&mut r, s, 0);
    target(&mut r, s, g, 1);
    let stop = SessionPayloadV2::Stop(s.identity)
        .to_packet(GatewayRequestId::new(20))
        .unwrap();
    send(&mut r, stop.clone(), 2);
    let packets = drain(&mut r);
    let result = TxResultPayloadV2::decode(&packets[0]).unwrap();
    assert!(matches!(
        result.body,
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::SessionFenced,
            ..
        }
    ));
    assert!(
        matches!(SessionPayloadV2::decode(&packets[1]).unwrap(),SessionPayloadV2::Stopped{next_sequence,disposition:TxDispositionV2::None,..} if next_sequence==result.metadata.stream_sequence+1)
    );
    send(&mut r, stop, 3);
    assert_eq!(drain(&mut r), vec![packets[1].clone()]);
    assert!(!r.dispatch(4, |_| panic!("stopped intent")).unwrap());
}

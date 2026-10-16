//! Real C result production through the real host intake, never host TX intent.
use cansim_application::*;
use cansim_physical::HostReceiptTimeUs;
use cansim_physical::gateway_packet_v2::GatewayPacketV2Codec;
use cansim_physical::gateway_session_payload_v2::SessionPayloadV2;
use cansim_physical::gateway_tx_payload_v2::{
    TxControlV2, TxRequestPayloadV2, TxResultBodyV2, TxResultPayloadV2, TxScopeV2,
};
use cansim_physical::{GatewayRequestId, gateway_capture_admission_v2::CaptureAdmissionKindV2};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, VecDeque},
    rc::Rc,
};

fn rows(text: &str) -> BTreeMap<String, Vec<u8>> {
    text.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (key, hex) = l.split_once(' ').unwrap();
            (
                key.into(),
                hex.as_bytes()
                    .chunks_exact(2)
                    .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
                    .collect(),
            )
        })
        .collect()
}
fn guarded() -> BTreeMap<String, Vec<u8>> {
    rows(include_str!(
        "../../../hil/fixtures/gateway-guarded-runtime-v2.hex"
    ))
}
fn persisted(receipt: &RxSessionV2Receipt) -> RxSessionV2Archive {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "cansim-guarded-observer-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("capture.csra");
    save_rx_session_v2_archive(
        &path,
        RxSessionV2ArchiveSource {
            origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
        receipt,
    )
    .unwrap();
    let reopened = open_rx_session_v2_archive(&path).unwrap();
    assert_eq!(reopened.records, receipt.records);
    assert_eq!(reopened.summary, Some(receipt.summary()));
    let page = open_rx_session_v2_archive_page(path, 0, 256).unwrap();
    assert_eq!(page.verified_records, receipt.records.len());
    assert_eq!(
        page.records,
        receipt.records[..receipt.records.len().min(256)]
    );
    reopened
}
struct Port {
    incoming: VecDeque<u8>,
    replies: VecDeque<Vec<u8>>,
    width: usize,
    writes: Rc<RefCell<Vec<Vec<u8>>>>,
    registry: ConnectionReservationRegistry,
    closed: Rc<Cell<bool>>,
}
impl RxSessionV2Port for Port {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        let packet = GatewayPacketV2Codec::decode_framed(bytes).unwrap();
        assert!(
            matches!(
                SessionPayloadV2::decode(&packet).unwrap(),
                SessionPayloadV2::Discover | SessionPayloadV2::Start(_) | SessionPayloadV2::Stop(_)
            ),
            "observer must never write Arm/target/Disarm"
        );
        self.writes.borrow_mut().push(bytes.to_vec());
        self.incoming.extend(
            self.replies
                .pop_front()
                .expect("one reply per capture-control write"),
        );
        Ok(())
    }
    fn read(&mut self, bytes: &mut [u8]) -> Result<usize, String> {
        let n = bytes.len().min(self.width).min(self.incoming.len());
        for b in &mut bytes[..n] {
            *b = self.incoming.pop_front().unwrap();
        }
        Ok(n)
    }
}
impl Drop for Port {
    fn drop(&mut self) {
        assert!(
            self.registry
                .claim(ConnectionReservationTarget::ExclusiveFallback, "close seam")
                .is_err()
        );
        self.closed.set(true);
    }
}
fn port(
    registry: &ConnectionReservationRegistry,
    width: usize,
    start: Vec<u8>,
    stop: Vec<u8>,
) -> Port {
    let rx = rows(include_str!("../../../hil/fixtures/session-v2-rx-cli.hex"));
    Port {
        incoming: VecDeque::new(),
        replies: VecDeque::from([rx["read.0"].clone(), start, stop]),
        width,
        writes: Rc::default(),
        registry: registry.clone(),
        closed: Rc::default(),
    }
}
fn poll_until<P: RxSessionV2Port, C: FnMut() -> u64>(
    owner: &mut RxSessionV2Owner<P, C>,
    state: RxSessionV2State,
    tx: usize,
) {
    for _ in 0..4096 {
        owner.poll();
        let observed = owner.records().iter().filter(|r| matches!(r, RxSessionV2Record::Admission(a) if matches!(a.classification, CaptureAdmissionKindV2::TxEvidence { .. }))).count();
        if owner.state() == state && observed >= tx {
            return;
        }
    }
    panic!(
        "observer did not reach {state:?}: {:?}",
        owner.first_fault()
    );
}

#[test]
fn actual_c_mixed_results_share_rx_horizon_and_round_trip_without_control_writes() {
    let g = guarded();
    for width in [1, 7, 256] {
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        let start = (0..7)
            .flat_map(|i| g[&format!("mixed.{i}")].clone())
            .collect();
        let p = port(&registry, width, start, g["mixed.7"].clone());
        let writes = p.writes.clone();
        let closed = p.closed.clone();
        let mut owner = RxSessionV2Owner::open_guarded_observer(
            &registry,
            [0x11; 16],
            500000,
            RxSessionV2Limits::default(),
            || Ok(p),
            || 10,
        )
        .unwrap();
        assert!(
            registry
                .claim(
                    ConnectionReservationTarget::ExclusiveFallback,
                    "competing source"
                )
                .is_err()
        );
        poll_until(&mut owner, RxSessionV2State::Capturing, 4);
        assert_eq!(
            owner.frames(),
            2,
            "TX result records are not CAN observations"
        );
        assert!(owner.first_fault().is_none());
        owner.request_stop();
        poll_until(&mut owner, RxSessionV2State::Stopped, 4);
        let receipt = owner.close();
        assert!(receipt.stop_confirmed && closed.get());
        assert_eq!(writes.borrow().len(), 3);
        assert!(
            registry
                .claim(ConnectionReservationTarget::ExclusiveFallback, "released")
                .is_ok()
        );
        let archive = persisted(&receipt);
        assert_eq!(archive.recovery, RxSessionV2ArchiveRecovery::Finalized);
        // Real owner intake → real writer/reader → command consumer. Host
        // intents below are synthetic and are not persisted audit tickets.
        let results: Vec<_> = archive
            .records
            .iter()
            .filter_map(|r| match r {
                RxSessionV2Record::Admission(a)
                    if matches!(a.classification, CaptureAdmissionKindV2::TxEvidence { .. }) =>
                {
                    Some(a)
                }
                _ => None,
            })
            .collect();
        let grant = TxResultPayloadV2::decode(&results[0].packet).unwrap();
        let TxResultBodyV2::Grant { grant_id, .. } = grant.body else {
            panic!()
        };
        for (control, indices) in [
            (TxControlV2::Arm, vec![0]),
            (
                TxControlV2::MoveTo {
                    grant_id,
                    target_ticks: 725,
                },
                vec![1, 2],
            ),
            (TxControlV2::Disarm { grant_id }, vec![3]),
        ] {
            let packet = TxRequestPayloadV2 {
                scope: TxScopeV2 {
                    identity: grant.metadata.identity,
                    configuration: grant.metadata.configuration,
                },
                control,
            }
            .to_packet(results[indices[0]].packet.request_id())
            .unwrap();
            let mut intent = RxSessionV2Record::Write {
                at: HostReceiptTimeUs::new(1),
                finished_at: None,
                bytes: GatewayPacketV2Codec::encode(&packet),
                outcome: RxSessionV2WriteOutcome::Pending,
            };
            let mut command = GuardedCommandCorrelationV2::prepare(&intent).unwrap();
            if let RxSessionV2Record::Write {
                finished_at,
                outcome,
                ..
            } = &mut intent
            {
                *finished_at = Some(HostReceiptTimeUs::new(2));
                *outcome = RxSessionV2WriteOutcome::LocallyAccepted;
            }
            command.settle_dispatch(&intent).unwrap();
            for index in indices {
                command.observe(results[index]).unwrap();
            }
            assert!(command.snapshot().first_fault.is_none());
            assert_eq!(
                command.snapshot().last_result.unwrap().received_at,
                HostReceiptTimeUs::new(10)
            );
        }
    }
}

#[test]
fn default_rx_owner_still_rejects_guarded_results() {
    let g = guarded();
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let p = port(
        &registry,
        256,
        [g["terminal.0"].clone(), g["terminal.1"].clone()].concat(),
        vec![],
    );
    let writes = p.writes.clone();
    let mut owner = RxSessionV2Owner::open(
        &registry,
        [0x11; 16],
        500000,
        RxSessionV2Limits::default(),
        || Ok(p),
        || 10,
    )
    .unwrap();
    poll_until(&mut owner, RxSessionV2State::Failed, 0);
    assert!(owner.first_fault().is_some());
    owner.request_stop();
    owner.poll();
    assert_eq!(
        writes.borrow().len(),
        2,
        "fault does not auto-arm/retry/Stop"
    );
}

#[test]
fn actual_unknown_result_latches_owner_despite_known_terminal_tail() {
    let g = guarded();
    for (width, tail) in [1, 7, 256]
        .into_iter()
        .flat_map(|w| [(w, false), (w, true)])
    {
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        // Stop the producer exactly at Unknown too: a later packet would
        // expose the admission latch and could mask missing outer propagation.
        let start = (0..if tail { 6 } else { 5 })
            .flat_map(|i| g[&format!("unknown.{i}")].clone())
            .collect();
        let p = port(&registry, width, start, vec![]);
        let writes = p.writes.clone();
        let mut owner = RxSessionV2Owner::open_guarded_observer(
            &registry,
            [0x11; 16],
            500000,
            RxSessionV2Limits::default(),
            || Ok(p),
            || 10,
        )
        .unwrap();
        poll_until(&mut owner, RxSessionV2State::Failed, 3);
        let fault = owner.first_fault().unwrap().to_owned();
        assert!(fault.contains("ControllerUnknown"));
        owner.poll();
        owner.request_stop();
        assert_eq!(owner.first_fault(), Some(fault.as_str()));
        assert_eq!(writes.borrow().len(), 2);
        let receipt = owner.close();
        assert!(!receipt.stop_confirmed);
        // Structural file finalization must not launder the failed capture.
        let reopened = persisted(&receipt);
        assert_eq!(reopened.summary.unwrap().first_fault, Some(fault));
    }
}

#[test]
fn derived_wrong_terminal_correlation_cannot_advance_owner_or_become_clean() {
    let g = guarded();
    let packet = GatewayPacketV2Codec::decode_framed(&g["terminal.4"]).unwrap();
    let value = TxResultPayloadV2::decode(&packet).unwrap();
    assert!(matches!(value.body, TxResultBodyV2::Terminal { .. }));
    let wrong = GatewayPacketV2Codec::encode(&value.to_packet(GatewayRequestId::new(999)).unwrap());
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let p = port(
        &registry,
        256,
        [
            g["terminal.0"].clone(),
            g["terminal.1"].clone(),
            g["terminal.2"].clone(),
            wrong,
        ]
        .concat(),
        vec![],
    );
    let mut owner = RxSessionV2Owner::open_guarded_observer(
        &registry,
        [0x11; 16],
        500000,
        RxSessionV2Limits::default(),
        || Ok(p),
        || 10,
    )
    .unwrap();
    poll_until(&mut owner, RxSessionV2State::Failed, 2);
    assert!(owner.first_fault().unwrap().contains("TxBoundary"));
    assert!(!owner.close().stop_confirmed);
}

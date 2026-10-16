use cansim_application::*;
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    time::Duration,
};

fn vectors() -> BTreeMap<String, Vec<u8>> {
    include_str!("../../../hil/fixtures/session-v2-rx-cli.hex")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .map(|s| {
            let (key, hex) = s.split_once(' ').unwrap();
            (
                key.into(),
                hex.as_bytes()
                    .chunks_exact(2)
                    .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
                    .collect(),
            )
        })
        .collect()
}
enum Action {
    Fail,
    Panic,
    Block(SyncSender<()>, Receiver<()>, Vec<u8>),
    Bytes(Vec<u8>),
}
struct Port {
    script: VecDeque<(Vec<u8>, Vec<u8>)>,
    ready: VecDeque<u8>,
    actions: Receiver<Action>,
    idle: SyncSender<()>,
    writes: Arc<Mutex<Vec<Vec<u8>>>>,
    closed: Arc<AtomicBool>,
    registry: ConnectionReservationRegistry,
    width: usize,
}
impl RxSessionV2Port for Port {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.writes.lock().unwrap().push(bytes.to_vec());
        let (expected, reply) = self.script.pop_front().ok_or("unexpected write")?;
        assert_eq!(bytes, expected);
        self.ready.extend(reply);
        Ok(())
    }
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, String> {
        if self.ready.is_empty() {
            let _ = self.idle.try_send(());
            match self.actions.recv_timeout(Duration::from_millis(10)) {
                Ok(Action::Fail) => return Err("source read failed".into()),
                Ok(Action::Panic) => panic!("synthetic port panic"),
                Ok(Action::Block(entered, release, bytes)) => {
                    entered.send(()).unwrap();
                    release.recv_timeout(Duration::from_secs(3)).unwrap();
                    self.ready.extend(bytes);
                }
                Ok(Action::Bytes(v)) => self.ready.extend(v),
                Err(_) => return Ok(0),
            }
        }
        let n = buffer.len().min(self.width).min(self.ready.len());
        for b in &mut buffer[..n] {
            *b = self.ready.pop_front().unwrap();
        }
        Ok(n)
    }
}
impl Drop for Port {
    fn drop(&mut self) {
        assert!(
            self.registry
                .claim(
                    ConnectionReservationTarget::ExclusiveFallback,
                    "during source close"
                )
                .is_err()
        );
        self.closed.store(true, Ordering::Release);
    }
}
fn setup(registry: &ConnectionReservationRegistry) -> (Port, SyncSender<Action>, Receiver<()>) {
    let v = vectors();
    let (tx, rx) = mpsc::sync_channel(4);
    let (idle, observed) = mpsc::sync_channel(1);
    (
        Port {
            script: VecDeque::from([
                (v["write.0"].clone(), v["read.0"].clone()),
                (
                    v["write.1"].clone(),
                    [v["read.1"].clone(), v["read.2"].clone()].concat(),
                ),
                (v["write.2"].clone(), v["read.3"].clone()),
            ]),
            ready: VecDeque::new(),
            actions: rx,
            idle,
            writes: Arc::default(),
            closed: Arc::default(),
            registry: registry.clone(),
            width: 7,
        },
        tx,
        observed,
    )
}
fn settings(capacity: usize) -> BackgroundRxSessionV2Settings {
    BackgroundRxSessionV2Settings {
        nonce: [0x11; 16],
        nominal_bitrate_bps: 500000,
        limits: RxSessionV2Limits::default(),
        display_capacity: capacity,
    }
}
fn clock() -> impl FnMut() -> u64 + Send + 'static {
    let now = AtomicU64::new(0);
    move || now.fetch_add(1000, Ordering::Relaxed)
}

#[test]
fn actual_c_intake_is_autonomous_two_readers_are_passive_and_stop_is_explicit() {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let (p, _actions, idle) = setup(&registry);
    let writes = p.writes.clone();
    let closed = p.closed.clone();
    let mut owner = BackgroundRxSessionV2Owner::start(
        &registry,
        ConnectionReservationTarget::ExclusiveFallback,
        settings(4),
        || Ok(p),
        clock(),
    )
    .unwrap();
    let a = owner.handle();
    let b = owner.handle();
    idle.recv_timeout(Duration::from_secs(3)).unwrap();
    let snapshot = a.snapshot().unwrap();
    assert_eq!(snapshot.phase, Some(RxSessionV2State::Capturing));
    assert_eq!(snapshot.frames, 1);
    assert!(!snapshot.closed);
    let page = a.page(None, 256).unwrap();
    let second = b.page(None, 256).unwrap();
    assert_eq!(page, second);
    assert_eq!(page.records.len(), 4);
    assert!(page.omitted_before_page > 0);
    let tail = a.page(Some(page.next), 256).unwrap();
    assert!(tail.records.is_empty());
    assert_eq!(writes.lock().unwrap().len(), 2);
    let summary = owner.stop().unwrap().unwrap();
    assert!(summary.stop_confirmed);
    assert!(closed.load(Ordering::Acquire));
    assert_eq!(writes.lock().unwrap().len(), 3);
    assert!(a.snapshot().unwrap().closed);
    assert!(!a.page(Some(tail.next), 256).unwrap().records.is_empty());
    owner.stop().unwrap();
    assert_eq!(writes.lock().unwrap().len(), 3);
    assert!(
        registry
            .claim(ConnectionReservationTarget::ExclusiveFallback, "after join")
            .is_ok()
    );
}

#[test]
fn failed_read_or_panic_closes_source_but_holds_reservation_until_join() {
    for panic in [false, true] {
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        let (p, actions, idle) = setup(&registry);
        let closed = p.closed.clone();
        let mut owner = BackgroundRxSessionV2Owner::start(
            &registry,
            ConnectionReservationTarget::ExclusiveFallback,
            settings(64),
            || Ok(p),
            clock(),
        )
        .unwrap();
        let h = owner.handle();
        idle.recv_timeout(Duration::from_secs(3)).unwrap();
        actions
            .send(if panic { Action::Panic } else { Action::Fail })
            .unwrap();
        // The source Drop handshake is observed independently of passive UI reads.
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while !closed.load(Ordering::Acquire) && std::time::Instant::now() < deadline {
            std::thread::yield_now();
        }
        assert!(closed.load(Ordering::Acquire));
        assert!(
            registry
                .claim(
                    ConnectionReservationTarget::ExclusiveFallback,
                    "before join"
                )
                .is_err()
        );
        let result = owner.close();
        if panic {
            assert!(result.is_err());
        } else {
            assert!(result.unwrap().unwrap().first_fault.is_some());
        }
        let snapshot = h.snapshot().unwrap();
        assert!(snapshot.closed);
        assert!(snapshot.first_fault.is_some());
        assert!(
            registry
                .claim(ConnectionReservationTarget::ExclusiveFallback, "after join")
                .is_ok()
        );
    }
}

#[test]
fn blocked_factory_and_inflight_read_never_hold_view_locks() {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let (mut p, actions, idle) = setup(&registry);
    p.width = 256;
    let (entered, opening) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    let mut owner = BackgroundRxSessionV2Owner::start(
        &registry,
        ConnectionReservationTarget::ExclusiveFallback,
        settings(64),
        move || {
            entered.send(()).unwrap();
            wait.recv_timeout(Duration::from_secs(3)).unwrap();
            Ok(p)
        },
        clock(),
    )
    .unwrap();
    let h = owner.handle();
    opening.recv_timeout(Duration::from_secs(3)).unwrap();
    assert_eq!(h.snapshot().unwrap().phase, None);
    assert!(h.page(None, 2).unwrap().records.is_empty());
    release.send(()).unwrap();
    idle.recv_timeout(Duration::from_secs(3)).unwrap();
    let (entered, reading) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    actions
        .send(Action::Block(entered, wait, next_frame()))
        .unwrap();
    reading.recv_timeout(Duration::from_secs(3)).unwrap();
    assert_eq!(h.snapshot().unwrap().frames, 1);
    let page = h.page(None, 256).unwrap();
    assert!(!page.records.is_empty());
    owner.request_shutdown();
    assert!(
        registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "while read in flight"
            )
            .is_err()
    );
    release.send(()).unwrap();
    let summary = owner.close().unwrap().unwrap();
    assert!(!summary.stop_confirmed);
    assert_eq!(summary.state, RxSessionV2State::Capturing);
    assert_eq!(summary.frames, 2); // Returned data survives cancellation in flight.
}

fn next_frame() -> Vec<u8> {
    use cansim_physical::gateway_evidence_payload_v2::EvidencePayloadV2;
    use cansim_physical::gateway_packet_v2::GatewayPacketV2Codec;
    let packet = GatewayPacketV2Codec::decode_framed(&vectors()["read.2"]).unwrap();
    let mut value = EvidencePayloadV2::decode(&packet).unwrap();
    value.metadata.stream_sequence += 1;
    value.metadata.device_time_us += 1;
    GatewayPacketV2Codec::encode(&value.to_packet().unwrap())
}

#[test]
fn corrupt_current_packet_keeps_valid_batch_tail_and_never_auto_stops_or_recovers() {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let (mut p, actions, idle) = setup(&registry);
    p.width = 256;
    let writes = p.writes.clone();
    let closed = p.closed.clone();
    let mut owner = BackgroundRxSessionV2Owner::start(
        &registry,
        ConnectionReservationTarget::ExclusiveFallback,
        settings(64),
        || Ok(p),
        clock(),
    )
    .unwrap();
    idle.recv_timeout(Duration::from_secs(3)).unwrap();
    actions
        .send(Action::Bytes([vec![0xff, 0], next_frame()].concat()))
        .unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while !closed.load(Ordering::Acquire) && std::time::Instant::now() < deadline {
        std::thread::yield_now();
    }
    assert!(closed.load(Ordering::Acquire));
    let summary = owner.stop().unwrap().unwrap();
    assert_eq!(summary.state, RxSessionV2State::Failed);
    assert!(summary.first_fault.is_some());
    assert!(!summary.stop_confirmed);
    assert_eq!(writes.lock().unwrap().len(), 2); // Only Discover and Start; no retry or implicit Stop.
    let records = &owner.receipt().unwrap().records;
    assert!(records.iter().any(|r| matches!(
        r,
        RxSessionV2Record::Framing {
            bootstrap: false,
            ..
        }
    )));
    assert!(records.iter().any(|r|matches!(r,RxSessionV2Record::Admission(a) if a.packet==cansim_physical::gateway_packet_v2::GatewayPacketV2Codec::decode_framed(&next_frame()).unwrap())));
}

#[test]
fn factory_failure_has_no_fabricated_source_receipt_and_holds_lease_until_join() {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let (entered, called) = mpsc::sync_channel(1);
    let mut owner = BackgroundRxSessionV2Owner::start(
        &registry,
        ConnectionReservationTarget::ExclusiveFallback,
        settings(64),
        move || {
            entered.send(()).unwrap();
            Err::<Port, _>("é".repeat(300))
        },
        clock(),
    )
    .unwrap();
    called.recv_timeout(Duration::from_secs(3)).unwrap();
    let h = owner.handle();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while !h.snapshot().unwrap().closed && std::time::Instant::now() < deadline {
        std::thread::yield_now();
    }
    let snapshot = h.snapshot().unwrap();
    assert!(snapshot.closed);
    assert_eq!(snapshot.phase, None);
    assert!(snapshot.first_fault.unwrap().len() <= 256);
    assert!(
        registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "before join"
            )
            .is_err()
    );
    assert!(owner.close().is_err());
    assert!(owner.receipt().is_none());
    assert!(
        registry
            .claim(ConnectionReservationTarget::ExclusiveFallback, "after join")
            .is_ok()
    );
}

#[test]
fn preflight_and_foreign_cursors_refuse_without_opening_or_consuming() {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let calls = Arc::new(AtomicU64::new(0));
    let mut zero_nonce = settings(64);
    zero_nonce.nonce = [0; 16];
    let mut zero_bitrate = settings(64);
    zero_bitrate.nominal_bitrate_bps = 0;
    for invalid in [settings(0), settings(1025), zero_nonce, zero_bitrate] {
        let count = calls.clone();
        assert!(
            BackgroundRxSessionV2Owner::start(
                &registry,
                ConnectionReservationTarget::ExclusiveFallback,
                invalid,
                move || {
                    count.fetch_add(1, Ordering::Relaxed);
                    Err::<Port, _>("not opened".into())
                },
                clock()
            )
            .is_err()
        );
    }
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    let (p, _a, idle) = setup(&registry);
    let mut first = BackgroundRxSessionV2Owner::start(
        &registry,
        ConnectionReservationTarget::ExclusiveFallback,
        settings(64),
        || Ok(p),
        clock(),
    )
    .unwrap();
    idle.recv_timeout(Duration::from_secs(3)).unwrap();
    let cursor = first.handle().page(None, 1).unwrap().next;
    let count = calls.clone();
    assert!(
        BackgroundRxSessionV2Owner::start(
            &registry,
            ConnectionReservationTarget::ExclusiveFallback,
            settings(64),
            move || {
                count.fetch_add(1, Ordering::Relaxed);
                Err::<Port, _>("not opened".into())
            },
            clock()
        )
        .is_err()
    );
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    first.close().unwrap();
    let (p, _a, idle) = setup(&registry);
    let mut second = BackgroundRxSessionV2Owner::start(
        &registry,
        ConnectionReservationTarget::ExclusiveFallback,
        settings(64),
        || Ok(p),
        clock(),
    )
    .unwrap();
    idle.recv_timeout(Duration::from_secs(3)).unwrap();
    let h = second.handle();
    assert!(h.page(Some(cursor), 1).is_err());
    assert!(h.page(None, 0).is_err());
    second.close().unwrap();
}

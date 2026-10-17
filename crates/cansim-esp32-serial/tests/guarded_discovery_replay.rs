//! Original HIL silence and synthetic C fault reports have different provenance.
//! Real adapter + application owner; only external I/O/time are scripted.
use cansim_application::{
    ConnectionReservationRegistry, RxSessionV2Limits, RxSessionV2Owner, RxSessionV2Record,
    RxSessionV2State, RxSessionV2WriteOutcome,
};
use cansim_esp32_serial::SessionV2GuardedSerial;
use cansim_physical::{
    gateway_packet_v2::GatewayPacketV2Codec,
    gateway_session_payload_v2::{CaptureStateV2, SessionPayloadV2},
};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    io::{self, Read, Write},
    rc::Rc,
};

fn unhex(text: &str) -> Vec<u8> {
    assert_eq!(text.len() % 2, 0);
    text.as_bytes()
        .chunks_exact(2)
        .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
        .collect()
}

struct Event {
    start: u64,
    end: u64,
    operation: String,
    outcome: String,
    bytes: Vec<u8>,
}
struct TraceState {
    events: VecDeque<Event>,
    clock: Rc<Cell<u64>>,
}
#[derive(Clone)]
struct TraceIo(Rc<RefCell<TraceState>>);
impl TraceIo {
    fn next(&self, operation: &str) -> Event {
        let mut state = self.0.borrow_mut();
        let event = state.events.pop_front().expect("unexpected extra I/O");
        assert_eq!(event.operation, operation);
        assert!(state.clock.get() <= event.end && event.start <= event.end);
        state.clock.set(event.end);
        event
    }
}
impl Write for TraceIo {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let event = self.next("write");
        assert_eq!(event.outcome, "ok:16");
        assert_eq!(event.bytes, bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        let event = self.next("flush");
        assert_eq!(event.outcome, "ok:0");
        assert!(event.bytes.is_empty());
        Ok(())
    }
}
impl Read for TraceIo {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        let event = self.next("read");
        assert_eq!(event.outcome, "error:TimedOut:None");
        assert!(event.bytes.is_empty());
        Err(io::ErrorKind::TimedOut.into())
    }
}

#[test]
fn original_silent_discovery_replays_to_deadline_without_start_or_false_readiness() {
    let text = include_str!("../../../hil/fixtures/guarded-discovery-silent-2026-10-18.diag");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("cansim-serial-diagnostic-v1"));
    assert_eq!(
        lines.next(),
        Some("clock=host-monotonic-us-from-wrapper-creation device-receipt=unknown")
    );
    assert_eq!(
        lines.next(),
        Some("limits events=4096 bytes=65536 us=30000000")
    );
    assert_eq!(
        lines.next(),
        Some("retained events=35 bytes=48 truncation=None")
    );
    let events = lines
        .enumerate()
        .map(|(index, line)| {
            let fields: Vec<_> = line.split_whitespace().collect();
            assert_eq!(fields.len(), 6);
            assert_eq!(fields[0].parse::<usize>().unwrap(), index + 1);
            Event {
                start: fields[1].parse().unwrap(),
                end: fields[2].parse().unwrap(),
                operation: fields[3].into(),
                outcome: fields[4].into(),
                bytes: if fields[5] == "-" {
                    vec![]
                } else {
                    unhex(fields[5])
                },
            }
        })
        .collect::<VecDeque<_>>();
    assert_eq!(events.len(), 35);
    let clock = Rc::new(Cell::new(0));
    let state = Rc::new(RefCell::new(TraceState {
        events,
        clock: clock.clone(),
    }));
    let port = SessionV2GuardedSerial::new(TraceIo(state.clone()));
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let supplied_clock = clock.clone();
    let mut owner = RxSessionV2Owner::open_guarded_observer(
        &registry,
        [0x11; 16],
        500000,
        RxSessionV2Limits::default(),
        || Ok(port),
        move || supplied_clock.get(),
    )
    .unwrap();
    // Scheduling gaps are supplied from the original next I/O start, not sleeps.
    for _ in 0..35 {
        if owner.state() == RxSessionV2State::Failed {
            break;
        }
        clock.set(
            state
                .borrow()
                .events
                .front()
                .expect("missing timeout")
                .start,
        );
        owner.poll();
    }
    assert!(state.borrow().events.is_empty());
    assert_eq!(clock.get(), 1_518_911);
    assert_eq!(owner.state(), RxSessionV2State::Failed);
    owner.poll();
    owner.request_stop(); // Neither may invent recovery or more I/O.
    let receipt = owner.close();
    assert!(!receipt.stop_confirmed && receipt.frames == 0);
    assert!(
        receipt
            .first_fault
            .unwrap()
            .contains("reply deadline expired")
    );
    assert_eq!((receipt.omitted_records, receipt.omitted_bytes), (0, 0));
    assert_eq!(receipt.records.len(), 3);
    for record in receipt.records {
        let RxSessionV2Record::Write { bytes, outcome, .. } = record else {
            panic!("invented receive/Ready");
        };
        assert_eq!(outcome, RxSessionV2WriteOutcome::LocallyAccepted);
        let packet = GatewayPacketV2Codec::decode_framed(&bytes).unwrap();
        assert_eq!(
            SessionPayloadV2::decode(&packet),
            Ok(SessionPayloadV2::Discover)
        );
    }
}

#[derive(Default)]
struct ReplyState {
    writes: Vec<Vec<u8>>,
    incoming: VecDeque<u8>,
}
struct ReplyIo {
    state: Rc<RefCell<ReplyState>>,
    reply: Vec<u8>,
    width: usize,
}
impl Write for ReplyIo {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut state = self.state.borrow_mut();
        if state.writes.is_empty() {
            state.incoming.extend(&self.reply);
        }
        state.writes.push(bytes.to_vec());
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
impl Read for ReplyIo {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let mut state = self.state.borrow_mut();
        let n = buffer.len().min(self.width).min(state.incoming.len());
        if n == 0 {
            return Err(io::ErrorKind::TimedOut.into());
        }
        for byte in &mut buffer[..n] {
            *byte = state.incoming.pop_front().unwrap();
        }
        Ok(n)
    }
}

#[test]
fn actual_c_failed_report_is_retained_and_stops_bootstrap_before_start() {
    let vectors = include_str!("../../../hil/fixtures/guarded-discovery-diagnostic-v2.hex");
    for (key, failed) in [("idle", false), ("failed", true)] {
        let hex = vectors
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{key} ")))
            .unwrap();
        let reply = unhex(hex);
        for width in [1, 7, 256] {
            let state = Rc::new(RefCell::new(ReplyState::default()));
            let port = SessionV2GuardedSerial::new(ReplyIo {
                state: state.clone(),
                reply: reply.clone(),
                width,
            });
            let registry = ConnectionReservationRegistry::new(1).unwrap();
            let mut clock = 0;
            let mut owner = RxSessionV2Owner::open_guarded_observer(
                &registry,
                [0x11; 16],
                500000,
                RxSessionV2Limits::default(),
                || Ok(port),
                move || {
                    clock += 1;
                    clock
                },
            )
            .unwrap();
            for _ in 0..128 {
                owner.poll();
                if owner.state() != RxSessionV2State::Discovering {
                    break;
                }
            }
            let receipt = owner.close();
            assert_eq!(
                receipt.state,
                if failed {
                    RxSessionV2State::Failed
                } else {
                    RxSessionV2State::AwaitingReady
                }
            );
            assert!(!receipt.stop_confirmed && receipt.frames == 0);
            assert_eq!(state.borrow().writes.len(), if failed { 1 } else { 2 });
            let report = receipt
                .records
                .iter()
                .find_map(|r| match r {
                    RxSessionV2Record::Unadmitted { packet, .. } => Some(packet),
                    _ => None,
                })
                .expect("original diagnostic report must survive failure");
            assert_eq!(GatewayPacketV2Codec::encode(report), reply);
            let SessionPayloadV2::DiscoveryReport(value) =
                SessionPayloadV2::decode(report).unwrap()
            else {
                panic!();
            };
            assert_eq!(
                value.state,
                if failed {
                    CaptureStateV2::Failed
                } else {
                    CaptureStateV2::Idle
                }
            );
            if failed {
                assert!(
                    receipt
                        .first_fault
                        .unwrap()
                        .contains("gateway reports Failed")
                );
            } else {
                assert!(receipt.first_fault.is_none());
                let start = GatewayPacketV2Codec::decode_framed(&state.borrow().writes[1]).unwrap();
                assert!(matches!(
                    SessionPayloadV2::decode(&start),
                    Ok(SessionPayloadV2::Start(_))
                ));
            }
        }
    }
}

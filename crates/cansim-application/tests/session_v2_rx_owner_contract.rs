use cansim_application::*;
use cansim_physical::gateway_capture_admission_v2::CaptureAdmissionKindV2;
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, VecDeque},
    rc::Rc,
};
fn vectors() -> BTreeMap<String, Vec<u8>> {
    include_str!("../../../hil/fixtures/session-v2-rx-cli.hex")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .map(|s| {
            let (key, hex) = s.split_once(' ').unwrap();
            (
                key.to_owned(),
                hex.as_bytes()
                    .chunks_exact(2)
                    .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
                    .collect(),
            )
        })
        .collect()
}
struct Port {
    incoming: VecDeque<u8>,
    script: VecDeque<(Vec<u8>, Vec<u8>)>,
    width: usize,
    writes: Rc<RefCell<Vec<Vec<u8>>>>,
    fail_write: Option<usize>,
    fail_read: bool,
    read_clock: Option<(Rc<Cell<u64>>, u64)>,
    registry: ConnectionReservationRegistry,
    closed: Rc<Cell<bool>>,
}
impl RxSessionV2Port for Port {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.writes.borrow_mut().push(bytes.to_vec());
        if self.fail_write == Some(self.writes.borrow().len()) {
            return Err("partial write/flush failure".into());
        }
        if let Some((expected, reply)) = self.script.pop_front() {
            assert_eq!(bytes, expected);
            self.incoming.extend(reply);
        }
        Ok(())
    }
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, String> {
        if self.fail_read {
            return Err("read failure".into());
        }
        let n = buffer.len().min(self.width).min(self.incoming.len());
        for b in &mut buffer[..n] {
            *b = self.incoming.pop_front().unwrap();
        }
        if let Some((clock, value)) = &self.read_clock {
            clock.set(*value);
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
                    "during close"
                )
                .is_err()
        );
        self.closed.set(true);
    }
}
fn port(registry: &ConnectionReservationRegistry, width: usize, early: bool) -> Port {
    let r = vectors();
    let mut report = r["read.0"].clone();
    if early {
        report.extend(&r["read.1"]);
        report.extend(&r["read.2"]);
    }
    Port {
        incoming: VecDeque::new(),
        script: VecDeque::from([
            (r["write.0"].clone(), report),
            (
                r["write.1"].clone(),
                [r["read.1"].clone(), r["read.2"].clone()].concat(),
            ),
            (r["write.2"].clone(), r["read.3"].clone()),
        ]),
        width,
        writes: Rc::default(),
        fail_write: None,
        fail_read: false,
        read_clock: None,
        registry: registry.clone(),
        closed: Rc::default(),
    }
}
#[test]
fn actual_c_bytes_complete_one_owned_cli_session_with_fragmentation_and_early_ready() {
    for (width, early) in [(1, false), (7, false), (256, false), (256, true), (7, true)] {
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        let clock = Rc::new(Cell::new(0));
        let clock2 = clock.clone();
        let p = port(&registry, width, early);
        let closed = p.closed.clone();
        let writes = p.writes.clone();
        let mut owner = RxSessionV2Owner::open(
            &registry,
            [0x11; 16],
            500000,
            RxSessionV2Limits::default(),
            move || Ok(p),
            move || clock2.get(),
        )
        .unwrap();
        for _ in 0..512 {
            owner.poll();
            clock.set(clock.get() + 1000);
            if owner.state() == RxSessionV2State::Capturing && owner.frames() == 1 {
                break;
            }
        }
        assert_eq!(owner.state(), RxSessionV2State::Capturing);
        assert_eq!(owner.frames(), 1);
        assert_eq!(writes.borrow().len(), 2);
        owner.request_stop();
        for _ in 0..512 {
            owner.poll();
            clock.set(clock.get() + 1000);
            if owner.state() == RxSessionV2State::Stopped {
                break;
            }
        }
        assert_eq!(owner.state(), RxSessionV2State::Stopped);
        let receipt = owner.close();
        assert!(receipt.stop_confirmed && closed.get());
        assert_eq!(receipt.frames, 1);
        assert_eq!(writes.borrow().len(), 3);
        if early {
            assert!(receipt.records.iter().any(|r|matches!(r,RxSessionV2Record::Unadmitted {packet,..} if packet.packet_type()==cansim_physical::gateway_packet_v2::GatewayPacketV2Type::Ready)));
        }
        assert!(
            registry
                .claim(
                    ConnectionReservationTarget::ExclusiveFallback,
                    "after close"
                )
                .is_ok()
        );
    }
}

#[test]
fn actual_c_owner_receipt_survives_offline_archive_with_bootstrap_and_faults() {
    for (case, fail_write, limits) in [
        ("clean", false, RxSessionV2Limits::default()),
        ("uncertain", true, RxSessionV2Limits::default()),
        ("omitted", false, RxSessionV2Limits::new(3, 262144).unwrap()),
    ] {
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        let mut p = port(&registry, 7, true);
        if fail_write {
            p.fail_write = Some(2);
        }
        // Keep malformed bootstrap ingress as well as the valid early Ready.
        p.incoming.extend([0xff, 0]);
        let closed = p.closed.clone();
        let mut now = 0;
        let mut owner = RxSessionV2Owner::open(
            &registry,
            [0x11; 16],
            500000,
            limits,
            || Ok(p),
            move || {
                now += 1000;
                now
            },
        )
        .unwrap();
        for _ in 0..512 {
            owner.poll();
            if owner.frames() > 0 && owner.state() == RxSessionV2State::Capturing {
                owner.request_stop();
            }
            if matches!(
                owner.state(),
                RxSessionV2State::Stopped | RxSessionV2State::Failed
            ) {
                break;
            }
        }
        let receipt = owner.close();
        assert!(closed.get());
        assert_eq!(receipt.stop_confirmed, case == "clean");
        if case == "omitted" {
            assert!(receipt.omitted_records > 0);
        }
        let root =
            std::env::temp_dir().join(format!("cansim-rx-owner-{}-{case}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("archive.csra");
        save_rx_session_v2_archive(
            &path,
            RxSessionV2ArchiveSource {
                origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
                adapter: 1,
                channel: 0,
            },
            &receipt,
        )
        .unwrap();
        let history = open_rx_session_v2_archive(&path).unwrap();
        assert_eq!(history.recovery, RxSessionV2ArchiveRecovery::Finalized);
        assert_eq!(history.summary, Some(receipt.summary()));
        assert_eq!(history.records, receipt.records);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}

#[test]
fn actual_c_records_reopen_during_capture_then_finish_only_after_source_close() {
    let root = std::env::temp_dir().join(format!("cansim-v2-live-record-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let path = root.join("stream.csrs");
    let mut recording = RxSessionV2Recording::create(
        &path,
        RxSessionV2ArchiveSource {
            origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
    )
    .unwrap();
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let p = port(&registry, 7, true);
    let closed = p.closed.clone();
    let mut now = 0;
    let mut owner = RxSessionV2Owner::open(
        &registry,
        [0x11; 16],
        500000,
        RxSessionV2Limits::default(),
        || Ok(p),
        move || {
            now += 1000;
            now
        },
    )
    .unwrap();
    let mut observed_capturing = false;
    // Publish any settled records before polling; Discover arrives on the first
    // poll and must be retained along with later source evidence.
    for record in owner.records() {
        recording.append(record).unwrap();
    }
    for _ in 0..512 {
        owner.poll();
        for record in &owner.records()[recording.acknowledged_records()..] {
            recording.append(record).unwrap();
        }
        let history = open_rx_session_v2_archive(&path).unwrap();
        assert_eq!(history.records, owner.records());
        assert_eq!(history.recovery, RxSessionV2ArchiveRecovery::Incomplete);
        assert!(history.summary.is_none());
        if owner.frames() > 0 && owner.state() == RxSessionV2State::Capturing {
            observed_capturing = true;
            assert!(!closed.get());
            owner.request_stop();
            for record in &owner.records()[recording.acknowledged_records()..] {
                recording.append(record).unwrap();
            }
        }
        if matches!(
            owner.state(),
            RxSessionV2State::Stopped | RxSessionV2State::Failed
        ) {
            break;
        }
    }
    assert!(observed_capturing);
    let receipt = owner.close();
    assert!(closed.get());
    assert!(receipt.stop_confirmed);
    recording.finish(&receipt).unwrap();
    let history = open_rx_session_v2_archive(&path).unwrap();
    assert_eq!(history.records, receipt.records);
    assert_eq!(history.summary, Some(receipt.summary()));
    assert_eq!(history.recovery, RxSessionV2ArchiveRecovery::Finalized);
    drop(recording);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(root).unwrap();
}
#[test]
fn ready_started_before_dispatch_cannot_seed_scope_after_fragment_completion() {
    // The report-completing read includes only the prefix of an early Ready.
    // Its valid CRC/nonce do not turn pre-dispatch bytes into a Start reply.
    for width in std::iter::once(7)
        .chain((1..vectors()["read.1"].len()).map(|cut| vectors()["read.0"].len() + cut))
    {
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        let mut p = port(&registry, width, true);
        p.script.truncate(1); // Withhold the actual Start reply.
        let mut o = RxSessionV2Owner::open(
            &registry,
            [0x11; 16],
            500000,
            RxSessionV2Limits::default(),
            move || Ok(p),
            || 0,
        )
        .unwrap();
        for _ in 0..100 {
            o.poll();
        }
        assert_eq!(o.state(), RxSessionV2State::AwaitingReady);
        assert_eq!(o.frames(), 0);
        assert!(o.records().iter().any(|r| matches!(r,RxSessionV2Record::Unadmitted { packet,.. }
            if packet.packet_type()==cansim_physical::gateway_packet_v2::GatewayPacketV2Type::Ready)));
    }
}
#[test]
fn retries_are_exact_bounded_and_stop_at_first_uncertain_write() {
    for fail in [None, Some(2)] {
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        let p = port(&registry, 256, false);
        let writes = p.writes.clone();
        let clock = Rc::new(Cell::new(0));
        let c = clock.clone();
        let mut p = p;
        p.script.clear();
        p.fail_write = fail;
        let mut o = RxSessionV2Owner::open(
            &registry,
            [0x11; 16],
            500000,
            RxSessionV2Limits::default(),
            move || Ok(p),
            move || c.get(),
        )
        .unwrap();
        for t in [
            0, 499999, 500000, 999999, 1000000, 1499999, 1500000, 2000000,
        ] {
            clock.set(t);
            o.poll();
        }
        assert_eq!(writes.borrow().len(), if fail.is_some() { 2 } else { 3 });
        assert!(writes.borrow().iter().all(|b| *b == vectors()["write.0"]));
        assert_eq!(o.state(), RxSessionV2State::Failed);
        assert!(!o.close().stop_confirmed);
    }
}
#[test]
fn lost_ready_retries_start_not_discovery_and_stop_has_no_retry() {
    for missing_stop in [false, true] {
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        let mut p = port(&registry, 256, false);
        if missing_stop {
            p.script[2].1.clear();
        } else {
            p.script.truncate(1);
        }
        let writes = p.writes.clone();
        let clock = Rc::new(Cell::new(0));
        let c = clock.clone();
        let mut o = RxSessionV2Owner::open(
            &registry,
            [0x11; 16],
            500000,
            RxSessionV2Limits::default(),
            move || Ok(p),
            move || c.get(),
        )
        .unwrap();
        o.poll();
        o.poll();
        if missing_stop {
            assert_eq!(o.state(), RxSessionV2State::Capturing);
            o.request_stop();
        }
        for t in [500000, 1000000, 1500000, 2000000, 2500000] {
            clock.set(t);
            o.poll();
        }
        let writes = writes.borrow();
        if missing_stop {
            assert_eq!(writes.len(), 3);
            assert_eq!(writes[2], vectors()["write.2"]);
        } else {
            assert_eq!(writes.len(), 4);
            assert!(writes[1..].iter().all(|b| *b == vectors()["write.1"]));
        }
        assert_eq!(o.state(), RxSessionV2State::Failed);
        assert!(!o.close().stop_confirmed);
    }
}
#[test]
fn preflight_and_retention_fail_before_open_or_further_admission() {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let opened = Cell::new(false);
    let result = RxSessionV2Owner::<Port, _>::open(
        &registry,
        [0; 16],
        500000,
        RxSessionV2Limits::default(),
        || {
            opened.set(true);
            Ok(port(&registry, 256, false))
        },
        || 0,
    );
    assert!(result.is_err() && !opened.get());
    let p = port(&registry, 256, false);
    let writes = p.writes.clone();
    let mut o = RxSessionV2Owner::open(
        &registry,
        [0x11; 16],
        500000,
        RxSessionV2Limits::new(1, 65536).unwrap(),
        move || Ok(p),
        || 0,
    )
    .unwrap();
    o.poll();
    o.poll();
    assert_eq!(o.state(), RxSessionV2State::Failed);
    let receipt = o.close();
    assert_eq!(writes.borrow().len(), 1);
    assert!(receipt.omitted_bytes > 0 && receipt.omitted_records > 0 && !receipt.stop_confirmed);
}
#[test]
fn current_corruption_preserves_good_tail_without_recovery_or_further_writes() {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let mut p = port(&registry, 256, false);
    p.script[1].1.extend([1, 0]);
    p.script[1].1.extend(&vectors()["read.2"]);
    let writes = p.writes.clone();
    let mut o = RxSessionV2Owner::open(
        &registry,
        [0x11; 16],
        500000,
        RxSessionV2Limits::default(),
        move || Ok(p),
        || 0,
    )
    .unwrap();
    o.poll();
    o.poll();
    o.poll();
    o.request_stop();
    assert_eq!(o.frames(), 1);
    assert_eq!(o.state(), RxSessionV2State::Failed);
    assert_eq!(writes.borrow().len(), 2);
    let receipt = o.close();
    assert!(receipt.records.iter().any(|r|matches!(r,RxSessionV2Record::Admission(v) if matches!(v.classification,CaptureAdmissionKindV2::Fault(_)))));
    assert!(!receipt.stop_confirmed);
}
#[test]
fn clock_failure_after_consuming_a_read_cannot_erase_original_bytes() {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let clock = Rc::new(Cell::new(100));
    let c = clock.clone();
    let mut p = port(&registry, 256, false);
    p.read_clock = Some((clock, 99));
    let mut o = RxSessionV2Owner::open(
        &registry,
        [0x11; 16],
        500000,
        RxSessionV2Limits::default(),
        move || Ok(p),
        move || c.get(),
    )
    .unwrap();
    o.poll();
    assert_eq!(o.state(), RxSessionV2State::Failed);
    let receipt = o.close();
    assert!(
        receipt
            .records
            .iter()
            .any(|r| matches!(r,RxSessionV2Record::Read {bytes,..} if *bytes==vectors()["read.0"]))
    );
}

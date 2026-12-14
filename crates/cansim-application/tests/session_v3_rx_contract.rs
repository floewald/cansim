use cansim_application::{
    ConnectionReservationRegistry, RxSessionV3Config, RxSessionV3Owner, RxSessionV3Port,
    RxSessionV3State,
};
use cansim_physical::gateway_capabilities_v3::GatewayCapabilitiesV3;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
};

#[derive(Default)]
struct Io {
    reads: VecDeque<Vec<u8>>,
    writes: Vec<Vec<u8>>,
    read_calls: usize,
    fail_write: bool,
    dropped: bool,
    on_read: Option<(Rc<Cell<u64>>, u64)>,
    on_write: Option<(Rc<Cell<u64>>, u64)>,
    read_error: bool,
}
struct Port(Rc<RefCell<Io>>);
impl RxSessionV3Port for Port {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        let mut io = self.0.borrow_mut();
        io.writes.push(bytes.to_vec());
        if let Some((clock, end)) = io.on_write.take() {
            clock.set(end);
        }
        if io.fail_write {
            Err("synthetic uncertain write".into())
        } else {
            Ok(())
        }
    }
    fn read(&mut self, out: &mut [u8]) -> Result<usize, String> {
        let mut io = self.0.borrow_mut();
        io.read_calls += 1;
        if let Some((clock, end)) = io.on_read.take() {
            clock.set(end);
        }
        if io.read_error {
            return Err("synthetic EOF".into());
        }
        let Some(mut bytes) = io.reads.pop_front() else {
            return Ok(0);
        };
        let n = out.len().min(bytes.len());
        out[..n].copy_from_slice(&bytes[..n]);
        bytes.drain(..n);
        if !bytes.is_empty() {
            io.reads.push_front(bytes);
        }
        Ok(n)
    }
}
impl Drop for Port {
    fn drop(&mut self) {
        self.0.borrow_mut().dropped = true;
    }
}
fn config() -> RxSessionV3Config {
    RxSessionV3Config::new(
        [0x11; 16],
        GatewayCapabilitiesV3 {
            nominal_bitrate_bps: 500000,
            supports_classic_can: true,
            supports_can_fd: true,
            data_bitrate_bps: Some(2000000),
        },
        0,
        1_500_000,
        8192,
        262144,
    )
    .unwrap()
}
#[test]
fn reserves_before_open_and_uncertain_write_never_retries() {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let io = Rc::new(RefCell::new(Io {
        fail_write: true,
        ..Io::default()
    }));
    let clock = Rc::new(Cell::new(0));
    let c = clock.clone();
    let mut owner = RxSessionV3Owner::open(
        &registry,
        config(),
        || Ok(Port(io.clone())),
        move || c.get(),
    )
    .unwrap();
    assert!(
        RxSessionV3Owner::open(
            &registry,
            config(),
            || -> Result<Port, String> { panic!("conflicting opener") },
            || 0
        )
        .is_err()
    );
    owner.poll();
    assert_eq!(owner.state(), RxSessionV3State::Failed);
    clock.set(5_000_000);
    owner.poll();
    assert_eq!(io.borrow().writes.len(), 1);
    let receipt = owner.close();
    assert!(receipt.first_fault.is_some());
    assert!(!receipt.stop_confirmed);
    assert!(io.borrow().dropped);
    let next = RxSessionV3Owner::open(&registry, config(), || Ok(Port(io.clone())), || 0).unwrap();
    drop(next);
}

use cansim_application::{RxSessionV3Record, RxSessionV3WriteOutcome};
use cansim_physical::{
    GatewayRequestId, gateway_capture_admission_v3::CaptureAdmissionKindV3, gateway_packet_v3::*,
    gateway_session_payload_v2::*, gateway_session_payload_v3::*,
};
fn fixture(name: &str) -> Vec<u8> {
    let all = [
        include_str!("../../../hil/fixtures/gateway-session-payload-v3.hex"),
        include_str!("../../../hil/fixtures/gateway-receive-v3.hex"),
    ]
    .concat();
    let hex = all
        .lines()
        .find_map(|s| {
            let (k, v) = s.split_once(' ')?;
            (k == name).then_some(v)
        })
        .unwrap();
    hex.as_bytes()
        .chunks_exact(2)
        .map(|s| u8::from_str_radix(std::str::from_utf8(s).unwrap(), 16).unwrap())
        .collect()
}
fn ready() -> ReadyV3 {
    let SessionPayloadV3::Ready(r) =
        SessionPayloadV3::decode(&GatewayPacketV3Codec::decode_framed(&fixture("ready")).unwrap())
            .unwrap()
    else {
        panic!()
    };
    r
}
fn control(value: SessionPayloadV3, id: u32) -> Vec<u8> {
    GatewayPacketV3Codec::encode(&value.to_packet(GatewayRequestId::new(id)).unwrap())
}
fn report() -> DiscoveryReportV3 {
    let r = ready();
    DiscoveryReportV3 {
        boot: r.proposal.boot,
        configuration: r.configuration,
        capture_epoch: r.proposal.predecessor_epoch,
        state: CaptureStateV2::Stopped,
        capabilities: r.capabilities,
    }
}
fn stopped() -> Vec<u8> {
    let r = ready();
    control(
        SessionPayloadV3::Stopped {
            identity: CaptureIdentityV2 {
                boot: r.proposal.boot,
                capture_epoch: r.capture_epoch,
                nonce: r.proposal.nonce,
            },
            next_sequence: r.next_sequence + 1,
            device_time_us: r.device_time_us + 1000,
        },
        3,
    )
}
fn push(io: &Rc<RefCell<Io>>, bytes: Vec<u8>) {
    io.borrow_mut().reads.push_back(bytes);
}
fn make(
    io: Rc<RefCell<Io>>,
    clock: Rc<Cell<u64>>,
    cfg: RxSessionV3Config,
) -> RxSessionV3Owner<Port, impl FnMut() -> u64> {
    RxSessionV3Owner::open(
        &ConnectionReservationRegistry::new(1).unwrap(),
        cfg,
        || Ok(Port(io)),
        move || clock.get(),
    )
    .unwrap()
}
fn discover(owner: &mut RxSessionV3Owner<Port, impl FnMut() -> u64>, io: &Rc<RefCell<Io>>) {
    owner.poll();
    push(io, control(SessionPayloadV3::DiscoveryReport(report()), 2));
    owner.poll();
    assert_eq!(owner.state(), RxSessionV3State::AwaitingReady);
}
fn activate(owner: &mut RxSessionV3Owner<Port, impl FnMut() -> u64>, io: &Rc<RefCell<Io>>) {
    discover(owner, io);
    push(io, fixture("ready"));
    owner.poll();
    assert_eq!(owner.state(), RxSessionV3State::Capturing);
}
#[test]
fn actual_c_ready_and_fd64_survive_every_fragment_with_clean_stop() {
    let bytes = fixture("fd64");
    for split in 0..=bytes.len() {
        let io = Rc::new(RefCell::new(Io::default()));
        let mut owner = make(io.clone(), Rc::new(Cell::new(10)), config());
        activate(&mut owner, &io);
        push(&io, bytes[..split].to_vec());
        owner.poll();
        push(&io, bytes[split..].to_vec());
        owner.poll();
        assert_eq!(owner.frames(), 1);
        owner.request_stop();
        push(&io, stopped());
        owner.poll();
        let receipt = owner.close();
        assert!(receipt.stop_confirmed);
        assert!(receipt.first_fault.is_none());
        assert!(receipt.records.iter().any(|r|matches!(r,RxSessionV3Record::Admission(r) if matches!(r.classification,CaptureAdmissionKindV3::Evidence{concern:None,..}))));
        assert_eq!(io.borrow().writes.len(), 3);
    }
}
#[test]
fn pre_start_ready_prefix_cannot_admit_but_following_ready_can() {
    let ready = fixture("ready");
    for split in 0..=ready.len() {
        let io = Rc::new(RefCell::new(Io::default()));
        let mut owner = make(io.clone(), Rc::new(Cell::new(0)), config());
        owner.poll();
        push(
            &io,
            [
                control(SessionPayloadV3::DiscoveryReport(report()), 2),
                ready[..split].to_vec(),
            ]
            .concat(),
        );
        owner.poll();
        assert_eq!(owner.state(), RxSessionV3State::AwaitingReady);
        push(&io, ready[split..].to_vec());
        owner.poll();
        if split > 0 {
            assert_eq!(
                owner.state(),
                RxSessionV3State::AwaitingReady,
                "split {split}"
            );
        }
        push(&io, ready.clone());
        owner.poll();
        assert_eq!(owner.state(), RxSessionV3State::Capturing);
    }
}
#[test]
fn partial_current_evidence_across_stop_is_still_drained() {
    let io = Rc::new(RefCell::new(Io::default()));
    let mut owner = make(io.clone(), Rc::new(Cell::new(0)), config());
    activate(&mut owner, &io);
    let frame = fixture("fd64");
    push(&io, frame[..40].to_vec());
    owner.poll();
    owner.request_stop();
    push(&io, [frame[40..].to_vec(), stopped()].concat());
    owner.poll();
    assert_eq!(owner.frames(), 1);
    assert!(owner.close().stop_confirmed);
}
#[test]
fn timeout_receipt_identifies_the_control_exchange_without_retrying() {
    use RxSessionV3State::{AwaitingReady, Discovering, Stopping};

    for (phase, exchange) in [
        (Discovering, "Discover / DiscoveryReport"),
        (AwaitingReady, "Start / Ready"),
        (Stopping, "Stop / Stopped"),
    ] {
        let io = Rc::new(RefCell::new(Io::default()));
        let clock = Rc::new(Cell::new(0));
        let mut owner = make(io.clone(), clock.clone(), config());
        match phase {
            Discovering => owner.poll(),
            AwaitingReady => discover(&mut owner, &io),
            Stopping => {
                activate(&mut owner, &io);
                owner.request_stop();
            }
            _ => unreachable!(),
        }
        let writes = io.borrow().writes.len();
        clock.set(1_499_999);
        owner.poll();
        assert_eq!(owner.state(), phase);
        clock.set(1_500_000);
        owner.poll();
        owner.poll();
        let receipt = owner.close();
        assert_eq!(receipt.state, RxSessionV3State::Failed);
        assert_eq!(
            receipt.first_fault,
            Some(format!(
                "{exchange}: reply deadline expired; device boundary unconfirmed"
            ))
        );
        assert!(!receipt.stop_confirmed);
        assert_eq!(io.borrow().writes.len(), writes);
    }
}
#[test]
fn late_reply_and_clock_regression_retain_original_read_without_admission() {
    for end in [1_500_000, 9] {
        let io = Rc::new(RefCell::new(Io::default()));
        let time = Rc::new(Cell::new(10));
        let mut owner = make(io.clone(), time.clone(), config());
        discover(&mut owner, &io);
        // The read itself advances/regresses the injected clock, not a sleep.
        io.borrow_mut().on_read = Some((time.clone(), end + if end == 1_500_000 { 10 } else { 0 }));
        push(&io, fixture("ready"));
        owner.poll();
        assert_eq!(owner.state(), RxSessionV3State::Failed);
        let r = owner.close();
        assert!(
            r.records
                .iter()
                .any(|r| matches!(r,RxSessionV3Record::Read{bytes,..} if *bytes==fixture("ready")))
        );
        assert!(
            !r.records
                .iter()
                .any(|r| matches!(r, RxSessionV3Record::Admission(_)))
        );
        assert!(!r.stop_confirmed);
    }
}
#[test]
fn wrong_profile_failed_active_and_exhausted_reports_never_start() {
    for case in 0..5 {
        let io = Rc::new(RefCell::new(Io::default()));
        let mut owner = make(io.clone(), Rc::new(Cell::new(0)), config());
        owner.poll();
        let mut r = report();
        match case {
            0 => r.capabilities.data_bitrate_bps = Some(1000000),
            1 => r.state = CaptureStateV2::Failed,
            2 => r.state = CaptureStateV2::Capturing,
            3 => r.capture_epoch = u64::MAX,
            _ => r.state = CaptureStateV2::Stopping,
        };
        push(&io, control(SessionPayloadV3::DiscoveryReport(r), 2));
        owner.poll();
        assert_eq!(owner.state(), RxSessionV3State::Failed);
        assert_eq!(io.borrow().writes.len(), 1);
    }
}
#[test]
fn retention_reserves_before_read_and_write_without_losing_a_consumed_batch() {
    for slots in 4..20 {
        let cfg =
            RxSessionV3Config::new([0x11; 16], report().capabilities, 0, 1_500_000, slots, 259)
                .unwrap();
        let io = Rc::new(RefCell::new(Io::default()));
        let mut owner = make(io.clone(), Rc::new(Cell::new(0)), cfg);
        owner.poll();
        push(&io, vec![1; 600]);
        for _ in 0..500 {
            owner.poll();
        }
        let calls = io.borrow().read_calls;
        let writes = io.borrow().writes.len();
        owner.poll();
        owner.request_stop();
        assert_eq!(io.borrow().read_calls, calls);
        assert_eq!(io.borrow().writes.len(), writes);
        let r = owner.close();
        assert_eq!(r.state, RxSessionV3State::Failed);
        assert!(r.records.len() <= slots);
        let raw: usize =
            r.records
                .iter()
                .map(|r| match r {
                    RxSessionV3Record::Read { bytes, .. }
                    | RxSessionV3Record::Write { bytes, .. } => bytes.len(),
                    _ => 0,
                })
                .sum();
        assert!(raw <= 259);
    }
}
#[test]
fn source_fault_preserves_first_cause_and_refuses_later_output() {
    let io = Rc::new(RefCell::new(Io::default()));
    let mut owner = make(io.clone(), Rc::new(Cell::new(0)), config());
    activate(&mut owner, &io);
    // A framing error plus a valid frame in one consumed read: raw tail survives,
    // but it cannot restore current state or increment frame count.
    push(&io, [vec![1, 0], fixture("fd64")].concat());
    owner.poll();
    assert_eq!(owner.state(), RxSessionV3State::Failed);
    assert_eq!(owner.frames(), 0);
    let fault = owner.first_fault().unwrap().to_owned();
    owner.request_stop();
    owner.poll();
    assert_eq!(io.borrow().writes.len(), 2);
    let r = owner.close();
    assert_eq!(r.first_fault.as_deref(), Some(fault.as_str()));
    assert!(matches!(
        r.records.last(),
        Some(RxSessionV3Record::Unadmitted { .. })
    ));
    assert!(
        r.records
            .iter()
            .filter(|r| matches!(
                r,
                RxSessionV3Record::Write {
                    outcome: RxSessionV3WriteOutcome::LocallyAccepted,
                    ..
                }
            ))
            .count()
            == 2
    );
}

#[test]
fn closed_owner_receipt_reopens_exactly_and_corruption_never_becomes_success() {
    use cansim_application::{open_rx_session_v3_archive, save_rx_session_v3_archive};
    use cansim_physical::session_v3_recording::{
        RxSessionV3ArchiveOrigin, RxSessionV3ArchiveSource,
    };
    let root = std::env::temp_dir().join(format!("cansim-v3-archive-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    for bad in [false, true] {
        let io = Rc::new(RefCell::new(Io::default()));
        let mut owner = make(io.clone(), Rc::new(Cell::new(10)), config());
        activate(&mut owner, &io);
        push(&io, fixture("fd64"));
        owner.poll();
        if bad {
            push(&io, vec![1, 0]);
            owner.poll();
        } else {
            owner.request_stop();
            push(&io, stopped());
            owner.poll();
        }
        let receipt = owner.close();
        let source = RxSessionV3ArchiveSource {
            origin: RxSessionV3ArchiveOrigin::SyntheticCFixture,
            adapter: 7,
            channel: 0,
        };
        let path = root.join(if bad { "failed.csrs" } else { "good.csrs" });
        save_rx_session_v3_archive(&path, source, &receipt).unwrap();
        let reopened = open_rx_session_v3_archive(&path).unwrap();
        assert_eq!(reopened.source, source);
        assert_eq!(reopened.receipt, receipt);
        assert!(save_rx_session_v3_archive(&path, source, &receipt).is_err());
        let bytes = std::fs::read(&path).unwrap();
        let broken = root.join("broken.csrs");
        for n in [0, 8, bytes.len() / 2, bytes.len() - 1] {
            std::fs::write(&broken, &bytes[..n]).unwrap();
            assert!(open_rx_session_v3_archive(&broken).is_err());
        }
        let mut changed = bytes.clone();
        let middle = changed.len() / 2;
        changed[middle] ^= 1;
        std::fs::write(&broken, changed).unwrap();
        assert!(open_rx_session_v3_archive(&broken).is_err());
        let mut extra = bytes;
        extra.push(0);
        std::fs::write(&broken, extra).unwrap();
        assert!(open_rx_session_v3_archive(&broken).is_err());
    }
    std::fs::remove_dir_all(root).unwrap();
}
#[test]
fn discovery_prefix_and_pre_stop_receipt_cannot_count_as_replies() {
    let report = control(SessionPayloadV3::DiscoveryReport(report()), 2);
    let io = Rc::new(RefCell::new(Io::default()));
    let mut owner = make(io.clone(), Rc::new(Cell::new(0)), config());
    push(&io, report[..10].to_vec());
    owner.poll();
    push(&io, report[10..].to_vec());
    owner.poll();
    assert_eq!(owner.state(), RxSessionV3State::Discovering);
    assert_eq!(io.borrow().writes.len(), 1);
    push(&io, report);
    owner.poll();
    push(&io, fixture("ready"));
    owner.poll();
    push(&io, fixture("fd64"));
    owner.poll();
    let stop = stopped();
    push(&io, stop[..10].to_vec());
    owner.poll();
    owner.request_stop();
    push(&io, stop[10..].to_vec());
    owner.poll();
    assert_eq!(owner.state(), RxSessionV3State::Stopping);
    push(&io, stop);
    owner.poll();
    assert!(owner.close().stop_confirmed);
}
#[test]
fn deadline_bounds_even_local_write_and_read_error_is_recorded() {
    let time = Rc::new(Cell::new(0));
    let io = Rc::new(RefCell::new(Io {
        on_write: Some((time.clone(), 1_500_000)),
        ..Io::default()
    }));
    let mut owner = make(io.clone(), time, config());
    owner.poll();
    assert_eq!(owner.state(), RxSessionV3State::Failed);
    assert_eq!(io.borrow().writes.len(), 1);
    assert!(matches!(
        owner.records().last(),
        Some(RxSessionV3Record::Write {
            outcome: RxSessionV3WriteOutcome::LocallyAccepted,
            ..
        })
    ));
    let io = Rc::new(RefCell::new(Io {
        read_error: true,
        ..Io::default()
    }));
    let mut owner = make(io.clone(), Rc::new(Cell::new(0)), config());
    owner.poll();
    let r = owner.close();
    assert_eq!(r.state, RxSessionV3State::Failed);
    assert!(matches!(
        r.records.last(),
        Some(RxSessionV3Record::ReadError { .. })
    ));
    assert!(io.borrow().writes.is_empty());
}
#[test]
fn startup_settles_without_output_and_close_never_sends_stop() {
    let time = Rc::new(Cell::new(0));
    let io = Rc::new(RefCell::new(Io::default()));
    let cfg = RxSessionV3Config::new(
        [0x11; 16],
        report().capabilities,
        750000,
        1500000,
        8192,
        262144,
    )
    .unwrap();
    let mut owner = make(io.clone(), time.clone(), cfg);
    push(&io, b"ROM boot\n\0".to_vec());
    owner.poll();
    assert!(io.borrow().writes.is_empty());
    time.set(749999);
    owner.poll();
    assert!(io.borrow().writes.is_empty());
    time.set(750000);
    owner.poll();
    assert_eq!(io.borrow().writes.len(), 1);
    let receipt = owner.close();
    assert_eq!(receipt.state, RxSessionV3State::Discovering);
    assert!(!receipt.stop_confirmed);
    assert_eq!(io.borrow().writes.len(), 1);
}

#[test]
fn portable_runtime_transcript_drives_owner_and_reopens_both_outcomes() {
    use cansim_application::{open_rx_session_v3_archive, save_rx_session_v3_archive};
    use cansim_physical::session_v3_recording::{
        RxSessionV3ArchiveOrigin, RxSessionV3ArchiveSource,
    };
    fn runtime(name: &str) -> Vec<u8> {
        let line = include_str!("../../../hil/fixtures/gateway-rx-runtime-v3.hex")
            .lines()
            .find_map(|line| {
                let (key, value) = line.split_once(' ')?;
                (key == name).then_some(value)
            })
            .unwrap();
        line.as_bytes()
            .chunks_exact(2)
            .map(|s| u8::from_str_radix(std::str::from_utf8(s).unwrap(), 16).unwrap())
            .collect()
    }
    let root = std::env::temp_dir().join(format!("cansim-v3-runtime-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    for failed in [false, true] {
        let io = Rc::new(RefCell::new(Io::default()));
        let mut owner = make(io.clone(), Rc::new(Cell::new(10)), config());
        owner.poll();
        assert_eq!(io.borrow().writes[0], runtime("runtime_discover"));
        push(
            &io,
            runtime(if failed {
                "runtime_failed_report"
            } else {
                "runtime_report"
            }),
        );
        owner.poll();
        if failed {
            assert_eq!(owner.state(), RxSessionV3State::Failed);
            assert_eq!(io.borrow().writes.len(), 1);
        } else {
            assert_eq!(owner.state(), RxSessionV3State::AwaitingReady);
            assert_eq!(io.borrow().writes[1], runtime("runtime_start"));
            push(&io, runtime("runtime_ready"));
            owner.poll();
            assert_eq!(owner.state(), RxSessionV3State::Capturing);
            owner.request_stop();
            assert_eq!(io.borrow().writes[2], runtime("runtime_stop"));
            // The C owner queued a full FD64 frame before the Stop fence.
            // Both that prefix and its final boundary arrive after host Stop.
            push(
                &io,
                [runtime("runtime_fd64"), runtime("runtime_stopped")].concat(),
            );
            owner.poll();
            assert_eq!(owner.state(), RxSessionV3State::Stopped);
            assert_eq!(owner.frames(), 1);
        }
        let receipt = owner.close();
        assert_eq!(receipt.stop_confirmed, !failed);
        assert_eq!(receipt.first_fault.is_some(), failed);
        let path = root.join(if failed {
            "failed.csrs"
        } else {
            "healthy.csrs"
        });
        let source = RxSessionV3ArchiveSource {
            origin: RxSessionV3ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        };
        save_rx_session_v3_archive(&path, source, &receipt).unwrap();
        assert_eq!(open_rx_session_v3_archive(&path).unwrap().receipt, receipt);
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn actual_sdk_binding_uart_transcript_composes_with_shared_owner() {
    let sdk = |name: &str| -> Vec<u8> {
        let hex = include_str!("../../../hil/fixtures/c5-wire3-sdk-receive.hex")
            .lines()
            .find_map(|line| {
                let (key, value) = line.split_once(' ')?;
                (key == name).then_some(value)
            })
            .unwrap();
        hex.as_bytes()
            .chunks_exact(2)
            .map(|s| u8::from_str_radix(std::str::from_utf8(s).unwrap(), 16).unwrap())
            .collect()
    };
    let io = Rc::new(RefCell::new(Io::default()));
    let mut owner = make(io.clone(), Rc::new(Cell::new(10)), config());
    owner.poll();
    push(&io, sdk("sdk_report"));
    owner.poll();
    assert_eq!(owner.state(), RxSessionV3State::AwaitingReady);
    push(&io, sdk("sdk_ready"));
    owner.poll();
    assert_eq!(owner.state(), RxSessionV3State::Capturing);
    owner.request_stop();
    let original = [sdk("sdk_frame0"), sdk("sdk_frame1"), sdk("sdk_stopped")].concat();
    push(&io, original.clone());
    for _ in 0..3 {
        owner.poll();
    }
    assert_eq!(owner.state(), RxSessionV3State::Stopped);
    assert_eq!(owner.frames(), 2);
    let receipt = owner.close();
    assert!(receipt.stop_confirmed && receipt.first_fault.is_none());
    let reads: Vec<u8> = receipt
        .records
        .iter()
        .filter_map(|r| match r {
            RxSessionV3Record::Read { bytes, .. } => Some(bytes.clone()),
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(
        reads,
        [sdk("sdk_report"), sdk("sdk_ready"), original].concat()
    );
}

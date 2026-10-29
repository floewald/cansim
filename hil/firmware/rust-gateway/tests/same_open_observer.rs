#[path = "../examples/support/fault_observer.rs"]
mod observer;
use cansim_application::{
    ConnectionReservationRegistry, ConnectionReservationTarget, RxSessionV2Record, RxSessionV2State,
};
use cansim_esp32_serial::{CaptureLimits, DiagnosticCapture, DiagnosticSerial};
use cansim_physical::{GatewayRequestId, gateway_fault_payload_v2::*, gateway_packet_v2::*};
use cansim_rust_gateway_experiment::{Guarded, diagnostics::PlatformFailure};
use observer::Diagnostic;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    io::{self, Read, Write},
    rc::Rc,
};

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Healthy,
    BeforeDiscovery,
    BeforeReady,
    DuringCapture,
    PartialTail,
    NoReport,
    WrongBoot,
    WrongId,
    ByteLimit,
    PartialQuery,
    BrokenRead,
    PartialWrite,
    BadFlush,
}
struct Peer {
    runtime: Guarded,
    queue: VecDeque<u8>,
    mode: Mode,
    writes: Rc<RefCell<Vec<GatewayPacketV2Type>>>,
    dropped: Rc<Cell<bool>>,
    registry: ConnectionReservationRegistry,
    width: usize,
}
impl Peer {
    fn fault(&mut self) {
        self.runtime.record_first_fault(
            PlatformFailure::sdk(FaultStage::CanReceive, 259).snapshot(Some(123), Err(258)),
        );
        self.runtime.source_failed(123);
    }
    fn drain(&mut self) {
        while let Some(bytes) = self.runtime.output() {
            self.runtime.complete_write(bytes.len()).unwrap();
            self.queue.extend(bytes);
        }
    }
}
impl Write for Peer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        assert!(
            self.registry
                .claim(ConnectionReservationTarget::ExclusiveFallback, "competitor")
                .is_err()
        );
        let packet = GatewayPacketV2Codec::decode_framed(bytes).unwrap();
        let kind = packet.packet_type();
        self.writes.borrow_mut().push(kind);
        assert_ne!(
            kind,
            GatewayPacketV2Type::TxRequest,
            "observer must never send Arm/target/Disarm"
        );
        if self.mode == Mode::PartialWrite {
            return Ok(bytes.len() - 1);
        }
        if kind == GatewayPacketV2Type::Start
            && matches!(
                self.mode,
                Mode::BeforeReady
                    | Mode::PartialTail
                    | Mode::NoReport
                    | Mode::WrongBoot
                    | Mode::WrongId
                    | Mode::ByteLimit
                    | Mode::PartialQuery
            )
        {
            self.fault();
            if self.mode == Mode::PartialTail {
                self.queue.extend([3, 2, 3]);
            }
        }
        if kind == GatewayPacketV2Type::FaultQuery {
            assert!(self.runtime.failure().is_some());
            if self.mode == Mode::PartialQuery {
                return Ok(bytes.len() - 1);
            }
            if self.mode == Mode::ByteLimit {
                self.queue.extend([0; 8193]);
                return Ok(bytes.len());
            }
            if self.mode == Mode::NoReport {
                return Ok(bytes.len());
            }
            if self.mode == Mode::PartialTail {
                self.queue.push_back(0);
            }
            if matches!(self.mode, Mode::WrongBoot | Mode::WrongId) {
                self.queue.extend(GatewayPacketV2Codec::encode(
                    &FaultReport {
                        boot: if self.mode == Mode::WrongBoot { 8 } else { 7 },
                        configuration: 1,
                        capture_epoch: 0,
                        first: None,
                    }
                    .to_packet(if self.mode == Mode::WrongId {
                        GatewayRequestId::new(1001)
                    } else {
                        packet.request_id()
                    })
                    .unwrap(),
                ));
                return Ok(bytes.len());
            }
        }
        for b in bytes {
            self.runtime.receive_byte(*b, 100).unwrap();
        }
        self.drain();
        // Real Ready is queued first; failure then removes ordinary output but
        // not those already emitted bytes. The host later observes Stop timeout.
        if kind == GatewayPacketV2Type::Start && self.mode == Mode::DuringCapture {
            self.fault();
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.mode == Mode::BadFlush {
            Err(io::Error::other("flush failed"))
        } else {
            Ok(())
        }
    }
}
impl Read for Peer {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.mode == Mode::BrokenRead {
            return Err(io::Error::other("reader unavailable"));
        }
        if self.queue.is_empty() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        let n = out.len().min(self.width).min(self.queue.len());
        for b in &mut out[..n] {
            *b = self.queue.pop_front().unwrap();
        }
        Ok(n)
    }
}
impl Drop for Peer {
    fn drop(&mut self) {
        assert!(
            self.registry
                .claim(ConnectionReservationTarget::ExclusiveFallback, "competitor")
                .is_err(),
            "real stream must close before reservation release"
        );
        self.dropped.set(true);
    }
}
fn run_recorded(
    mode: Mode,
    width: usize,
) -> (
    observer::Observation,
    Vec<GatewayPacketV2Type>,
    DiagnosticCapture,
) {
    run_recorded_selected(mode, width, 1)
}
fn run_recorded_selected(
    mode: Mode,
    width: usize,
    schema: u8,
) -> (
    observer::Observation,
    Vec<GatewayPacketV2Type>,
    DiagnosticCapture,
) {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let writes = Rc::new(RefCell::new(vec![]));
    let dropped = Rc::new(Cell::new(false));
    let time = Rc::new(Cell::new(0u64));
    let clock = time.clone();
    let mut peer = Peer {
        runtime: Guarded::new(7, 1),
        queue: VecDeque::new(),
        mode,
        writes: writes.clone(),
        dropped: dropped.clone(),
        registry: registry.clone(),
        width,
    };
    if schema >= 2 {
        use cansim_physical::gateway_restart_payload_v2::{
            RestartDiagnostics, RetentionDisposition,
        };
        peer.runtime.set_restart_diagnostics(RestartDiagnostics {
            reset_reason: 5,
            disposition: RetentionDisposition::Missing,
            previous: None,
        });
    }
    if schema == 3 {
        peer.runtime.set_raw_reset_reasons(16, 9);
    }
    if mode == Mode::BeforeDiscovery {
        peer.fault();
    }
    let mut opens = 0;
    let capture = DiagnosticCapture::new(CaptureLimits::new(4096, 65536, 30_000_000).unwrap());
    let result = observer::observe_selected(
        &registry,
        || {
            opens += 1;
            Ok(DiagnosticSerial::new(peer, capture.clone()))
        },
        move || {
            let n = clock.get();
            clock.set(n + 1000);
            n
        },
        [1; 16],
        1,
        GatewayRequestId::new(1000),
        schema,
    )
    .unwrap();
    assert_eq!(opens, 1);
    assert!(dropped.get());
    assert!(
        registry
            .claim(ConnectionReservationTarget::ExclusiveFallback, "competitor")
            .is_ok()
    );
    let writes = writes.borrow().clone();
    (result, writes, capture)
}
#[test]
fn r5_fault_query_preserves_restart_data_without_changing_original_failure() {
    let (result, writes, _) = run_recorded_selected(Mode::BeforeDiscovery, 7, 2);
    assert!(!result.passed());
    assert_eq!(result.receipt.state, RxSessionV2State::Failed);
    let Diagnostic::Restart(json) = result.diagnostic else {
        panic!("missing R5 report")
    };
    let report: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(report["restart"]["reset_reason"], 5);
    assert_eq!(report["first_fault"]["error_code"], 259);
    assert_eq!(
        writes
            .iter()
            .filter(|k| **k == GatewayPacketV2Type::FaultQuery)
            .count(),
        1
    );
}
#[test]
fn r6_failure_uses_same_owner_and_exports_raw_reset_reasons() {
    let (result, writes, _) = run_recorded_selected(Mode::BeforeDiscovery, 7, 3);
    assert!(!result.passed());
    let Diagnostic::Restart(json) = result.diagnostic else {
        panic!("missing schema3 report")
    };
    let report: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(report["raw_reset"]["cpu0"], 16);
    assert_eq!(report["raw_reset"]["cpu1"], 9);
    assert_eq!(
        writes
            .iter()
            .filter(|k| **k == GatewayPacketV2Type::FaultQuery)
            .count(),
        1
    );
}
fn run(mode: Mode, width: usize) -> (observer::Observation, Vec<GatewayPacketV2Type>) {
    let (r, w, _) = run_recorded(mode, width);
    (r, w)
}
#[test]
fn failed_discovery_and_start_keep_real_fault_and_exact_single_open_without_control() {
    use GatewayPacketV2Type::*;
    for mode in [
        Mode::BeforeDiscovery,
        Mode::BeforeReady,
        Mode::DuringCapture,
        Mode::PartialTail,
    ] {
        for width in [1, 7, 256] {
            let (result, writes) = run(mode, width);
            assert!(!result.passed());
            assert_eq!(result.receipt.state, RxSessionV2State::Failed);
            assert!(!result.receipt.stop_confirmed);
            assert!(result.receipt.first_fault.is_some());
            let Diagnostic::Report(report) = result.diagnostic else {
                panic!("missing report: {:?}", result.diagnostic)
            };
            assert_eq!(report.boot, 7);
            assert_eq!(report.first.unwrap().error_code, 259);
            assert_eq!(report.first.unwrap().device_time_us, Some(123));
            assert_eq!(report.first.unwrap().status, Err(258));
            assert_eq!(writes.iter().filter(|k| **k == Discover).count(), 1);
            assert_eq!(
                writes.iter().filter(|k| **k == Start).count(),
                usize::from(mode != Mode::BeforeDiscovery)
            );
            assert_eq!(writes.iter().filter(|k| **k == FaultQuery).count(), 1);
            assert_eq!(writes.last(), Some(&FaultQuery));
        }
    }
}
#[test]
fn healthy_stop_is_not_a_reason_to_query_or_an_implicit_command() {
    let (result, writes) = run(Mode::Healthy, 7);
    assert!(result.passed());
    assert!(matches!(result.diagnostic, Diagnostic::NotNeeded));
    assert_eq!(
        writes,
        vec![
            GatewayPacketV2Type::Discover,
            GatewayPacketV2Type::Start,
            GatewayPacketV2Type::Stop
        ]
    );
}
#[test]
fn missing_or_foreign_boot_report_cannot_replace_original_failure() {
    for mode in [
        Mode::NoReport,
        Mode::WrongBoot,
        Mode::WrongId,
        Mode::ByteLimit,
        Mode::PartialQuery,
    ] {
        let (result, writes) = run(mode, 256);
        assert!(!result.passed());
        assert_eq!(result.receipt.state, RxSessionV2State::Failed);
        assert!(result.receipt.first_fault.unwrap().contains("deadline"));
        let Diagnostic::Unavailable(detail) = result.diagnostic else {
            panic!("expected unavailable")
        };
        assert!(!detail.is_empty());
        assert_eq!(
            writes
                .iter()
                .filter(|k| **k == GatewayPacketV2Type::FaultQuery)
                .count(),
            1
        );
    }
}
#[test]
fn uncertain_io_inhibits_query_and_never_retries() {
    for mode in [Mode::BrokenRead, Mode::PartialWrite, Mode::BadFlush] {
        let (result, writes) = run(mode, 7);
        assert!(!result.passed());
        assert_eq!(result.receipt.state, RxSessionV2State::Failed);
        assert!(matches!(result.diagnostic, Diagnostic::Unavailable(_)));
        assert_eq!(writes, vec![GatewayPacketV2Type::Discover]);
        assert_eq!(
            result
                .receipt
                .records
                .iter()
                .filter(|r| matches!(r, RxSessionV2Record::Write { .. }))
                .count(),
            1
        );
    }
}
#[test]
fn real_owner_failure_raw_bytes_and_diagnostic_projection_reopen_without_erasing_failure() {
    let (result, _, capture) = run_recorded(Mode::BeforeDiscovery, 7);
    let Diagnostic::Report(report) = result.diagnostic else {
        panic!("expected report")
    };
    let dir = std::env::temp_dir().join(format!(
        "cansim-r4b-reopen-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let source = cansim_application::RxSessionV2ArchiveSource {
        origin: cansim_application::RxSessionV2ArchiveOrigin::LiveEsp32Gateway,
        adapter: 1,
        channel: 0,
    };
    cansim_application::save_rx_session_v2_archive(
        dir.join("capture.rxv2"),
        source,
        &result.receipt,
    )
    .unwrap();
    let archive = cansim_application::open_rx_session_v2_archive(dir.join("capture.rxv2")).unwrap();
    assert_eq!(archive.records, result.receipt.records);
    assert_eq!(archive.summary, Some(result.receipt.summary()));
    assert_eq!(archive.summary.unwrap().state, RxSessionV2State::Failed);
    let json = cansim_rust_gateway_experiment::diagnostics::report_json(
        report,
        GatewayRequestId::new(1000),
    );
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["first_fault"]["error_code"], 259);
    let mut raw = vec![];
    capture.snapshot().unwrap().write_text(&mut raw).unwrap();
    let raw = String::from_utf8(raw).unwrap();
    assert!(raw.contains("truncation=None"));
    assert_eq!(raw.lines().filter(|l| l.contains(" write ok:")).count(), 2);
    // This untouched raw prefix starts at a frame boundary, so the existing
    // offline decoder must independently reconstruct the same diagnostic JSON.
    let raw_path = dir.join("serial.diag");
    std::fs::write(&raw_path, raw).unwrap();
    let status = std::process::Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "run",
            "--quiet",
            "--offline",
            "--example",
            "fault-diagnostics",
            "--",
            "--decode",
        ])
        .arg(&raw_path)
        .args(["--id", "1000", "--out"])
        .arg(dir.join("reopened.json"))
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(
        std::fs::read_to_string(dir.join("reopened.json")).unwrap(),
        json
    );
    // Keep test output local; this is generated synthetic evidence, not HIL.
}

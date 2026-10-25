//! Explicit fixed-cycle verifier; tests and --demo use no hardware.
use cansim_application::*;
use cansim_esp32_serial::{SessionV2GuardedSerial, open_session_v2_guarded_explicit};
use cansim_physical::{
    gateway_capture_admission_v2::CaptureAdmissionKindV2,
    gateway_packet_v2::GatewayPacketV2Codec,
    gateway_session_payload_v2::{SessionPayloadV2, SessionTerminalV2},
    gateway_tx_payload_v2::{TxControlV2, TxRequestPayloadV2, TxScopeV2},
};
use std::{
    hash::{BuildHasher, Hasher},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};
struct BenchPort(Box<dyn RxSessionV2Port + Send>);
impl RxSessionV2Port for BenchPort {
    fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
        self.0.read(b)
    }
    fn write_frame(&mut self, b: &[u8]) -> Result<(), String> {
        self.0.write_frame(b)
    }
}
#[derive(Debug, PartialEq, Eq)]
struct Options {
    demo: bool,
    port: Option<String>,
    audit: PathBuf,
    record: Option<PathBuf>,
    target: u16,
    seconds: u64,
}
const USAGE: &str = "session-v2-guarded-bench --demo --audit NEW_FILE [--record NEW_FILE]\nHardware: --port ENDPOINT --profile session-v2-guarded --execute-one-cycle --isolated-bench --servo-disconnected --audit NEW_FILE [--record NEW_FILE] [--target 0..1000] [--seconds 1..30]\nExplicitly authorizes one Arm/target/controller-success/Disarm/capture-Stop cycle, not retries or fault cleanup. Adapter1/channel0 Classic CAN500000; UART115200. Fresh operator permission and matching deployed image required. Disarm/resource close do not stop an actuator.";
fn options(args: &[String]) -> Result<Options, String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut o = Options {
        demo: false,
        port: None,
        audit: PathBuf::new(),
        record: None,
        target: 725,
        seconds: 10,
    };
    let mut profile = None;
    let mut args = args.iter();
    while let Some(k) = args.next() {
        if !seen.insert(k.as_str()) {
            return Err("duplicate option".into());
        }
        match k.as_str() {
            "--demo" => o.demo = true,
            "--port" => o.port = Some(args.next().ok_or("missing endpoint")?.clone()),
            "--profile" => profile = Some(args.next().ok_or("missing profile")?.as_str()),
            "--audit" => o.audit = args.next().ok_or("missing audit path")?.into(),
            "--record" => o.record = Some(args.next().ok_or("missing record path")?.into()),
            "--target" => {
                o.target = args
                    .next()
                    .ok_or("missing target")?
                    .parse()
                    .map_err(|_| "invalid target")?
            }
            "--seconds" => {
                o.seconds = args
                    .next()
                    .ok_or("missing duration")?
                    .parse()
                    .map_err(|_| "invalid duration")?
            }
            "--execute-one-cycle" | "--isolated-bench" | "--servo-disconnected" => (),
            _ => return Err("unknown option".into()),
        }
    }
    if o.target > 1000
        || !(1..=30).contains(&o.seconds)
        || o.audit.as_os_str().is_empty()
        || o.record.as_ref() == Some(&o.audit)
    {
        return Err("bounded target/deadline and distinct output paths required".into());
    }
    for p in std::iter::once(&o.audit).chain(o.record.iter()) {
        let s = p.to_str().ok_or("UTF-8 output path required")?;
        if s.is_empty() || s.len() > 4096 || s.trim() != s || s.chars().any(char::is_control) {
            return Err("invalid output path".into());
        }
    }
    if o.demo {
        if o.port.is_some()
            || profile.is_some()
            || o.target != 725
            || [
                "--execute-one-cycle",
                "--isolated-bench",
                "--servo-disconnected",
            ]
            .iter()
            .any(|f| seen.contains(f))
        {
            return Err("synthetic fixture cannot mix hardware intent or another target".into());
        }
    } else {
        let p = o
            .port
            .as_ref()
            .ok_or("explicit gateway endpoint required")?;
        if p.is_empty()
            || p.len() > 256
            || p.trim() != p
            || p.chars().any(char::is_control)
            || profile != Some("session-v2-guarded")
            || [
                "--execute-one-cycle",
                "--isolated-bench",
                "--servo-disconnected",
            ]
            .iter()
            .any(|f| !seen.contains(f))
        {
            return Err("explicit guarded profile, cycle and isolated/servo-disconnected preflight required".into());
        }
    }
    Ok(o)
}
fn new_output(path: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => return Err(format!("output already exists: {}", path.display())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(e.to_string()),
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if !parent.is_dir() {
        return Err("output parent must already exist".into());
    }
    Ok(())
}
fn nonce() -> [u8; 16] {
    // Correlation only, never authentication or a persisted/reused permission.
    let mut bytes = [0; 16];
    for half in bytes.chunks_exact_mut(8) {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write(b"guarded-v2-bench");
        half.copy_from_slice(&h.finish().to_le_bytes());
    }
    if bytes == [0; 16] {
        bytes[0] = 1;
    }
    bytes
}
fn wait(
    h: &GuardedMotorSessionV2Handle,
    deadline: Instant,
    ready: impl Fn(&GuardedMotorSessionV2LiveSnapshot) -> bool,
) -> Result<GuardedMotorSessionV2LiveSnapshot, String> {
    loop {
        let s = h.snapshot()?;
        if observation(&s, ready(&s))? {
            return Ok(s);
        }
        if Instant::now() >= deadline {
            return Err(
                "guarded cycle deadline; completion uncertain, no cleanup control sent".into(),
            );
        }
        thread::sleep(Duration::from_millis(1));
    }
}
fn observation(s: &GuardedMotorSessionV2LiveSnapshot, ready: bool) -> Result<bool, String> {
    // A terminal/Disarm observation can share a snapshot with a new audit fault.
    // Do not let the success predicate hide that fault and sequence more control.
    check_faults(s)?;
    if ready {
        return Ok(true);
    }
    if s.closed {
        return Err("guarded source closed before expected observation".into());
    }
    Ok(false)
}
fn check_faults(s: &GuardedMotorSessionV2LiveSnapshot) -> Result<(), String> {
    if s.worker_failure.is_some()
        || s.control.first_fault.is_some()
        || s.control.audit_failure.is_some()
    {
        return Err(format!("guarded cycle fault: {s:?}"));
    }
    Ok(())
}
fn stage(
    h: &GuardedMotorSessionV2Handle,
    deadline: Instant,
    a: GuardedMotorSessionV2Action,
) -> Result<(), String> {
    let remaining = remaining(deadline)?;
    let snapshot = h.snapshot()?;
    check_faults(&snapshot)?;
    let selection = snapshot.selection.ok_or("no live selection")?;
    h.submit(selection, a)?
        .recv_timeout(remaining)
        .map_err(|_| "staging receipt unavailable; no retry")??;
    Ok(())
}
fn remaining(deadline: Instant) -> Result<Duration, String> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|d| !d.is_zero())
        .ok_or_else(|| "cycle deadline elapsed; no further action staged".into())
}
fn cycle(h: &GuardedMotorSessionV2Handle, deadline: Instant, target: u16) -> Result<(), String> {
    stage(h, deadline, GuardedMotorSessionV2Action::Arm)?;
    wait(h, deadline, |s| s.control.armed)?;
    println!("Grant observed; one target requested: {target}");
    stage(h, deadline, GuardedMotorSessionV2Action::Target(target))?;
    let terminal = wait(h, deadline, |s| {
        s.control
            .commands
            .iter()
            .any(|c| matches!(c.phase, GuardedCommandPhaseV2::TerminalObserved { .. }))
    })?;
    if !terminal.control.commands.iter().any(|c| {
        matches!(
            c.phase,
            GuardedCommandPhaseV2::TerminalObserved {
                outcome: SessionTerminalV2::ControllerSuccess,
                ..
            }
        )
    }) {
        return Err("controller did not report success; no retry/cleanup command".into());
    }
    println!("Controller success observed; NOT ECU acknowledgement or motor-motion proof");
    stage(h, deadline, GuardedMotorSessionV2Action::Disarm)?;
    wait(h, deadline, |s| s.control.disarm_confirmed)?;
    println!("Disarm confirmed; NOT actuator-stop proof");
    remaining(deadline)?;
    check_faults(&h.snapshot()?)?;
    h.request_capture_stop();
    wait(h, deadline, |s| s.closed)?;
    Ok(())
}
fn failed_prefix(
    mut recording: Option<RxSessionV2RecorderWorker>,
    records: Vec<RxSessionV2Record>,
    why: String,
) -> Result<(), String> {
    // Caller has already closed the source. Preserve constructor/handshake
    // evidence too, without inventing a whole guarded-attempt final receipt.
    if let Some(w) = recording.as_mut() {
        for r in records {
            if w.submit(std::sync::Arc::new(r)).is_err() {
                break;
            }
        }
        println!("Pre-attachment trace prefix (unfinalized): {:?}", w.close());
    }
    Err(why)
}
fn failed_setup<P: RxSessionV2Port, C: FnMut() -> u64>(
    rx: RxSessionV2Owner<P, C>,
    recording: Option<RxSessionV2RecorderWorker>,
    why: String,
) -> Result<(), String> {
    let receipt = rx.close();
    println!(
        "Pre-attachment source receipt: state={:?} records={} fault={:?}; no control requested",
        receipt.state,
        receipt.records.len(),
        receipt.first_fault
    );
    failed_prefix(recording, receipt.records, why)
}
fn run(o: &Options, opener: impl FnOnce() -> Result<BenchPort, String>) -> Result<(), String> {
    new_output(&o.audit)?;
    if let Some(p) = &o.record {
        new_output(p)?;
    }
    let source = RxSessionV2ArchiveSource {
        origin: if o.demo {
            RxSessionV2ArchiveOrigin::SyntheticCFixture
        } else {
            RxSessionV2ArchiveOrigin::LiveEsp32Gateway
        },
        adapter: 1,
        channel: 0,
    };
    // Declared before source: every early return drops source before storage.
    // Audit scope is unknown until Ready; actual create-new audit occurs below,
    // still strictly before any command readiness or Arm intent.
    let recording = o
        .record
        .as_ref()
        .map(|p| {
            RxSessionV2Recording::create(p, source)
                .map_err(|e| e.to_string())
                .and_then(|w| RxSessionV2RecorderWorker::start(256, w))
        })
        .transpose()?;
    new_output(&o.audit)?;
    let registry = ConnectionReservationRegistry::new(1).map_err(|e| format!("{e:?}"))?;
    let started = Instant::now();
    let deadline = started + Duration::from_secs(o.seconds);
    let clock = Box::new(move || u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX))
        as Box<dyn FnMut() -> u64 + Send>;
    let mut rx = RxSessionV2Owner::open_guarded_observer(
        &registry,
        if o.demo { [0x11; 16] } else { nonce() },
        500000,
        RxSessionV2Limits::default(),
        opener,
        clock,
    )?;
    while rx.state() != RxSessionV2State::Capturing {
        if rx.state() == RxSessionV2State::Failed || Instant::now() >= deadline {
            return failed_setup(
                rx,
                recording,
                "capture handshake failed/deadline; zero control requested".into(),
            );
        }
        rx.poll();
        thread::sleep(Duration::from_millis(1));
    }
    let ready = rx.records().iter().find_map(|r| match r {
        RxSessionV2Record::Admission(a) => match a.classification {
            CaptureAdmissionKindV2::Ready { value, .. } => Some(value),
            _ => None,
        },
        _ => None,
    });
    let Some(ready) = ready else {
        return failed_setup(rx, recording, "Ready unavailable".into());
    };
    let context = GuardedAuditContextV1 {
        run_id: nonce(),
        source,
        scope: TxScopeV2 {
            identity: cansim_physical::gateway_session_payload_v2::CaptureIdentityV2 {
                boot: ready.proposal.boot,
                capture_epoch: ready.capture_epoch,
                nonce: ready.proposal.nonce,
            },
            configuration: ready.configuration,
        },
    };
    let sink = match GuardedAuditRecordingV1::create(&o.audit, context) {
        Ok(w) => w,
        Err(e) => return failed_setup(rx, recording, format!("required audit create: {e}")),
    };
    let audit = match GuardedAuditWorkerV1::start(32, sink) {
        Ok(w) => w,
        Err(e) => return failed_setup(rx, recording, e),
    };
    let prefix = rx.records().to_vec();
    let owner = match GuardedMotorSessionV2Owner::attach(rx, audit) {
        Ok(owner) => owner,
        Err(e) => return failed_prefix(recording, prefix, e),
    };
    drop(prefix); // Failure-only backup, not a second live evidence cache.
    let mut bg = if let Some(w) = recording {
        BackgroundGuardedMotorSessionV2Owner::start_recorded(owner, 32, w)?
    } else {
        BackgroundGuardedMotorSessionV2Owner::start(owner, 32)?
    };
    let result = cycle(&bg.handle(), deadline, o.target);
    let closed = bg.close();
    let receipt = bg.receipt();
    if let Some(r) = receipt {
        println!(
            "Source receipt: state={:?} stop-confirmed={} frames={} records={} fault={:?} omitted-records={} omitted-bytes={}",
            r.state,
            r.stop_confirmed,
            r.frames,
            r.records.len(),
            r.first_fault,
            r.omitted_records,
            r.omitted_bytes
        );
    } else {
        println!("Source receipt unavailable; completion uncertain");
    }
    let healthy = receipt.is_some_and(|r| {
        r.stop_confirmed
            && r.frames > 0
            && r.first_fault.is_none()
            && r.omitted_records == 0
            && r.omitted_bytes == 0
    });
    if let Some(status) = receipt.and_then(|r| {
        r.records.iter().rev().find_map(|r| match r {
            RxSessionV2Record::Admission(a) => match &a.classification {
                CaptureAdmissionKindV2::Evidence {
                    value,
                    concern: None,
                } => match &value.body {
                    cansim_physical::gateway_evidence_payload_v2::EvidenceBodyV2::Frame {
                        frame,
                        ..
                    } => cansim_motor_target_v1::decode_motor_status(frame).ok(),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        })
    }) {
        println!(
            "Last observed fixture status: actual={} target={} ticks (historical CAN observation, NOT command ACK or measured shaft position)",
            status.actual_position_ticks(),
            status.target_position_ticks()
        );
    }
    // Evaluate each cleanup receipt even after failure, without overwriting the
    // original error or issuing an implicit Disarm/Stop/retry.
    let audit = bg.finish_audit();
    println!("Required audit finish: {audit:?}");
    let trace = if o.record.is_some() {
        let r = bg.finish_recording();
        println!("Optional full trace finish: {r:?}");
        r.map(|_| ())
    } else {
        Ok(())
    };
    result.and(closed).and(audit.map(|_| ())).and(trace)?;
    if !healthy {
        return Err("no healthy frame/clean Stop evidence; not a successful bench run".into());
    }
    Ok(())
}
fn main() {
    let result = options(&std::env::args().skip(1).collect::<Vec<_>>()).and_then(|o| {
        println!(
            "source={} adapter=1 channel=0 Classic500000 target={} audit={} optional-trace={:?}",
            if o.demo {
                "SYNTHETIC C FIXTURE"
            } else {
                "EXPLICIT PHYSICAL GUARDED V2"
            },
            o.target,
            o.audit.display(),
            o.record
        );
        if o.demo {
            run(&o, || Ok(synthetic::open(&o)))
        } else {
            // No application control is emitted by this opener itself. The
            // explicit one-cycle CLI action above authorizes the fixed sequence.
            run(&o, || {
                open_session_v2_guarded_explicit(o.port.as_deref().unwrap())
                    .map(|p| BenchPort(Box::new(p)))
            })
        }
    });
    if let Err(e) = result {
        eprintln!("{e}\n{USAGE}");
        std::process::exit(1);
    }
}
mod synthetic {
    use super::*;
    use std::sync::{Arc, Mutex};
    fn vector(text: &str, key: &str) -> Vec<u8> {
        let hex = text
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{key} ")))
            .unwrap();
        hex.as_bytes()
            .chunks_exact(2)
            .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
            .collect()
    }
    #[derive(Default)]
    struct State {
        closed: bool,
        controls: Vec<TxControlV2>,
        stop: usize,
        fail_arm: bool,
        silent_arm: bool,
    }
    struct Fixture {
        pending: Vec<u8>,
        ready: std::collections::VecDeque<u8>,
        state: Arc<Mutex<State>>,
        audit: PathBuf,
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            self.state.lock().unwrap().closed = true;
        }
    }
    impl Read for Fixture {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            let n = b.len().min(self.ready.len());
            for v in &mut b[..n] {
                *v = self.ready.pop_front().unwrap();
            }
            if n == 0 {
                Err(io::ErrorKind::TimedOut.into())
            } else {
                Ok(n)
            }
        }
    }
    impl Write for Fixture {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            let n = b.len().min(3);
            self.pending.extend_from_slice(&b[..n]);
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            let bytes = std::mem::take(&mut self.pending);
            let packet = GatewayPacketV2Codec::decode_framed(&bytes).unwrap();
            let mut s = self.state.lock().unwrap();
            let mixed = include_str!("../../../hil/fixtures/gateway-guarded-runtime-v2.hex");
            let reply = if let Ok(q) = TxRequestPayloadV2::decode(&packet) {
                // Validate real intent readback at the actual transport write,
                // rather than mistaking storage queue admission for persistence.
                let audit = open_guarded_audit_v1(&self.audit).unwrap();
                assert!(audit.entries.iter().any(|e|matches!(e,GuardedAuditEntryV1::Intent{write:RxSessionV2Record::Write{bytes:b,..}} if *b==bytes)));
                s.controls.push(q.control);
                match q.control {
                    TxControlV2::Arm => {
                        if s.fail_arm {
                            return Err(io::ErrorKind::BrokenPipe.into());
                        }
                        if s.silent_arm {
                            vec![]
                        } else {
                            vector(mixed, "mixed.1")
                        }
                    }
                    TxControlV2::MoveTo { target_ticks, .. } => {
                        assert_eq!(target_ticks, 725);
                        (2..6)
                            .flat_map(|i| vector(mixed, &format!("mixed.{i}")))
                            .collect()
                    }
                    TxControlV2::Disarm { .. } => vector(mixed, "mixed.6"),
                }
            } else {
                match SessionPayloadV2::decode(&packet).unwrap() {
                    SessionPayloadV2::Discover => vector(
                        include_str!("../../../hil/fixtures/session-v2-rx-cli.hex"),
                        "read.0",
                    ),
                    SessionPayloadV2::Start(_) => vector(mixed, "mixed.0"),
                    SessionPayloadV2::Stop(_) => {
                        s.stop += 1;
                        vector(mixed, "mixed.7")
                    }
                    _ => panic!("no other output permitted"),
                }
            };
            self.ready.extend(reply);
            Ok(())
        }
    }
    pub(super) fn open(o: &Options) -> BenchPort {
        fixture(o, Arc::new(Mutex::new(State::default())))
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        use std::sync::atomic::{AtomicU64, Ordering};
        fn settings() -> Options {
            static NEXT: AtomicU64 = AtomicU64::new(1);
            let path = std::env::temp_dir().join(format!(
                "cansim-guarded-cli-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::SeqCst)
            ));
            Options {
                demo: true,
                port: None,
                audit: path.with_extension("audit"),
                record: Some(path.with_extension("csrs")),
                target: 725,
                seconds: 5,
            }
        }
        fn args(values: &[&str]) -> Vec<String> {
            values.iter().map(|v| (*v).into()).collect()
        }
        #[test]
        fn expired_cycle_deadline_refuses_before_staging_any_further_action() {
            assert!(remaining(Instant::now() - Duration::from_millis(1)).is_err());
        }
        #[test]
        fn simultaneous_success_and_audit_failure_refuses_before_next_cycle_action() {
            let s = GuardedMotorSessionV2LiveSnapshot {
                motor_panel: Default::default(),
                selection: None,
                control: GuardedMotorSessionV2Snapshot {
                    target_policy:
                        cansim_application::GuardedMotorTargetPolicyV2::DisconnectedFixture,
                    source_state: Some(RxSessionV2State::Capturing),
                    commands: vec![],
                    cycles_started: 1,
                    cycle_limit: 1,
                    audit_growing: false,
                    audit_remaining_bytes: None,
                    control_budget_reached: true,
                    commands_omitted: 0,
                    can_arm: false,
                    can_target: false,
                    can_disarm: false,
                    pending: None,
                    armed: false,
                    disarm_confirmed: true,
                    grant_host_deadline_us: None,
                    first_fault: None,
                    audit_failure: Some("injected required audit failure".into()),
                    audit_gap: true,
                    coalesced_audit_evidence: 0,
                },
                closed: false,
                worker_failure: None,
                total_records: 0,
                retained_records: 0,
            };
            // Both terminal success and confirmed Disarm predicates may coexist
            // with a new fault. Neither allows the CLI to sequence another action.
            assert!(observation(&s, true).is_err());
            assert!(check_faults(&s).is_err());
        }
        #[test]
        fn parser_requires_explicit_hardware_cycle_and_rejects_mixed_or_invalid_intent() {
            assert!(options(&args(&["--demo", "--audit", "new.audit"])).is_ok());
            let hardware = args(&[
                "--port",
                "/dev/example",
                "--profile",
                "session-v2-guarded",
                "--execute-one-cycle",
                "--isolated-bench",
                "--servo-disconnected",
                "--audit",
                "new.audit",
            ]);
            assert!(options(&hardware).is_ok());
            for flag in [
                "--execute-one-cycle",
                "--isolated-bench",
                "--servo-disconnected",
            ] {
                let without: Vec<_> = hardware
                    .iter()
                    .filter(|s| s.as_str() != flag)
                    .cloned()
                    .collect();
                assert!(options(&without).is_err());
            }
            for bad in [
                vec![],
                args(&["--port", "/dev/example", "--audit", "new.audit"]),
                args(&["--demo", "--audit", "a", "--port", "x"]),
                args(&["--demo", "--audit", "a", "--target", "1001"]),
                args(&["--demo", "--audit", "a", "--seconds", "0"]),
                args(&["--demo", "--demo", "--audit", "a"]),
                args(&["--demo", "--audit", "a", "--record", "a"]),
            ] {
                assert!(options(&bad).is_err());
            }
        }
        #[test]
        fn real_transport_owner_audit_and_optional_trace_complete_one_synthetic_cycle() {
            let o = settings();
            let state = Arc::new(Mutex::new(State::default()));
            run(&o, || Ok(fixture(&o, state.clone()))).unwrap();
            let s = state.lock().unwrap();
            assert!(s.closed);
            assert_eq!(s.controls.len(), 3);
            assert_eq!(s.stop, 1);
            let audit = open_guarded_audit_v1(&o.audit).unwrap();
            assert!(audit.closed.is_some());
            let archive = open_rx_session_v2_archive(o.record.as_ref().unwrap()).unwrap();
            assert_eq!(archive.recovery, RxSessionV2ArchiveRecovery::Finalized);
            assert_eq!(
                archive.source.origin,
                RxSessionV2ArchiveOrigin::SyntheticCFixture
            );
            let summary = archive.summary.unwrap();
            assert!(summary.stop_confirmed && summary.frames > 0 && summary.first_fault.is_none());
        }
        #[test]
        fn existing_output_refuses_before_port_factory_and_is_not_overwritten() {
            let o = settings();
            let file = std::fs::File::create_new(&o.audit).unwrap();
            drop(file);
            assert!(run(&o, || panic!("preflight must precede factory")).is_err());
            assert_eq!(std::fs::metadata(o.audit).unwrap().len(), 0);
        }
        #[test]
        fn late_required_audit_collision_preserves_handshake_prefix_and_sends_no_arm() {
            let o = settings();
            let state = Arc::new(Mutex::new(State::default()));
            assert!(
                run(&o, || {
                    std::fs::File::create_new(&o.audit).unwrap();
                    Ok(fixture(&o, state.clone()))
                })
                .is_err()
            );
            let s = state.lock().unwrap();
            assert!(s.closed && s.controls.is_empty() && s.stop == 0);
            let archive = open_rx_session_v2_archive(o.record.as_ref().unwrap()).unwrap();
            assert_eq!(archive.recovery, RxSessionV2ArchiveRecovery::Incomplete);
            assert!(archive.records.iter().any(|r|matches!(r,RxSessionV2Record::Admission(a) if matches!(a.classification,CaptureAdmissionKindV2::Ready{..}))));
            assert!(archive.summary.is_none());
            assert_eq!(std::fs::metadata(o.audit).unwrap().len(), 0);
        }
        #[test]
        fn uncertain_arm_or_reply_deadline_never_retries_or_sends_hidden_cleanup_control() {
            for fail_arm in [false, true] {
                let mut o = settings();
                o.seconds = 1;
                let state = Arc::new(Mutex::new(State {
                    fail_arm,
                    silent_arm: !fail_arm,
                    ..Default::default()
                }));
                assert!(run(&o, || Ok(fixture(&o, state.clone()))).is_err());
                let s = state.lock().unwrap();
                assert!(s.closed);
                assert_eq!(s.controls, vec![TxControlV2::Arm]);
                assert_eq!(s.stop, 0);
                let archive = open_rx_session_v2_archive(o.record.as_ref().unwrap()).unwrap();
                assert!(!archive.summary.is_some_and(|r| r.stop_confirmed));
            }
        }
    }
    fn fixture(o: &Options, s: Arc<Mutex<State>>) -> BenchPort {
        BenchPort(Box::new(SessionV2GuardedSerial::new(Fixture {
            pending: vec![],
            ready: Default::default(),
            state: s,
            audit: o.audit.clone(),
        })))
    }
}

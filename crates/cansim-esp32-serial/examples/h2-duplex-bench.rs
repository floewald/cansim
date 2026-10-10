//! Opt-in isolated HIL entrypoint. Default tests exercise guards, not hardware.
use cansim_application::*;
use cansim_core::AdapterId;
use cansim_esp32_serial::{
    CaptureLimits, DiagnosticCapture, DiagnosticSerial, Esp32H2Duplex, Esp32H2GatewaySerial,
    open_h2_explicit,
};
use cansim_physical::{PhysicalChannelId, PhysicalHistorySource};
use std::{
    fs::{File, OpenOptions},
    io::{self, BufReader, Read, Write},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, PartialEq, Eq)]
struct Options {
    port: String,
    seconds: u64,
    control: bool,
    diagnostics: Option<String>,
}
#[derive(Debug, PartialEq, Eq)]
enum Action {
    Command(MotorH2Command),
    Quit,
}
const USAGE: &str = "h2-duplex-bench --port ENDPOINT --isolated-bench --servo-disconnected [--seconds 1..120] [--enable-control | --diagnostics NEW_FILE]\nFixed adapter 1/channel 0, Classic CAN 500000 bit/s. Default: capability requests and reception only.\nDiagnostics: receive-only original I/O prefix; 4096 events/256 KiB/run-duration, exported after close.\nControl mode accepts separate arm, target 0..1000, disarm, quit commands. No automatic arm/retry.\nFinite deadline/exit closes resources, NOT confirmed Disarm or actuator-stop proof.";
fn options(args: &[String]) -> Result<Options, String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut port = None;
    let mut seconds = 30;
    let mut control = false;
    let mut diagnostics = None;
    let mut args = args.iter();
    while let Some(key) = args.next() {
        if !seen.insert(key.as_str()) {
            return Err("duplicate option".into());
        }
        match key.as_str() {
            "--port" => {
                port = Some(args.next().ok_or("missing port")?.clone());
            }
            "--seconds" => {
                seconds = args
                    .next()
                    .ok_or("missing duration")?
                    .parse::<u64>()
                    .map_err(|_| "invalid duration")?;
            }
            "--enable-control" => control = true,
            "--diagnostics" => {
                diagnostics = Some(args.next().ok_or("missing diagnostics path")?.clone())
            }
            "--isolated-bench" | "--servo-disconnected" => {}
            _ => return Err("unknown option".into()),
        }
    }
    let port = port.ok_or("explicit gateway port required")?;
    if let Some(path) = &diagnostics
        && (control || path.is_empty() || path.len() > 4096 || path.chars().any(char::is_control))
    {
        return Err("diagnostics require a valid new output path and receive-only mode".into());
    }
    if port.is_empty()
        || port.len() > 256
        || port.chars().any(char::is_control)
        || !(1..=120).contains(&seconds)
        || !seen.contains("--isolated-bench")
        || !seen.contains("--servo-disconnected")
    {
        return Err(
            "explicit isolated/servo-disconnected preflight and bounded duration required".into(),
        );
    }
    Ok(Options {
        port,
        seconds,
        control,
        diagnostics,
    })
}
fn action(text: &str, control: bool, state: PhysicalMotorH2ControlState) -> Result<Action, String> {
    let words: Vec<_> = text.split_whitespace().collect();
    match words.as_slice() {
        ["quit"] if state == PhysicalMotorH2ControlState::Disarmed => Ok(Action::Quit),
        ["quit"] => Err("wait for confirmed Disarm before quit".into()),
        ["arm"] if control => Ok(Action::Command(MotorH2Command::Arm)),
        ["disarm"] if control => Ok(Action::Command(MotorH2Command::Disarm)),
        ["target", value] if control => {
            let target = value.parse::<u16>().map_err(|_| "invalid target")?;
            Ok(Action::Command(MotorH2Command::MoveTo(
                StagedMotorTarget::move_to(target).map_err(|_| "target outside 0..1000")?,
            )))
        }
        _ => Err("unknown command or control mode not enabled".into()),
    }
}
fn can_close(state: PhysicalMotorH2ControlState, faulted: bool, pending: bool) -> bool {
    // A failed/partial Arm write leaves the lifecycle enum Disarmed while the
    // gateway may have received it. Conservatively retain all latched faults;
    // the enum alone cannot establish the absence of device-side authority.
    state == PhysicalMotorH2ControlState::Disarmed && !faulted && !pending
}
fn console<R: Read>(input: R, sender: mpsc::SyncSender<Result<String, String>>) {
    let mut line = Vec::with_capacity(64);
    let mut overflow = false;
    for byte in BufReader::new(input).bytes() {
        let byte = match byte {
            Ok(byte) => byte,
            Err(error) => {
                let _ = sender.try_send(Err(error.to_string()));
                return;
            }
        };
        if byte == b'\n' {
            let command = if overflow {
                Err("input exceeds 64 bytes".into())
            } else {
                String::from_utf8(std::mem::take(&mut line))
                    .map_err(|_| "input is not UTF-8".into())
            };
            if sender.try_send(command).is_err() {
                eprintln!("console inbox full/closed: input refused, not retried");
            }
            line.clear();
            overflow = false;
        } else if line.len() < 64 {
            line.push(byte);
        } else {
            overflow = true;
        }
    }
    // EOF isn't permission to disconnect an armed gateway. Main enforces its
    // deadline; this input-only thread never owns hardware and isn't joined.
}
fn run(settings: Options) -> Result<(), String> {
    // Create-new prevents accidental evidence overwrite. Preflight the output
    // before opening hardware; export after run_bench returns and joins its owner,
    // even when initial capability writes, intake or authority acceptance fail.
    let diagnostic = prepare_diagnostics(&settings)?;
    let result = run_bench(settings, diagnostic.as_ref().map(|(c, _)| c.clone()));
    if let Some((capture, file)) = diagnostic
        && let Err(error) = finish_diagnostic_export(&capture, file, &result)
    {
        return Err(format!(
            "diagnostic export FAILED: {error}; original run-result={result:?}; partial output is not complete"
        ));
    }
    result
}
fn prepare_diagnostics(settings: &Options) -> Result<Option<(DiagnosticCapture, File)>, String> {
    let Some(path) = &settings.diagnostics else {
        return Ok(None);
    };
    let mut file =
        create_diagnostic_output(path).map_err(|e| format!("diagnostic output preflight: {e}"))?;
    writeln!(file, "selected-port={:?} adapter=1 channel=0 classic-bitrate=500000 provenance=adapter-io-original\nexport=pending no-crash-durability", settings.port)
        .map_err(|e| format!("diagnostic header: {e}"))?;
    let limits =
        CaptureLimits::new(4096, 262_144, settings.seconds * 1_000_000).map_err(str::to_owned)?;
    Ok(Some((DiagnosticCapture::new(limits), file)))
}
fn finish_diagnostic_export(
    capture: &DiagnosticCapture,
    mut output: impl Write,
    result: &Result<(), String>,
) -> Result<(), String> {
    let snapshot = capture.snapshot().map_err(str::to_owned)?;
    println!(
        "diagnostic prefix: {} I/O calls, {} bytes, truncation={:?}; not device receipt or a complete CAN trace",
        snapshot.records.len(),
        snapshot.retained_bytes,
        snapshot.truncation
    );
    writeln!(output, "run-result={result:?}").map_err(|e| e.to_string())?;
    snapshot
        .write_text(&mut output)
        .map_err(|e| e.to_string())?;
    // Ordinary export completion, not full-run capture or crash durability.
    writeln!(output, "export=finished")
        .and_then(|_| output.flush())
        .map_err(|e| e.to_string())
}
fn create_diagnostic_output(path: &str) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}
trait BenchIo: Read + Write + Send {}
impl<T: Read + Write + Send> BenchIo for T {}
fn run_bench(settings: Options, capture: Option<DiagnosticCapture>) -> Result<(), String> {
    println!(
        "Selected gateway {} · adapter 1/channel 0 · Classic 500000 bit/s · {}",
        settings.port,
        if settings.control {
            "manual control enabled"
        } else {
            "receive-only"
        }
    );
    println!("{USAGE}");
    let registry = ConnectionReservationRegistry::new(1).map_err(|e| format!("{e:?}"))?;
    let reservation = registry
        .claim(
            ConnectionReservationTarget::ExclusiveFallback,
            "h2-duplex-bench",
        )
        .map_err(|e| format!("{e:?}"))?;
    let mut owner = BackgroundMotorH2Owner::start(
        PhysicalHistorySource::LiveEsp32Gateway {
            adapter: AdapterId::new(1),
            channel: PhysicalChannelId::new(0),
        },
        8192,
        32,
        1,
        reservation,
        move || {
            let port = open_h2_explicit(
                &settings.port,
                AdapterId::new(1),
                PhysicalChannelId::new(0),
                Duration::from_millis(50),
            )
            .map_err(|e| e.to_string())?
            .into_inner();
            let port: Box<dyn BenchIo> = match capture {
                Some(capture) => Box::new(DiagnosticSerial::new(port, capture)),
                None => Box::new(port),
            };
            Esp32H2Duplex::new(Esp32H2GatewaySerial::new(
                port,
                AdapterId::new(1),
                PhysicalChannelId::new(0),
            ))
            .map_err(|e| e.to_string())
        },
    )
    .map_err(|e| format!("{e:?}"))?;
    let handle = owner.handle();
    let (sender, receiver) = mpsc::sync_channel(1);
    if settings.control {
        thread::Builder::new()
            .name("bench-console".into())
            .spawn(move || console(io::stdin().lock(), sender))
            .map_err(|e| e.to_string())?;
    }
    let end = Instant::now() + Duration::from_secs(settings.seconds);
    let mut next_view = Instant::now();
    let mut cursor = None;
    let mut response_sequence = 0;
    let mut pending: Option<MotorH2CommandTicket> = None;
    while Instant::now() < end {
        let view = handle.snapshot().map_err(|e| format!("{e:?}"))?;
        if Instant::now() >= next_view {
            println!(
                "state={:?} capability={:?} current={:?} historical={:?} fault={:?}",
                view.motor.control_state,
                view.motor.capability,
                view.motor.current_status,
                view.motor.latest_status,
                view.motor.fault
            );
            let page = handle.page(cursor, 64).map_err(|e| e.to_string())?;
            if let Some(omitted) = page.omitted {
                println!(
                    "DISPLAY OMISSION {:?}; not a physical CAN-loss count",
                    omitted
                );
            }
            for row in page.rows {
                println!(
                    "raw #{} {:?}",
                    row.reference().sequence().value(),
                    row.event()
                );
            }
            cursor = Some(page.next_cursor);
            if let Some(first) = view.motor.responses.first()
                && first.sequence > response_sequence + 1
            {
                println!("response display omitted through #{}", first.sequence - 1);
            }
            for response in view
                .motor
                .responses
                .iter()
                .filter(|r| r.sequence > response_sequence)
            {
                println!("response #{} {:?}", response.sequence, response.response);
            }
            if let Some(last) = view.motor.responses.last() {
                response_sequence = last.sequence;
            }
            next_view = Instant::now() + Duration::from_secs(1);
        }
        if view.closed {
            return Err(format!(
                "worker closed: {:?}; no Disarm/actuator-stop proof",
                view.motor.fault
            ));
        }
        if let Some(ticket) = &pending
            && let Some(result) = ticket.try_result().map_err(|e| format!("{e:?}"))?
        {
            println!("dispatch receipt {result:?}; not controller success or ECU effect");
            pending = None;
        }
        if let Ok(input) = receiver.try_recv() {
            if pending.is_some() {
                eprintln!("dispatch pending: input refused, not retried");
            } else {
                // Refresh after a receipt: an earlier Disarmed snapshot must
                // not let quit race a newly dispatched Arm.
                let now = handle.snapshot().map_err(|e| format!("{e:?}"))?;
                match input
                    .and_then(|line| action(&line, settings.control, now.motor.control_state))
                {
                    Ok(Action::Quit) => {
                        if can_close(
                            now.motor.control_state,
                            now.motor.fault.is_some(),
                            pending.is_some(),
                        ) {
                            break;
                        }
                        eprintln!(
                            "quit refused: fault/dispatch uncertainty; no confirmed absence of authority"
                        );
                    }
                    Ok(Action::Command(command)) => {
                        println!("operator intent {command:?} context={:?}", now.context);
                        match handle.submit(now.context, command) {
                            Ok(ticket) => pending = Some(ticket),
                            Err(error) => eprintln!("admission refused: {error:?}; not retried"),
                        }
                    }
                    Err(error) => eprintln!("input refused: {error}"),
                }
            }
        }
        thread::sleep(Duration::from_millis(50));
    }
    let view = owner.stop().map_err(|e| format!("{e:?}"))?;
    println!(
        "resource shutdown: {:?}; fault={:?}; raw/response history bounded, not a durable recording",
        view.motor.control_state, view.motor.fault
    );
    if !can_close(
        view.motor.control_state,
        view.motor.fault.is_some(),
        pending.is_some(),
    ) {
        return Err("deadline/shutdown with outstanding or uncertain authority/dispatch; NOT confirmed Disarm/actuator stop".into());
    }
    if view.motor.fault.is_some() {
        return Err("fault retained; hardware acceptance failed".into());
    }
    if view.motor.capability.is_none() || view.motor.latest_status.is_none() {
        return Err("capability/status absent; no working motor-bus proof".into());
    }
    Ok(())
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.as_slice() == ["--help"] {
        println!("{USAGE}");
        return;
    }
    if let Err(error) = options(&args).and_then(run) {
        eprintln!("{error}\n{USAGE}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }
    #[test]
    fn diagnostic_capture_is_explicit_and_cannot_enable_control() {
        let valid = "--port /dev/test --isolated-bench --servo-disconnected";
        assert!(options(&args(&format!("{valid} --diagnostics /tmp/example.diag"))).is_ok());
        for tail in [
            "--diagnostics",
            "--diagnostics /tmp/test --enable-control",
            "--diagnostics /tmp/test --diagnostics /tmp/other",
        ] {
            assert!(options(&args(&format!("{valid} {tail}"))).is_err());
        }
    }
    #[test]
    fn diagnostic_output_never_overwrites_existing_evidence() {
        let path = std::env::temp_dir().join(format!(
            "cansim-diagnostic-create-new-{}",
            std::process::id()
        ));
        let path = path.to_str().unwrap();
        let mut file = create_diagnostic_output(path).unwrap();
        file.write_all(b"original evidence").unwrap();
        drop(file);
        assert_eq!(
            create_diagnostic_output(path).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(std::fs::read(path).unwrap(), b"original evidence");
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn failed_handshake_still_exports_original_prefix_and_export_error_is_visible() {
        let capture = DiagnosticCapture::new(CaptureLimits::new(10, 1000, 100).unwrap());
        struct FailedWrite;
        impl Read for FailedWrite {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                panic!("no read after initial write failed")
            }
        }
        impl Write for FailedWrite {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::ErrorKind::BrokenPipe.into())
            }
            fn flush(&mut self) -> io::Result<()> {
                panic!("no flush after write failed")
            }
        }
        let port = DiagnosticSerial::with_clock(FailedWrite, capture.clone(), || 1);
        let error = Esp32H2Duplex::new(Esp32H2GatewaySerial::new(
            port,
            AdapterId::new(1),
            PhysicalChannelId::new(0),
        ))
        .err()
        .unwrap();
        let result = Err(error.to_string());
        let mut output = vec![];
        finish_diagnostic_export(&capture, &mut output, &result).unwrap();
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("run-result=Err("));
        assert!(text.contains("write error:BrokenPipe"));
        assert!(text.ends_with("export=finished\n"));
        assert!(finish_diagnostic_export(&capture, FailedWrite, &result).is_err());
    }
    #[test]
    fn disarmed_enum_is_not_close_proof_after_uncertain_dispatch() {
        let disarmed = PhysicalMotorH2ControlState::Disarmed;
        assert!(!can_close(disarmed, true, false));
        assert!(!can_close(disarmed, false, true));
        assert!(can_close(disarmed, false, false));
    }
    #[test]
    fn console_bounds_input_and_never_retries_a_full_inbox() {
        let (sender, receiver) = mpsc::sync_channel(1);
        console(&b"arm\ndisarm\n"[..], sender);
        assert_eq!(receiver.recv().unwrap().unwrap(), "arm");
        assert!(receiver.try_recv().is_err());
        let (sender, receiver) = mpsc::sync_channel(1);
        console([vec![b'a'; 65], vec![b'\n']].concat().as_slice(), sender);
        assert!(receiver.recv().unwrap().unwrap_err().contains("64"));
        let (sender, receiver) = mpsc::sync_channel(1);
        console(&b"\xff\n"[..], sender);
        assert!(receiver.recv().unwrap().is_err());
    }
    #[test]
    fn explicit_preflight_and_bounded_duration_are_required_before_open() {
        let valid = "--port /dev/test --isolated-bench --servo-disconnected";
        assert_eq!(
            options(&args(valid)).unwrap(),
            Options {
                port: "/dev/test".into(),
                seconds: 30,
                control: false,
                diagnostics: None
            }
        );
        for input in [
            "",
            "--port /dev/test",
            "--port /dev/test --isolated-bench",
            "--port /dev/test --servo-disconnected",
        ] {
            assert!(options(&args(input)).is_err());
        }
        for tail in [
            "--seconds 0",
            "--seconds 121",
            "--seconds -1",
            "--port /dev/other",
            "--whatever",
            "--enable-control --enable-control",
        ] {
            assert!(options(&args(&format!("{valid} {tail}"))).is_err());
        }
    }
    #[test]
    fn commands_require_control_opt_in_and_quit_requires_disarmed() {
        let disarmed = PhysicalMotorH2ControlState::Disarmed;
        assert_eq!(
            action("arm", true, disarmed).unwrap(),
            Action::Command(MotorH2Command::Arm)
        );
        assert_eq!(
            action("target 500", true, disarmed).unwrap(),
            Action::Command(MotorH2Command::MoveTo(
                StagedMotorTarget::move_to(500).unwrap()
            ))
        );
        assert_eq!(action("quit", false, disarmed).unwrap(), Action::Quit);
        for input in ["arm", "target 500", "disarm"] {
            assert!(action(input, false, disarmed).is_err());
        }
        for input in [
            "target 1001",
            "target -1",
            "target 500 extra",
            "arm extra",
            "send 0x100",
        ] {
            assert!(action(input, true, disarmed).is_err());
        }
        assert!(action("quit", true, PhysicalMotorH2ControlState::CommandSettled).is_err());
    }
}

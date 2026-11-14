#![forbid(unsafe_code)]

use cansim_application::{
    LocalRecordingAnalysis, MAX_PHYSICAL_SNAPSHOT_FACTS, PhysicalRecordingAnalysis,
    PhysicalSessionError, PhysicalSessionInspection, PhysicalStreamCapture,
    PhysicalStreamRecordingAnalysis, PhysicalStreamSourceFailure, discover_devices,
    run_motor_demo_preset, run_recording_demo, save_physical_history_snapshot,
};
use cansim_cli::{
    CliCommand, GatewaySnapshotOptions, HELP_TEXT, parse_arguments, render_device_inventory,
    render_motor_demo, render_physical_recording_inspection, render_physical_recording_summary,
    render_physical_stream_inspection, render_physical_stream_summary_json,
    render_recording_inspection, write_motor_demo_html,
};
use cansim_core::{AdapterId, RecordingId};
use cansim_esp32_serial::{SerialDeviceDiscovery, open_explicit};
use cansim_physical::recording::PhysicalRecordingContext;
use cansim_physical::{
    GatewayRequestId, HostReceiptTimeUs, PhysicalChannelId, PhysicalGatewayEvent,
    PhysicalHistorySource,
};
use std::time::{Duration, Instant};

fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    match parse_arguments(&arguments) {
        Ok(CliCommand::RunConfiguredMeasurement { input, operations }) => {
            match cansim_cli::configured_measurement::run(&input, &operations) {
                Ok(report) => println!("{report}"),
                Err(error) => {
                    eprintln!("Configured measurement failed: {error}");
                    std::process::exit(1);
                }
            }
        }
        Ok(CliCommand::ValidateMotorWorkspace { input }) => {
            match cansim_cli::read_motor_workspace(&input) {
                Ok(definition) => println!(
                    "Valid virtual motor workspace: {} (no run started; no hardware access)",
                    definition.spec().name
                ),
                Err(error) => {
                    eprintln!("Workspace validation failed: {error}");
                    std::process::exit(1);
                }
            }
        }
        Ok(CliCommand::RunMotorWorkspace {
            input,
            action,
            duration_ms,
        }) => {
            let result = cansim_cli::read_motor_workspace(&input).and_then(|definition| {
                definition
                    .run(&action, duration_ms)
                    .map_err(|error| error.to_string())
            });
            match result {
                Ok(report) => println!("{}", cansim_cli::render_motor_workspace(&report)),
                Err(error) => {
                    eprintln!("Virtual workspace run failed: {error}");
                    std::process::exit(1);
                }
            }
        }
        Ok(CliCommand::ListSerialDevices) => match discover_devices(&SerialDeviceDiscovery) {
            Ok(inventory) => print!("{}", render_device_inventory(&inventory)),
            Err(error) => {
                eprintln!("Cansim device listing failed: {error}");
                std::process::exit(1);
            }
        },
        Ok(CliCommand::DemoMotorV1 {
            include_trace,
            html_output,
            preset,
        }) => match run_motor_demo_preset(preset) {
            Ok(report) => {
                print!("{}", render_motor_demo(&report, include_trace));
                if let Some(path) = html_output {
                    if let Err(error) = write_motor_demo_html(&path, &report) {
                        eprintln!("Cansim visual report failed: {error}");
                        std::process::exit(1);
                    }
                    println!("Wrote read-only workbench snapshot: {}", path.display());
                }
            }
            Err(error) => {
                eprintln!("Cansim motor demo failed: {error}");
                std::process::exit(1);
            }
        },
        Ok(CliCommand::DemoRecordingV1 { output }) => match run_recording_demo(&output) {
            Ok(report) => println!(
                "Cansim virtual recording-v1 demo\nmode: virtual; hardware: not used\nrecording: {}\nstatus: finalized (file-sync-all-succeeded)\nrecording id: {}\ncommitted facts: {} through sequence {}\nreplay: not implemented",
                output.display(),
                report.recording_id(),
                report.fact_count(),
                report.final_sequence(),
            ),
            Err(error) => {
                eprintln!("Cansim recording demo failed: {error}");
                std::process::exit(1);
            }
        },
        Ok(CliCommand::InspectRecordingV1 { input, limit }) => {
            match LocalRecordingAnalysis::open(input) {
                Ok(analysis) => match analysis.page(None, limit) {
                    Ok(page) => print!("{}", render_recording_inspection(&page)),
                    Err(error) => {
                        eprintln!("Cansim recording inspection failed: {error}");
                        std::process::exit(1);
                    }
                },
                Err(error) => {
                    eprintln!("Cansim recording inspection failed: {error}");
                    std::process::exit(1);
                }
            }
        }
        Ok(CliCommand::InspectPhysicalSnapshotV1 { input, limit }) => {
            let result = PhysicalRecordingAnalysis::open(input)
                .and_then(|analysis| analysis.page(None, limit).map(|page| (analysis, page)));
            match result {
                Ok((analysis, page)) => {
                    print!("{}", render_physical_recording_summary(&analysis));
                    print!("{}", render_physical_recording_inspection(&page));
                }
                Err(error) => {
                    eprintln!("Cansim physical snapshot inspection failed: {error}");
                    std::process::exit(1);
                }
            }
        }
        Ok(CliCommand::InspectPhysicalStreamV1 { input, limit }) => {
            let result = PhysicalStreamRecordingAnalysis::open(input)
                .and_then(|analysis| render_physical_stream_inspection(&analysis, limit));
            match result {
                Ok(output) => print!("{output}"),
                Err(error) => {
                    eprintln!("Cansim physical stream inspection failed: {error}");
                    std::process::exit(1);
                }
            }
        }
        Ok(CliCommand::InspectPhysicalStreamSummaryJson { input }) => {
            match PhysicalStreamRecordingAnalysis::open(input) {
                Ok(analysis) => println!("{}", render_physical_stream_summary_json(&analysis)),
                Err(error) => {
                    eprintln!("Cansim physical stream summary failed: {error}");
                    std::process::exit(1);
                }
            }
        }
        Ok(CliCommand::ReceiveGatewayH1 {
            port,
            adapter,
            channel,
            duration_ms,
            snapshot,
            recording,
        }) => {
            let result = if let Some(recording) = recording {
                record_gateway_h1(&port, adapter, channel, duration_ms, &recording)
            } else {
                receive_gateway_h1(&port, adapter, channel, duration_ms, snapshot.as_ref())
            };
            if let Err(error) = result {
                eprintln!("Cansim H1 gateway receive failed: {error}");
                std::process::exit(1);
            }
        }
        Ok(CliCommand::Help) => print_help(),
        Err(error) => {
            eprintln!("{error}");
            // Failed commands must not contaminate a redirected machine-output
            // stream. Explicit help still belongs on stdout.
            eprint!("{HELP_TEXT}");
            std::process::exit(2);
        }
    }
}

/// Receives evidence only; the selected serial port is never used to send a
/// CAN frame. The only host-to-gateway bytes are the capability request.
fn receive_gateway_h1(
    port: &str,
    adapter: u64,
    channel: u16,
    duration_ms: u64,
    snapshot: Option<&GatewaySnapshotOptions>,
) -> Result<(), String> {
    if let Some(options) = snapshot {
        // Reject an existing destination before opening hardware; the writer
        // independently uses create-new semantics to cover later races.
        match std::fs::symlink_metadata(&options.output) {
            Ok(_) => {
                return Err(format!(
                    "snapshot output already exists: {}",
                    options.output.display()
                ));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
        if let Some(parent) = options
            .output
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
    }
    let adapter = AdapterId::new(adapter);
    let channel = PhysicalChannelId::new(channel);
    let mut serial = open_explicit(port, adapter, channel, Duration::from_millis(50))
        .map_err(|error| error.to_string())?;
    let capacity = if snapshot.is_some() {
        MAX_PHYSICAL_SNAPSHOT_FACTS
    } else {
        8_192
    };
    let mut inspection = PhysicalSessionInspection::live_esp32_gateway(adapter, channel, capacity)
        .map_err(|error| error.to_string())?;
    let started = Instant::now();
    serial
        .begin_capabilities(GatewayRequestId::new(1))
        .map_err(|error| error.to_string())?;
    let mut capability_attempts = 1;
    let mut capability_seen = false;

    while started.elapsed() < Duration::from_millis(duration_ms) {
        if capability_retry_due(started.elapsed(), capability_attempts, capability_seen) {
            serial
                .retry_capabilities(GatewayRequestId::new(1))
                .map_err(|error| error.to_string())?;
            capability_attempts += 1;
        }
        let host_time = HostReceiptTimeUs::new(
            u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX),
        );
        let events = serial
            .read_once(host_time)
            .map_err(|error| error.to_string())?;
        capability_seen |= events
            .iter()
            .any(|event| matches!(event, PhysicalGatewayEvent::Capabilities(_)));
        if append_receive_batch(&mut inspection, events, snapshot.is_some())? {
            break;
        }
    }
    // This is intentionally not a streaming writer: release the serial reader
    // before filesystem export/inspection can block, preserving clear ownership.
    drop(serial);

    if let Some(options) = snapshot {
        let finalization = save_physical_history_snapshot(
            &inspection,
            &options.output,
            RecordingId::new(options.recording_id),
        )
        .map_err(|error| error.to_string())?;
        println!(
            "Saved end-of-run physical snapshot: {}",
            options.output.display()
        );
        println!("artifact: {finalization:?}; not proof of complete bus capture");
        println!("durability: export after serial close only; not a continuous recorder");
    }

    let page = inspection
        .page(None, 256)
        .map_err(|error| error.to_string())?;
    println!("Cansim H1 gateway receive");
    println!("mode: physical; receive-only; CAN transmission: unavailable");
    println!(
        "source: {:?}; retained facts: {}; history exhausted: {}",
        page.source(),
        inspection.snapshot().facts().len(),
        page.history_exhausted()
    );
    let retained = inspection.snapshot();
    let capabilities = retained
        .facts()
        .iter()
        .filter(|fact| matches!(fact.event(), PhysicalGatewayEvent::Capabilities(_)))
        .count();
    let frames = retained
        .facts()
        .iter()
        .filter(|fact| matches!(fact.event(), PhysicalGatewayEvent::CanFrameObserved(_)))
        .count();
    println!("capability reports: {capabilities}; observed CAN frames: {frames}");
    println!("capability requests sent: {capability_attempts} (bounded receive-only handshake)");
    if capabilities == 0 || frames == 0 {
        println!(
            "receive warning: capability or CAN frame evidence is absent; serial-open/expiry alone does not prove a working bus"
        );
    }
    if inspection.history_exhausted() {
        println!(
            "receive stopped early: retention capacity exhausted; requested duration not completed; saved facts are only the accepted prefix"
        );
    }
    for fact in page.facts() {
        println!(
            "{}",
            render_physical_fact(fact.append_sequence().value(), fact.event())
        );
    }
    if let Some(values) = inspection.current_values() {
        println!(
            "latest motor status: actual={} ticks; target={} ticks",
            values.actual_position_ticks(),
            values.target_position_ticks()
        );
    }
    if page.has_more() {
        println!("trace output: first 256 retained facts shown; more facts remain");
    }
    Ok(())
}

/// Returns true only when bounded snapshot intake must stop. The first refusal
/// latches source exhaustion in the application, so an exported file cannot
/// disguise a truncated source as a complete run. Other errors stay errors.
fn append_receive_batch(
    inspection: &mut PhysicalSessionInspection,
    events: Vec<PhysicalGatewayEvent>,
    export_prefix: bool,
) -> Result<bool, String> {
    for event in events {
        match inspection.ingest(event) {
            Ok(_) => {}
            Err(PhysicalSessionError::HistoryCapacityExhausted) if export_prefix => {
                return Ok(true);
            }
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(false)
}

/// Reopening USB can race with gateway readiness. Retry only the identical
/// empty capability request, at most twice, never CAN commands or control.
fn capability_retry_due(elapsed: Duration, attempts: u32, capability_seen: bool) -> bool {
    !capability_seen
        && (1..3).contains(&attempts)
        && elapsed >= Duration::from_millis(u64::from(attempts) * 500)
}

/// A synchronous, finite low-rate recording. Errors/drop preserve the pending
/// artifact; finalization is never called from cleanup or an intake error path.
fn record_gateway_h1(
    port: &str,
    adapter: u64,
    channel: u16,
    duration_ms: u64,
    options: &GatewaySnapshotOptions,
) -> Result<(), String> {
    match std::fs::symlink_metadata(&options.output) {
        Ok(_) => {
            return Err(format!(
                "recording output already exists: {}",
                options.output.display()
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.to_string()),
    }
    if let Some(parent) = options
        .output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let adapter = AdapterId::new(adapter);
    let channel = PhysicalChannelId::new(channel);
    let context = PhysicalRecordingContext {
        recording_id: RecordingId::new(options.recording_id),
        source: PhysicalHistorySource::LiveEsp32Gateway { adapter, channel },
    };
    // Preflight storage before opening hardware. Even a later port/handshake
    // error now has an explicitly unclean artifact that can be inspected.
    let mut capture = create_stream_capture(options, context)?;
    // Publish recovery location before intake: Ctrl-C/process termination may
    // bypass every normal completion/error message, but must not finish.
    println!(
        "Recording started: {}; interrupted attempts remain unclean; recover with inspect physical-stream-v1",
        options.output.display()
    );
    let result = (|| -> Result<(), String> {
        let mut serial = recording_source_result(
            &mut capture,
            PhysicalStreamSourceFailure::Open,
            open_explicit(port, adapter, channel, Duration::from_millis(50)),
        )?;
        let started = Instant::now();
        recording_source_result(
            &mut capture,
            PhysicalStreamSourceFailure::Handshake,
            serial.begin_capabilities(GatewayRequestId::new(1)),
        )?;
        let mut capability_attempts = 1;
        let mut capability_seen = false;
        while started.elapsed() < Duration::from_millis(duration_ms) {
            if capability_retry_due(started.elapsed(), capability_attempts, capability_seen) {
                recording_source_result(
                    &mut capture,
                    PhysicalStreamSourceFailure::Handshake,
                    serial.retry_capabilities(GatewayRequestId::new(1)),
                )?;
                capability_attempts += 1;
            }
            let host_time = HostReceiptTimeUs::new(
                u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX),
            );
            let events = recording_source_result(
                &mut capture,
                PhysicalStreamSourceFailure::Read,
                serial.read_once(host_time),
            )?;
            for event in events {
                capability_seen |= matches!(event, PhysicalGatewayEvent::Capabilities(_));
                capture.record(event).map_err(|e| e.to_string())?;
            }
        }
        drop(serial);
        capture.finish().map_err(|e| e.to_string())?;
        println!(
            "capability requests sent: {capability_attempts} (bounded receive-only handshake)"
        );
        Ok(())
    })();
    if let Err(error) = result {
        return Err(format!(
            "{error}; recording not finalized: {}; inspect physical-stream-v1 for the available prefix",
            options.output.display()
        ));
    }
    println!(
        "Saved finite incremental physical recording: {}",
        options.output.display()
    );
    println!(
        "capture: receive-only; CAN transmission: unavailable; file-sync per fact; low-rate only; not a power-loss or complete-bus guarantee"
    );
    let analysis =
        PhysicalStreamRecordingAnalysis::open(&options.output).map_err(|e| e.to_string())?;
    print!(
        "{}",
        render_physical_stream_inspection(&analysis, 32).map_err(|e| e.to_string())?
    );
    Ok(())
}

fn create_stream_capture(
    options: &GatewaySnapshotOptions,
    context: PhysicalRecordingContext,
) -> Result<PhysicalStreamCapture, String> {
    PhysicalStreamCapture::create(&options.output, context).map_err(|e| format!(
        "{e}; recording creation failed at {}; partial artifact may exist; no finalization performed", options.output.display()))
}

fn recording_source_result<T, E: std::fmt::Display>(
    capture: &mut PhysicalStreamCapture,
    stage: PhysicalStreamSourceFailure,
    result: Result<T, E>,
) -> Result<T, String> {
    result.map_err(|error| {
        // A refused transition must retain an earlier writer uncertainty or a
        // closed receipt. Report actual health, never replace the first cause.
        let _ = capture.fail_source(stage);
        let health = capture.health();
        format!(
            "{error}; recording state: {:?}; first failure: {:?}",
            health.state, health.failure
        )
    })
}

fn render_physical_fact(sequence: u64, event: &PhysicalGatewayEvent) -> String {
    match event {
        PhysicalGatewayEvent::CanFrameObserved(observed) => {
            let frame = observed.frame();
            let payload = frame
                .payload()
                .unwrap_or(&[])
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<Vec<_>>()
                .join(" ");
            format!(
                "#{sequence} CAN observed: {:?} 0x{:x} [{}]",
                frame.form(),
                frame.identifier().raw(),
                payload
            )
        }
        _ => format!("#{sequence} {event:?}"),
    }
}

fn print_help() {
    print!("{HELP_TEXT}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_physical::{
        HostDataLoss, HostDataLossReason, HostEventMetadata, PhysicalDataLossQuantity,
    };

    fn loss() -> PhysicalGatewayEvent {
        PhysicalGatewayEvent::HostDataLoss(
            HostDataLoss::new(
                HostEventMetadata::new(None, HostReceiptTimeUs::new(1)),
                PhysicalDataLossQuantity::Exact(1),
                HostDataLossReason::GatewaySequenceGap,
            )
            .unwrap(),
        )
    }

    fn source_test_capture() -> (std::path::PathBuf, PhysicalStreamCapture) {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = source_test_path(nonce);
        let capture = PhysicalStreamCapture::create(
            &path,
            PhysicalRecordingContext {
                recording_id: RecordingId::new(1),
                source: PhysicalHistorySource::FakeGatewayTest {
                    adapter: AdapterId::new(1),
                    channel: PhysicalChannelId::new(0),
                },
            },
        )
        .unwrap();
        (path, capture)
    }

    fn source_test_path(nonce: u128) -> std::path::PathBuf {
        static ATTEMPT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let attempt = ATTEMPT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "cansim-cli-source-failure-{}-{nonce}-{attempt}",
            std::process::id()
        ))
    }

    #[test]
    fn same_clock_tick_cannot_reuse_source_test_directory() {
        // Full recording gate exposed parallel tests sharing one clock tick.
        assert_ne!(source_test_path(42), source_test_path(42));
    }

    #[test]
    fn recording_source_failure_mapping_preserves_detail_stage_and_saved_prefix() {
        for stage in [
            PhysicalStreamSourceFailure::Open,
            PhysicalStreamSourceFailure::Handshake,
            PhysicalStreamSourceFailure::Read,
        ] {
            let (path, mut capture) = source_test_capture();
            let raw = cansim_application::development_physical_motor_bench_events()[1].clone();
            capture.record(raw.clone()).unwrap();
            let source_error =
                std::io::Error::new(std::io::ErrorKind::BrokenPipe, "synthetic source detail");
            let result = recording_source_result::<(), _>(&mut capture, stage, Err(source_error));
            let error = result.unwrap_err();
            assert!(error.contains("synthetic source detail"));
            assert!(error.contains("Failed"));
            assert!(error.contains(&format!("Source({stage:?})")));
            assert_eq!(
                capture.health().state,
                cansim_application::PhysicalStreamCaptureState::Failed
            );
            assert!(capture.finish().is_err());
            let prefix = PhysicalStreamRecordingAnalysis::open(&path).unwrap();
            assert_eq!(prefix.facts()[0].event(), &raw);
            assert!(prefix.current_values().is_none());
            assert!(!path.join("physical_stream_manifest.v1").exists());
            std::fs::remove_dir_all(path).unwrap();
        }
    }

    #[test]
    fn recording_source_result_does_not_relabel_writer_failure_or_successful_completion() {
        let (path, mut capture) = source_test_capture();
        let initial = capture.health();
        assert_eq!(
            recording_source_result::<_, &str>(
                &mut capture,
                PhysicalStreamSourceFailure::Read,
                Ok(73)
            )
            .unwrap(),
            73
        );
        assert_eq!(capture.health(), initial);
        capture.stop().unwrap();
        capture.finish().unwrap();
        assert_eq!(
            capture.health().state,
            cansim_application::PhysicalStreamCaptureState::Finalized
        );
        std::fs::remove_dir_all(path).unwrap();

        let (path, mut capture) = source_test_capture();
        std::fs::write(
            path.join("physical_stream_chunks")
                .join("00000000000000000001.chunk.v1"),
            b"blocked",
        )
        .unwrap();
        assert!(
            capture
                .record(cansim_application::development_physical_motor_bench_events()[1].clone())
                .is_err()
        );
        let failed = capture.health();
        assert_eq!(
            failed.failure.unwrap().kind,
            cansim_application::PhysicalStreamCaptureFailureKind::WriterIndeterminate
        );
        let error = recording_source_result::<(), _>(
            &mut capture,
            PhysicalStreamSourceFailure::Read,
            Err("secondary source error"),
        )
        .unwrap_err();
        assert!(error.contains("secondary source error"));
        assert!(error.contains("WriterIndeterminate"));
        assert_eq!(capture.health(), failed);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn recording_creation_failure_reports_the_selected_output_for_partial_recovery() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let output = std::env::temp_dir()
            .join(format!(
                "cansim-missing-parent-{}-{nonce}",
                std::process::id()
            ))
            .join("recording");
        let options = GatewaySnapshotOptions {
            output: output.clone(),
            recording_id: 1,
        };
        let context = PhysicalRecordingContext {
            recording_id: RecordingId::new(1),
            source: PhysicalHistorySource::FakeGatewayTest {
                adapter: AdapterId::new(1),
                channel: PhysicalChannelId::new(0),
            },
        };
        // No parent exists: exercise creation-error formatting without requiring
        // unreliable permission/disk-full faults or touching a serial device.
        let error = match create_stream_capture(&options, context) {
            Err(e) => e,
            Ok(_) => panic!("creation must fail"),
        };
        assert!(
            error.contains(output.to_str().unwrap()),
            "missing selected path: {error}"
        );
    }

    #[test]
    fn overflow_stops_snapshot_intake_and_marks_the_saved_prefix_not_silent_truncation() {
        let mut inspection = PhysicalSessionInspection::live_esp32_gateway(
            AdapterId::new(1),
            PhysicalChannelId::new(0),
            1,
        )
        .unwrap();
        assert!(append_receive_batch(&mut inspection, vec![loss(), loss(), loss()], true).unwrap());
        assert_eq!(inspection.snapshot().facts().len(), 1);
        assert!(inspection.snapshot().history_exhausted());
        assert!(inspection.current_values().is_none());
    }

    #[test]
    fn normal_batch_continues_and_ordinary_receive_preserves_its_error_behavior() {
        let mut inspection = PhysicalSessionInspection::live_esp32_gateway(
            AdapterId::new(1),
            PhysicalChannelId::new(0),
            1,
        )
        .unwrap();
        assert!(!append_receive_batch(&mut inspection, vec![loss()], true).unwrap());
        assert!(append_receive_batch(&mut inspection, vec![loss()], false).is_err());
    }

    #[test]
    fn capability_retry_is_bounded_and_stops_on_valid_report() {
        assert!(!capability_retry_due(Duration::from_millis(499), 1, false));
        assert!(capability_retry_due(Duration::from_millis(500), 1, false));
        assert!(capability_retry_due(Duration::from_millis(1000), 2, false));
        assert!(!capability_retry_due(Duration::from_secs(60), 3, false));
        assert!(!capability_retry_due(Duration::from_secs(60), 1, true));
        assert!(!capability_retry_due(Duration::from_secs(60), 0, false));
    }
}

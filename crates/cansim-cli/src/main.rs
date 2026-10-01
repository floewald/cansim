#![forbid(unsafe_code)]

use cansim_application::{
    LocalRecordingAnalysis, PhysicalSessionInspection, run_motor_demo_preset, run_recording_demo,
};
use cansim_cli::{
    CliCommand, HELP_TEXT, parse_arguments, render_motor_demo, render_recording_inspection,
    write_motor_demo_html,
};
use cansim_core::AdapterId;
use cansim_esp32_serial::open_explicit;
use cansim_physical::{
    GatewayRequestId, HostReceiptTimeUs, PhysicalChannelId, PhysicalGatewayEvent,
};
use std::time::{Duration, Instant};

fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    match parse_arguments(&arguments) {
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
        Ok(CliCommand::ReceiveGatewayH1 {
            port,
            adapter,
            channel,
            duration_ms,
        }) => {
            if let Err(error) = receive_gateway_h1(&port, adapter, channel, duration_ms) {
                eprintln!("Cansim H1 gateway receive failed: {error}");
                std::process::exit(1);
            }
        }
        Ok(CliCommand::Help) => print_help(),
        Err(error) => {
            eprintln!("{error}");
            print_help();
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
) -> Result<(), String> {
    let adapter = AdapterId::new(adapter);
    let channel = PhysicalChannelId::new(channel);
    let mut serial = open_explicit(port, adapter, channel, Duration::from_millis(50))
        .map_err(|error| error.to_string())?;
    let mut inspection = PhysicalSessionInspection::live_esp32_gateway(adapter, channel, 8_192)
        .map_err(|error| error.to_string())?;
    let started = Instant::now();
    serial
        .begin_capabilities(GatewayRequestId::new(1))
        .map_err(|error| error.to_string())?;

    while started.elapsed() < Duration::from_millis(duration_ms) {
        let host_time = HostReceiptTimeUs::new(
            u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX),
        );
        for event in serial
            .read_once(host_time)
            .map_err(|error| error.to_string())?
        {
            inspection
                .ingest(event)
                .map_err(|error| error.to_string())?;
        }
    }

    let page = inspection
        .page(None, 256)
        .map_err(|error| error.to_string())?;
    println!("Cansim H1 gateway receive");
    println!("mode: physical; receive-only; CAN transmission: unavailable");
    println!(
        "source: {:?}; retained facts: {}; history exhausted: {}",
        page.source(),
        page.facts().len(),
        page.history_exhausted()
    );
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

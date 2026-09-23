#![forbid(unsafe_code)]

//! Argument parsing and text rendering for Cansim's local demonstration CLI.

use std::fmt::Write;

use cansim_application::{
    MotorDemoRawFrameForm, MotorDemoReport, MotorDemoStatus, MotorDemoTraceKind,
};

/// Stable help text for the intentionally small local CLI surface.
pub const HELP_TEXT: &str = "Cansim local demo commands:\n  demo motor-v1 [--trace]  Run the deterministic virtual motor tracer\n";

/// One validated Cansim CLI action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliCommand {
    /// Show the local CLI help text.
    Help,
    /// Run the built-in virtual motor fixture, optionally with raw trace rows.
    DemoMotorV1 {
        /// Whether all observed frame rows should be rendered after the summary.
        include_trace: bool,
    },
}

/// Failure to parse the intentionally small CLI command grammar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliParseError {
    /// The first argument was not a supported top-level command.
    UnknownCommand {
        /// The rejected argument.
        value: String,
    },
    /// The `demo` command was missing its fixture name.
    MissingDemoName,
    /// The requested named demo does not exist.
    UnknownDemoName {
        /// The rejected fixture name.
        value: String,
    },
    /// The demo received an unsupported option or extra argument.
    UnknownDemoOption {
        /// The rejected option or argument.
        value: String,
    },
}

impl std::fmt::Display for CliParseError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownCommand { value } => write!(formatter, "unknown Cansim command: {value}"),
            Self::MissingDemoName => write!(formatter, "the demo command requires a demo name"),
            Self::UnknownDemoName { value } => write!(formatter, "unknown Cansim demo: {value}"),
            Self::UnknownDemoOption { value } => {
                write!(formatter, "unsupported option for demo motor-v1: {value}")
            }
        }
    }
}

impl std::error::Error for CliParseError {}

/// Parses supported command arguments excluding the executable name.
pub fn parse_arguments(arguments: &[String]) -> Result<CliCommand, CliParseError> {
    let Some(first) = arguments.first() else {
        return Ok(CliCommand::Help);
    };
    if matches!(first.as_str(), "--help" | "-h" | "help") && arguments.len() == 1 {
        return Ok(CliCommand::Help);
    }
    if first != "demo" {
        return Err(CliParseError::UnknownCommand {
            value: first.clone(),
        });
    }
    let Some(demo_name) = arguments.get(1) else {
        return Err(CliParseError::MissingDemoName);
    };
    if demo_name != "motor-v1" {
        return Err(CliParseError::UnknownDemoName {
            value: demo_name.clone(),
        });
    }

    match arguments.get(2..) {
        Some([]) => Ok(CliCommand::DemoMotorV1 {
            include_trace: false,
        }),
        Some([option]) if option == "--trace" => Ok(CliCommand::DemoMotorV1 {
            include_trace: true,
        }),
        Some([option, ..]) => Err(CliParseError::UnknownDemoOption {
            value: option.clone(),
        }),
        None => unreachable!("the demo name was already present"),
    }
}

/// Renders a concise deterministic summary, optionally followed by raw rows.
#[must_use]
pub fn render_motor_demo(report: &MotorDemoReport, include_trace: bool) -> String {
    let mut output = String::new();
    writeln!(output, "Cansim virtual motor-v1 demo").expect("writing to a String cannot fail");
    writeln!(output, "mode: virtual; hardware: not used").expect("writing to a String cannot fail");
    writeln!(
        output,
        "time: {} virtual",
        format_seconds(report.duration_nanos())
    )
    .expect("writing to a String cannot fail");
    writeln!(output, "script: enabled forward at 100 percent")
        .expect("writing to a String cannot fail");

    let state = report.final_state();
    writeln!(
        output,
        "motor: position={} ticks; direction={:?}; moving={}",
        state.position_ticks(),
        state.direction(),
        state.moving(),
    )
    .expect("writing to a String cannot fail");

    let command_count = report
        .trace_rows()
        .iter()
        .filter(|row| matches!(row.kind(), MotorDemoTraceKind::Command(_)))
        .count();
    let status_rows: Vec<_> = report
        .trace_rows()
        .iter()
        .filter_map(|row| match row.kind() {
            MotorDemoTraceKind::Status(status) => Some(status),
            MotorDemoTraceKind::Command(_) => None,
        })
        .collect();
    writeln!(
        output,
        "trace: {} frame observations; Classic CAN={command_count}; CAN FD={}",
        report.trace_rows().len(),
        status_rows.len(),
    )
    .expect("writing to a String cannot fail");
    if let Some(latest_status) = status_rows.last() {
        write_latest_status(&mut output, latest_status);
    }

    if include_trace {
        writeln!(output).expect("writing to a String cannot fail");
        writeln!(output, "raw trace rows:").expect("writing to a String cannot fail");
        writeln!(output, "time          id     form             payload")
            .expect("writing to a String cannot fail");
        for row in report.trace_rows() {
            writeln!(
                output,
                "{:<13} 0x{:03x}  {:<15} {}",
                format_milliseconds(row.at_nanos()),
                row.identifier(),
                frame_form_label(row.raw_form()),
                format_payload(row.raw_payload()),
            )
            .expect("writing to a String cannot fail");
        }
    }

    output
}

fn write_latest_status(output: &mut String, status: &MotorDemoStatus) {
    writeln!(
        output,
        "latest status: position={} ticks; speed={} percent; counter={}",
        status.position_ticks(),
        status.speed_percent(),
        status.rolling_counter(),
    )
    .expect("writing to a String cannot fail");
}

const fn frame_form_label(form: MotorDemoRawFrameForm) -> &'static str {
    match form {
        MotorDemoRawFrameForm::ClassicCanData => "Classic CAN",
        MotorDemoRawFrameForm::CanFdData => "CAN FD (16B)",
    }
}

fn format_seconds(nanoseconds: u64) -> String {
    let whole_seconds = nanoseconds / 1_000_000_000;
    let fractional_milliseconds = (nanoseconds / 1_000_000) % 1_000;
    format!("{whole_seconds}.{fractional_milliseconds:03} s")
}

fn format_milliseconds(nanoseconds: u64) -> String {
    let whole_milliseconds = nanoseconds / 1_000_000;
    let fractional_microseconds = (nanoseconds / 1_000) % 1_000;
    format!("{whole_milliseconds}.{fractional_microseconds:03} ms")
}

fn format_payload(payload: &[u8]) -> String {
    let mut output = String::from("[");
    for (index, byte) in payload.iter().enumerate() {
        if index > 0 {
            output.push(' ');
        }
        write!(output, "{byte:02x}").expect("writing to a String cannot fail");
    }
    output.push(']');
    output
}

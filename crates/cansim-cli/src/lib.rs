#![forbid(unsafe_code)]

//! Argument parsing and text rendering for Cansim's local demonstration CLI.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use cansim_application::{
    LocalRecordingAnalysisPage, MotorDemoPreset, MotorDemoRawFrameForm, MotorDemoReport,
    MotorDemoStatus, MotorDemoTraceKind, PhysicalCanReceiveIntent, PhysicalRecordingAnalysis,
    PhysicalRecordingAnalysisError, PhysicalRecordingAnalysisPage, PhysicalStreamRecordingAnalysis,
};

/// Stable help text for the intentionally small local CLI surface.
pub const HELP_TEXT: &str = "Cansim local commands:\n  workspace validate --input PATH\n    Validate an inert virtual motor workspace without starting a run\n  workspace run --input PATH --action NAME --duration-ms 1..60000\n    Execute one finite virtual motor action; no hardware access or runtime Python\n  run configured-measurement --input PATH --operations PATH\n    Execute a bounded virtual configured-node measurement; emit JSON with exact input SHA-256 and virtual clock units\n  devices serial\n    List unverified OS serial candidates; never opens a port or probes firmware\n  demo motor-v1 [--preset forward|forward-stop-reverse] [--trace] [--html PATH]\n    Run a deterministic virtual motor tracer\n  demo recording-v1 --output PATH\n    Create and verify a private virtual Classic-CAN + CAN-FD recording\n  inspect recording-v1 --input PATH [--limit 1..256]\n    Read one bounded page of an existing private virtual recording\n  inspect physical-snapshot-v1 --input PATH [--limit 1..256]\n    Inspect a private physical snapshot offline; never opens serial\n  inspect physical-stream-v1 --input PATH [--limit 1..256]\n    Inspect a private incremental physical recording or verified unclean prefix offline\n  inspect physical-stream-v1 --input PATH --summary-json\n    Emit one private v1 diagnostic JSON summary; no raw page, --limit, serial or TX\n  receive gateway-h1 --port PATH --adapter ID --channel ID --duration-ms 1..60000 [--snapshot PATH | --record PATH] [--recording-id ID]\n    Capability-only receive on the named port; snapshot/record require recording-id and are mutually exclusive\n    Snapshot: export after intake, at most 256 facts; record: incremental file-sync, at most 4096 facts, low-rate only\n";

pub mod configured_measurement;
mod device_listing;
mod html;
mod motor_workspace;
mod physical_summary_json;
pub use motor_workspace::{read_motor_workspace, render_motor_workspace};

pub use device_listing::render_device_inventory;
pub use html::render_motor_demo_html;
pub use physical_summary_json::render_physical_stream_summary_json;

/// Explicit identity and new directory for a bounded post-receive export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewaySnapshotOptions {
    pub output: PathBuf,
    pub recording_id: u64,
}

/// One validated Cansim CLI action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliCommand {
    /// Validate an inert local definition without starting a run or opening hardware.
    ValidateMotorWorkspace { input: PathBuf },
    /// Run one named virtual action on a fresh finite scenario.
    RunMotorWorkspace {
        input: PathBuf,
        action: String,
        duration_ms: u64,
    },
    /// Execute configured nodes on a fresh virtual measurement.
    RunConfiguredMeasurement { input: PathBuf, operations: PathBuf },
    /// Show the local CLI help text.
    Help,
    /// Enumerate unverified serial candidates; never open or probe a port.
    ListSerialDevices,
    /// Run the built-in virtual motor fixture, optionally with raw trace rows.
    DemoMotorV1 {
        /// Whether all observed frame rows should be rendered after the summary.
        include_trace: bool,
        /// Optional local path for a read-only visual HTML report.
        html_output: Option<PathBuf>,
        /// The fixed virtual input sequence to run.
        preset: MotorDemoPreset,
    },
    /// Create and verify one private virtual durable recording at a new path.
    DemoRecordingV1 { output: PathBuf },
    /// Render one bounded, read-only page from an existing local recording.
    InspectRecordingV1 { input: PathBuf, limit: usize },
    /// Inspect already saved physical facts without any serial operation.
    InspectPhysicalSnapshotV1 { input: PathBuf, limit: usize },
    /// Inspect an incremental artifact or verified unclean prefix offline.
    InspectPhysicalStreamV1 { input: PathBuf, limit: usize },
    /// Emit only the versioned offline diagnostic summary, never a raw page.
    InspectPhysicalStreamSummaryJson { input: PathBuf },
    /// Receive already-observed physical facts from one explicitly selected
    /// H1 ESP32 gateway port. This command has no CAN-transmit capability.
    ReceiveGatewayH1 {
        /// Exact OS serial-port path selected by the operator.
        port: String,
        /// Caller-selected adapter namespace label.
        adapter: u64,
        /// Caller-selected channel label within that adapter.
        channel: u16,
        /// Bounded host receive period.
        duration_ms: u64,
        /// Export only after receive ends; no durability during capture.
        snapshot: Option<GatewaySnapshotOptions>,
        /// Incremental low-rate recording, mutually exclusive with snapshot.
        recording: Option<GatewaySnapshotOptions>,
    },
}

/// Failure to parse the intentionally small CLI command grammar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliParseError {
    InvalidWorkspaceArguments,
    InvalidConfiguredMeasurementArguments,
    /// Only the explicit read-only `devices serial` grammar is implemented.
    InvalidDeviceListing {
        value: String,
    },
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
    /// The recording demo requires its new output directory.
    MissingRecordingOutputPath,
    /// The inspection command requires an existing recording path.
    MissingRecordingInputPath,
    /// The inspection page limit is outside its fixed safe range.
    InvalidRecordingInspectionLimit {
        value: String,
    },
    /// Summary JSON is not a paged raw-fact renderer.
    ConflictingInspectionOptions,
    /// The `--html` option was supplied without an output path.
    MissingHtmlOutputPath,
    /// The `--preset` option was supplied without a preset token.
    MissingMotorDemoPreset,
    /// The requested built-in motor preset does not exist.
    UnknownMotorDemoPreset {
        /// The rejected preset token.
        value: String,
    },
    /// An option that may occur only once was supplied more than once.
    DuplicateDemoOption {
        /// The duplicated option name.
        value: String,
    },
    /// The H1 receiver command requires one exact gateway name.
    UnknownReceiveName {
        value: String,
    },
    /// An H1 receiver option was missing or did not satisfy its bounded form.
    InvalidGatewayReceiveOption {
        value: String,
    },
}

impl std::fmt::Display for CliParseError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfiguredMeasurementArguments => write!(
                formatter,
                "expected run configured-measurement --input PATH --operations PATH; no extra/duplicate options"
            ),
            Self::InvalidWorkspaceArguments => write!(
                formatter,
                "expected workspace validate --input PATH, or workspace run --input PATH --action NAME --duration-ms 1..60000; virtual only, no extra/duplicate options"
            ),
            Self::InvalidDeviceListing { value } => write!(
                formatter,
                "expected devices serial with no options, got {value:?}"
            ),
            Self::UnknownCommand { value } => write!(formatter, "unknown Cansim command: {value}"),
            Self::MissingDemoName => write!(formatter, "the demo command requires a demo name"),
            Self::UnknownDemoName { value } => write!(formatter, "unknown Cansim demo: {value}"),
            Self::UnknownDemoOption { value } => {
                write!(formatter, "unsupported command option: {value}")
            }
            Self::MissingRecordingOutputPath => {
                write!(formatter, "the recording-v1 demo requires --output PATH")
            }
            Self::MissingRecordingInputPath => {
                write!(formatter, "recording inspection requires --input PATH")
            }
            Self::InvalidRecordingInspectionLimit { value } => write!(
                formatter,
                "recording inspection limit must be 1 through 256, got {value}"
            ),
            Self::ConflictingInspectionOptions => write!(
                formatter,
                "--summary-json cannot be combined with --limit; use text inspection for a raw page"
            ),
            Self::MissingHtmlOutputPath => {
                write!(formatter, "the --html option requires an output path")
            }
            Self::MissingMotorDemoPreset => {
                write!(formatter, "the --preset option requires a preset name")
            }
            Self::UnknownMotorDemoPreset { value } => write!(
                formatter,
                "unknown motor-v1 preset: {value} (expected forward or forward-stop-reverse)"
            ),
            Self::DuplicateDemoOption { value } => {
                write!(
                    formatter,
                    "command option may only be supplied once: {value}"
                )
            }
            Self::UnknownReceiveName { value } => {
                write!(formatter, "unknown Cansim receive source: {value}")
            }
            Self::InvalidGatewayReceiveOption { value } => write!(
                formatter,
                "invalid gateway-h1 receive option: {value}; expected --port PATH --adapter ID --channel ID --duration-ms 1..60000, with --snapshot PATH or --record PATH paired with --recording-id ID"
            ),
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
    if first == "run" {
        if arguments.get(1).map(String::as_str) != Some("configured-measurement")
            || arguments.len() != 6
        {
            return Err(CliParseError::InvalidConfiguredMeasurementArguments);
        }
        let mut input = None;
        let mut operations = None;
        for pair in arguments[2..].chunks_exact(2) {
            if pair[1].trim().is_empty() || pair[1].starts_with("--") {
                return Err(CliParseError::InvalidConfiguredMeasurementArguments);
            }
            match pair[0].as_str() {
                "--input" if input.is_none() => input = Some(PathBuf::from(&pair[1])),
                "--operations" if operations.is_none() => {
                    operations = Some(PathBuf::from(&pair[1]))
                }
                _ => return Err(CliParseError::InvalidConfiguredMeasurementArguments),
            }
        }
        return match (input, operations) {
            (Some(input), Some(operations)) => {
                Ok(CliCommand::RunConfiguredMeasurement { input, operations })
            }
            _ => Err(CliParseError::InvalidConfiguredMeasurementArguments),
        };
    }
    if first == "workspace" {
        return motor_workspace::parse_workspace_arguments(arguments);
    }
    if first == "devices" {
        return if arguments.len() == 2 && arguments[1] == "serial" {
            Ok(CliCommand::ListSerialDevices)
        } else {
            Err(CliParseError::InvalidDeviceListing {
                value: arguments.join(" "),
            })
        };
    }
    if first == "inspect" {
        return parse_recording_inspection(arguments);
    }
    if first == "receive" {
        return parse_gateway_receive(arguments);
    }
    if first != "demo" {
        return Err(CliParseError::UnknownCommand {
            value: first.clone(),
        });
    }
    let Some(demo_name) = arguments.get(1) else {
        return Err(CliParseError::MissingDemoName);
    };
    if demo_name == "recording-v1" {
        return parse_recording_demo(arguments);
    }
    if demo_name != "motor-v1" {
        return Err(CliParseError::UnknownDemoName {
            value: demo_name.clone(),
        });
    }

    let mut include_trace = false;
    let mut html_output = None;
    let mut preset = MotorDemoPreset::Forward;
    let mut has_preset = false;
    let mut index = 2;
    while let Some(option) = arguments.get(index) {
        match option.as_str() {
            "--trace" => {
                if include_trace {
                    return Err(CliParseError::DuplicateDemoOption {
                        value: option.clone(),
                    });
                }
                include_trace = true;
                index += 1;
            }
            "--html" => {
                if html_output.is_some() {
                    return Err(CliParseError::DuplicateDemoOption {
                        value: option.clone(),
                    });
                }
                let Some(path) = arguments.get(index + 1) else {
                    return Err(CliParseError::MissingHtmlOutputPath);
                };
                html_output = Some(PathBuf::from(path));
                index += 2;
            }
            "--preset" => {
                if has_preset {
                    return Err(CliParseError::DuplicateDemoOption {
                        value: option.clone(),
                    });
                }
                let Some(value) = arguments.get(index + 1) else {
                    return Err(CliParseError::MissingMotorDemoPreset);
                };
                preset = MotorDemoPreset::from_token(value).ok_or_else(|| {
                    CliParseError::UnknownMotorDemoPreset {
                        value: value.clone(),
                    }
                })?;
                has_preset = true;
                index += 2;
            }
            _ => {
                return Err(CliParseError::UnknownDemoOption {
                    value: option.clone(),
                });
            }
        }
    }

    Ok(CliCommand::DemoMotorV1 {
        include_trace,
        html_output,
        preset,
    })
}

fn parse_gateway_receive(arguments: &[String]) -> Result<CliCommand, CliParseError> {
    if arguments.get(1).map(String::as_str) != Some("gateway-h1") {
        return Err(CliParseError::UnknownReceiveName {
            value: arguments.get(1).cloned().unwrap_or_default(),
        });
    }
    let mut port = None;
    let mut adapter = None;
    let mut channel = None;
    let mut duration_ms = None;
    let mut snapshot_path = None;
    let mut record_path = None;
    let mut recording_id = None;
    let mut index = 2;
    while let Some(option) = arguments.get(index) {
        let Some(value) = arguments.get(index + 1) else {
            return Err(CliParseError::InvalidGatewayReceiveOption {
                value: option.clone(),
            });
        };
        if value.trim().is_empty() {
            return Err(CliParseError::InvalidGatewayReceiveOption {
                value: option.clone(),
            });
        }
        match option.as_str() {
            "--port" if port.is_none() => port = Some(value.clone()),
            "--adapter" if adapter.is_none() => {
                adapter = Some(value.parse::<u64>().map_err(|_| {
                    CliParseError::InvalidGatewayReceiveOption {
                        value: option.clone(),
                    }
                })?);
            }
            "--channel" if channel.is_none() => {
                channel = Some(value.parse::<u16>().map_err(|_| {
                    CliParseError::InvalidGatewayReceiveOption {
                        value: option.clone(),
                    }
                })?);
            }
            "--duration-ms" if duration_ms.is_none() => {
                duration_ms = Some(
                    value
                        .parse::<u64>()
                        .ok()
                        .filter(|duration| (1..=60_000).contains(duration))
                        .ok_or_else(|| CliParseError::InvalidGatewayReceiveOption {
                            value: option.clone(),
                        })?,
                );
            }
            "--snapshot" if snapshot_path.is_none() => snapshot_path = Some(PathBuf::from(value)),
            "--record" if record_path.is_none() => record_path = Some(PathBuf::from(value)),
            "--recording-id" if recording_id.is_none() => {
                recording_id = Some(value.parse::<u64>().ok().filter(|id| *id > 0).ok_or_else(
                    || CliParseError::InvalidGatewayReceiveOption {
                        value: option.clone(),
                    },
                )?)
            }
            _ => {
                return Err(CliParseError::InvalidGatewayReceiveOption {
                    value: option.clone(),
                });
            }
        }
        index += 2;
    }
    let (Some(port), Some(adapter), Some(channel), Some(duration_ms)) =
        (port, adapter, channel, duration_ms)
    else {
        return Err(CliParseError::InvalidGatewayReceiveOption {
            value: "missing required option".into(),
        });
    };
    let (snapshot, recording) = match (snapshot_path, record_path, recording_id) {
        (None, None, None) => (None, None),
        (Some(output), None, Some(recording_id)) => (
            Some(GatewaySnapshotOptions {
                output,
                recording_id,
            }),
            None,
        ),
        (None, Some(output), Some(recording_id)) => (
            None,
            Some(GatewaySnapshotOptions {
                output,
                recording_id,
            }),
        ),
        _ => {
            return Err(CliParseError::InvalidGatewayReceiveOption {
                value: "choose either --snapshot or --record and supply --recording-id together"
                    .into(),
            });
        }
    };
    Ok(CliCommand::ReceiveGatewayH1 {
        port,
        adapter,
        channel,
        duration_ms,
        snapshot,
        recording,
    })
}

fn parse_recording_inspection(arguments: &[String]) -> Result<CliCommand, CliParseError> {
    let physical = arguments.get(1).map(String::as_str) == Some("physical-snapshot-v1");
    let stream = arguments.get(1).map(String::as_str) == Some("physical-stream-v1");
    if !physical && !stream && arguments.get(1).map(String::as_str) != Some("recording-v1") {
        return Err(CliParseError::UnknownDemoName {
            value: arguments.get(1).cloned().unwrap_or_default(),
        });
    }
    let mut input = None;
    let mut limit = 32_usize;
    let mut has_limit = false;
    let mut summary_json = false;
    let mut index = 2;
    while let Some(option) = arguments.get(index) {
        match option.as_str() {
            "--input" => {
                if input.is_some() {
                    return Err(CliParseError::DuplicateDemoOption {
                        value: option.clone(),
                    });
                }
                let Some(path) = arguments.get(index + 1) else {
                    return Err(CliParseError::MissingRecordingInputPath);
                };
                if path.trim().is_empty() || path.starts_with("--") {
                    return Err(CliParseError::MissingRecordingInputPath);
                }
                input = Some(PathBuf::from(path));
                index += 2;
            }
            "--limit" => {
                if has_limit {
                    return Err(CliParseError::DuplicateDemoOption {
                        value: option.clone(),
                    });
                }
                has_limit = true;
                let Some(value) = arguments.get(index + 1) else {
                    return Err(CliParseError::InvalidRecordingInspectionLimit {
                        value: "missing".into(),
                    });
                };
                limit = value
                    .parse()
                    .ok()
                    .filter(|value: &usize| (1..=256).contains(value))
                    .ok_or_else(|| CliParseError::InvalidRecordingInspectionLimit {
                        value: value.clone(),
                    })?;
                index += 2;
            }
            "--summary-json" if stream => {
                if summary_json {
                    return Err(CliParseError::DuplicateDemoOption {
                        value: option.clone(),
                    });
                }
                summary_json = true;
                index += 1;
            }
            _ => {
                return Err(CliParseError::UnknownDemoOption {
                    value: option.clone(),
                });
            }
        }
    }
    let input = input.ok_or(CliParseError::MissingRecordingInputPath)?;
    if summary_json && has_limit {
        return Err(CliParseError::ConflictingInspectionOptions);
    }
    Ok(if summary_json {
        CliCommand::InspectPhysicalStreamSummaryJson { input }
    } else if physical {
        CliCommand::InspectPhysicalSnapshotV1 { input, limit }
    } else if stream {
        CliCommand::InspectPhysicalStreamV1 { input, limit }
    } else {
        CliCommand::InspectRecordingV1 { input, limit }
    })
}

fn parse_recording_demo(arguments: &[String]) -> Result<CliCommand, CliParseError> {
    if arguments.len() != 4 || arguments.get(2).map(String::as_str) != Some("--output") {
        return Err(CliParseError::MissingRecordingOutputPath);
    }
    Ok(CliCommand::DemoRecordingV1 {
        output: PathBuf::from(&arguments[3]),
    })
}

/// Writes the self-contained, read-only visual workbench snapshot to a local path.
///
/// Its embedded script filters already-rendered virtual evidence only; it makes
/// no network call or physical-bus action.
/// Parent directories are created when the requested path has a non-empty
/// parent component.
pub fn write_motor_demo_html(path: &Path, report: &MotorDemoReport) -> std::io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, render_motor_demo_html(report))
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
    writeln!(output, "script: {}", report.preset().description())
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

/// Renders typed historical facts already decoded by the application service.
#[must_use]
pub fn render_recording_inspection(page: &LocalRecordingAnalysisPage) -> String {
    let mut output = String::new();
    writeln!(output, "Cansim local recording inspection").expect("String write");
    writeln!(output, "mode: read-only; hardware: not used").expect("String write");
    writeln!(output, "recording id: {}", page.recording_id().value()).expect("String write");
    writeln!(output, "disposition: {:?}", page.disposition()).expect("String write");
    writeln!(
        output,
        "facts returned: {}; has more: {}",
        page.facts().len(),
        page.has_more()
    )
    .expect("String write");
    for fact in page.facts() {
        writeln!(
            output,
            "#{:>6} {:>12} ns {:?}",
            fact.sequence().value(),
            fact.at().as_nanos(),
            fact.payload()
        )
        .expect("String write");
    }
    output
}

/// Formats application-owned immutable physical evidence without reopening a
/// device. Host and device clocks remain in the typed facts, never conflated.
#[must_use]
pub fn render_physical_recording_inspection(page: &PhysicalRecordingAnalysisPage) -> String {
    let mut output = String::new();
    writeln!(output, "Cansim private physical snapshot inspection").expect("String write");
    writeln!(
        output,
        "mode: read-only; serial: not opened; CAN transmission: unavailable"
    )
    .expect("String write");
    writeln!(output, "source: {:?}", page.source()).expect("String write");
    writeln!(
        output,
        "artifact disposition: {:?}; not proof of complete bus capture",
        page.disposition()
    )
    .expect("String write");
    writeln!(
        output,
        "source retention exhausted: {}",
        page.source_history_exhausted()
    )
    .expect("String write");
    writeln!(
        output,
        "facts returned: {}; has more: {}",
        page.facts().len(),
        page.has_more()
    )
    .expect("String write");
    for fact in page.facts() {
        writeln!(
            output,
            "#{} {:?}",
            fact.append_sequence().value(),
            fact.event()
        )
        .expect("String write");
    }
    output
}

/// Presents historical fixture values from the application's exact decoder.
/// Loss/exhaustion invalidation is owned by analysis, not reconstructed here
/// from the last visible row (which might contain an extended-ID near miss).
#[must_use]
pub fn render_physical_recording_summary(analysis: &PhysicalRecordingAnalysis) -> String {
    let mut output = format!(
        "recording id: {}\n",
        analysis.recovery().recording_id().value()
    );
    match analysis.current_values() {
        Some(values) => writeln!(
            output,
            "historical fixture status: actual={} ticks; target={} ticks",
            values.actual_position_ticks(),
            values.target_position_ticks()
        )
        .expect("String write"),
        None => writeln!(
            output,
            "historical fixture status: unavailable (no exact continuity-valid status)"
        )
        .expect("String write"),
    }
    writeln!(
        output,
        "position meaning: ECU simulated plant; not measured shaft position; not live freshness"
    )
    .expect("String write");
    output
}

/// Renders application-owned stream evidence; retention completeness is unknown,
/// not borrowed from the in-memory projection's exhaustion flag.
pub fn render_physical_stream_inspection(
    analysis: &PhysicalStreamRecordingAnalysis,
    limit: usize,
) -> Result<String, PhysicalRecordingAnalysisError> {
    let page = analysis.page(None, limit)?;
    let diagnostics = analysis.diagnostics();
    let capabilities = diagnostics.counts.capability_reports;
    let frames = diagnostics.counts.can_frames;
    let mut output = format!(
        "Cansim private physical stream inspection\nmode: read-only; serial: not opened; CAN transmission: unavailable\nrecording id: {}\nsource: {:?}\nartifact disposition: {:?}; not proof of complete bus capture\nsource retention: unknown (not stored in this container)\ncapability reports: {capabilities}; observed CAN frames: {frames}\nfacts returned: {}; has more: {}\n",
        analysis.context().recording_id.value(),
        analysis.context().source,
        analysis.disposition(),
        page.facts().len(),
        page.has_more()
    );
    if capabilities == 0 || frames == 0 {
        output.push_str("receive warning: capability or CAN frame evidence is absent; artifact completion is not working-CAN proof\n");
    }
    writeln!(output,
        "frame forms: Classic data={}; Classic remote={}; CAN FD={}\nTX evidence: accepted={}; terminal={} (controller results, not ECU application acknowledgement)\ndiagnostic concerns: {}; shown: {}; omitted: {}\nfirmware build identity: {}\nfull authority audit: {}",
        diagnostics.counts.classic_data_frames, diagnostics.counts.classic_remote_frames,
        diagnostics.counts.can_fd_frames, diagnostics.counts.tx_accepted,
        diagnostics.counts.tx_terminal, diagnostics.total_concerns,
        diagnostics.concerns.len(), diagnostics.omitted_concerns,
        diagnostics.firmware_build_identity().unwrap_or("unavailable"),
        if diagnostics.authority_audit_available() { "available" } else { "unavailable" },
    ).expect("String write");
    if let Some(capability) = diagnostics.latest_capability {
        writeln!(
            output,
            "last historical capability: raw #{}; {:?}",
            capability.raw_fact.value(),
            capability.report
        )
        .expect("String write");
    } else {
        output.push_str("last historical capability: unavailable\n");
    }
    // An assessment compares the known fixture's desired receive profile only.
    // It never claims the artifact is a live connection or grants H2 authority.
    let intent = PhysicalCanReceiveIntent::motor_target_v1(
        diagnostics.source.adapter(),
        diagnostics.source.channel(),
    );
    writeln!(output, "desired fixture receive profile: {}; {} bit/s\nhistorical receive assessment: {:?}; not live readiness or TX authority",
        intent.frame_family_label(), intent.nominal_bitrate_bps(), intent.assess(diagnostics.tail_capability)).expect("String write");
    output.push_str("loss quantities count event-stream facts, not CAN frames; raw concern references use recording-local append order\n");
    for concern in &diagnostics.concerns {
        writeln!(
            output,
            "concern raw #{}: {:?}",
            concern.raw_fact.value(),
            concern.kind
        )
        .expect("String write");
    }
    match analysis.current_values() {
        Some(values) => writeln!(output, "historical fixture status: actual={} ticks; target={} ticks", values.actual_position_ticks(), values.target_position_ticks()).expect("String write"),
        None => output.push_str("historical fixture status: unavailable (no exact continuity-valid status or unclean tail)\n"),
    }
    output.push_str(
        "position meaning: ECU simulated plant; not measured shaft position; not live freshness\n",
    );
    for fact in page.facts() {
        writeln!(
            output,
            "#{} {:?}",
            fact.append_sequence().value(),
            fact.event()
        )
        .expect("String write");
    }
    Ok(output)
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

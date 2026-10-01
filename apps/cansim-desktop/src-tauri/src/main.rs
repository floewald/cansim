#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use cansim_application::{
    CanJournalPayload, DevelopmentRecordingInspectionId, DevelopmentRecordingInspectionStarted,
    DevelopmentRecordingInspectionWorkspace, LocalRecordingAnalysisPage, LocalRecordingDisposition,
    MotorDbcSignalCatalogEntry, MotorDbcTraceDecode, MotorDbcTraceObservation, MotorDbcTracePage,
    MotorDemoPreset, MotorDemoSessionId, MotorDemoSessionStarted, MotorDemoSessionSummary,
    MotorDemoWorkspace, MotorV1TraceDecode, PhysicalMotorBenchReport, PhysicalSessionInspection,
    RecordedCanJournalFact, SignalValidationWarning, StructuralRejection,
    create_physical_motor_bench_fixture,
};
use cansim_core::AdapterId;
use cansim_esp32_serial::{Esp32GatewaySerial, open_explicit};
use cansim_physical::{
    GatewayRequestId, HostReceiptTimeUs, PhysicalChannelId, PhysicalGatewayEvent,
};
use serde::Serialize;
use tauri::State;

const TRACE_PAGE_SIZE: usize = 4;
const RECORDING_FACT_PAGE_SIZE: usize = 16;
const PHYSICAL_BENCH_FIXTURE_PREFIX: &str = "cansim-desktop-physical-motor-bench";
const LIVE_PHYSICAL_HISTORY_CAPACITY: usize = 8_192;

/// Tauri owns synchronization only; the application workspace owns sessions,
/// their bounded continuation state, and virtual simulation truth.
struct DesktopState {
    motor_workspace: Mutex<MotorDemoWorkspace>,
    recording_workspace: Mutex<DevelopmentRecordingInspectionWorkspace>,
    physical_fixture_sequence: Mutex<u64>,
    live_gateway: Mutex<Option<LiveGatewayReceiver>>,
}

/// Outer desktop adapter state for one operator-selected, receive-only port.
/// Cansim's application layer owns the typed evidence history; this type owns
/// only byte I/O and a monotonic host receipt clock.
struct LiveGatewayReceiver {
    serial: Esp32GatewaySerial<Box<dyn serialport::SerialPort>>,
    inspection: PhysicalSessionInspection,
    started: Instant,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopMotorReport {
    session_id: String,
    preset: &'static str,
    description: &'static str,
    duration_nanos: String,
    final_state: DesktopMotorState,
    trace_page: DesktopTracePage,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopMotorState {
    position_ticks: u16,
    moving: bool,
    direction: String,
    at_min_end_stop: bool,
    at_max_end_stop: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopTracePage {
    rows: Vec<DesktopTraceRow>,
    has_more: bool,
    definition_revision: &'static str,
    signal_catalog: Vec<DesktopSignalCatalogEntry>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopTraceRow {
    sequence: String,
    at_nanos: String,
    identifier: String,
    identifier_format: &'static str,
    form: String,
    payload: Vec<u8>,
    has_payload: bool,
    fixture_decoded: String,
    definition_decode: DesktopDefinitionDecode,
    capture_point: String,
    provenance: String,
    caused_by_tx: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopSignalCatalogEntry {
    definition_revision: &'static str,
    message_name: String,
    signal_name: String,
    unit: String,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum DesktopDefinitionDecode {
    NoMatchingMessage,
    StructuralRejection {
        message_name: String,
        reason: String,
    },
    Decoded {
        message_name: String,
        samples: Vec<DesktopSignalSample>,
    },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopSignalSample {
    definition_revision: &'static str,
    message_name: String,
    signal_name: String,
    raw_value: String,
    enum_label: Option<String>,
    unit: String,
    warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopRecordingReport {
    inspection_id: String,
    page: DesktopRecordingPage,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopRecordingPage {
    recording_id: String,
    disposition: DesktopRecordingDisposition,
    facts: Vec<DesktopRecordingFact>,
    has_more: bool,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum DesktopRecordingDisposition {
    Finalized {
        final_sequence: String,
        fact_count: String,
    },
    UncleanVerifiedPrefix {
        verified_through: Option<String>,
        fact_count: String,
    },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopRecordingFact {
    sequence: String,
    at_nanos: String,
    fact_type: &'static str,
    detail: String,
    health: bool,
    frame: Option<DesktopRecordedFrame>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopRecordedFrame {
    identifier: String,
    identifier_format: &'static str,
    form: String,
    payload: Vec<u8>,
    has_payload: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopPhysicalMotorBenchReport {
    source_label: &'static str,
    adapter: String,
    channel: String,
    nominal_bitrate: u32,
    finalized: bool,
    source_history_exhausted: bool,
    facts: Vec<DesktopPhysicalMotorBenchFact>,
    samples: Vec<DesktopPhysicalMotorBenchSample>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopPhysicalMotorBenchFact {
    append_sequence: String,
    device_time_us: Option<String>,
    kind: &'static str,
    detail: String,
    frame: Option<DesktopRecordedFrame>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopPhysicalMotorBenchSample {
    raw_sequence: String,
    segment: String,
    device_time_us: String,
    actual_position_ticks: u16,
    target_position_ticks: u16,
}

/// Presentation DTO for a bounded receive-only ESP32 gateway trace.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopLiveGatewayReport {
    source_label: &'static str,
    adapter: String,
    channel: String,
    history_exhausted: bool,
    facts: Vec<DesktopPhysicalMotorBenchFact>,
    samples: Vec<DesktopPhysicalMotorBenchSample>,
}

#[tauri::command]
fn run_motor_preset(
    state: State<'_, DesktopState>,
    preset: String,
) -> Result<DesktopMotorReport, String> {
    let preset = motor_preset_for_token(&preset)?;
    let mut workspace = state
        .motor_workspace
        .lock()
        .map_err(|_| "virtual motor workspace lock was poisoned".to_owned())?;
    let started = workspace.start(preset).map_err(|error| error.to_string())?;
    let trace_page = workspace
        .next_dbc_trace_page(started.session_id(), TRACE_PAGE_SIZE)
        .map_err(|error| error.to_string())?;
    Ok(desktop_report_for(started, trace_page))
}

/// Loads the next bounded page for one specific virtual session.
///
/// The opaque session ID prevents a page request from accidentally continuing a
/// different preset after rapid UI actions. This accepts no CAN frame, adapter,
/// endpoint, or bus argument.
#[tauri::command]
fn load_next_trace_page(
    state: State<'_, DesktopState>,
    session_id: String,
) -> Result<DesktopTracePage, String> {
    let session_id = session_id_for_token(&session_id)?;
    let mut workspace = state
        .motor_workspace
        .lock()
        .map_err(|_| "virtual motor workspace lock was poisoned".to_owned())?;
    let page = workspace
        .next_dbc_trace_page(session_id, TRACE_PAGE_SIZE)
        .map_err(|error| error.to_string())?;
    Ok(desktop_trace_page(page))
}

/// Opens exactly the host-injected development fixture. This command has no
/// path, cursor, frame, bus, adapter, or transmission parameter.
#[tauri::command]
fn open_development_recording_fixture(
    state: State<'_, DesktopState>,
) -> Result<DesktopRecordingReport, String> {
    let mut workspace = state
        .recording_workspace
        .lock()
        .map_err(|_| "development recording workspace lock was poisoned".to_owned())?;
    let started = workspace
        .open_fixture(RECORDING_FACT_PAGE_SIZE)
        .map_err(|error| error.to_string())?;
    Ok(desktop_recording_report(started))
}

/// Continues a bounded historical page through an application-owned opaque
/// inspection ID. The UI never supplies a local-reader cursor or a path.
#[tauri::command]
fn load_next_recording_fact_page(
    state: State<'_, DesktopState>,
    inspection_id: String,
) -> Result<DesktopRecordingPage, String> {
    let inspection_id = recording_inspection_id_for_token(&inspection_id)?;
    let mut workspace = state
        .recording_workspace
        .lock()
        .map_err(|_| "development recording workspace lock was poisoned".to_owned())?;
    let page = workspace
        .next_page(inspection_id, RECORDING_FACT_PAGE_SIZE)
        .map_err(|error| error.to_string())?;
    Ok(desktop_recording_page(&page))
}

/// Creates and reopens exactly one host-generated fake snapshot. It accepts no
/// port, adapter, frame, arm, or transmission input; H1.4 owns that boundary.
#[tauri::command]
fn open_development_physical_motor_bench(
    state: State<'_, DesktopState>,
) -> Result<DesktopPhysicalMotorBenchReport, String> {
    let mut sequence = state
        .physical_fixture_sequence
        .lock()
        .map_err(|_| "physical motor bench fixture sequence lock was poisoned".to_owned())?;
    *sequence = sequence
        .checked_add(1)
        .ok_or_else(|| "physical motor bench fixture sequence exhausted".to_owned())?;
    let directory = std::env::temp_dir().join(format!(
        "{PHYSICAL_BENCH_FIXTURE_PREFIX}-{}-{}",
        std::process::id(),
        *sequence
    ));
    let fixture =
        create_physical_motor_bench_fixture(directory).map_err(|error| error.to_string())?;
    Ok(desktop_physical_motor_bench_report(fixture.report()))
}

/// Opens exactly one operator-named serial port and sends only the H1
/// capability request. It never enumerates ports or transmits onto CAN.
#[tauri::command]
fn start_live_h1_gateway_receive(
    state: State<'_, DesktopState>,
    port: String,
    adapter: String,
    channel: String,
) -> Result<DesktopLiveGatewayReport, String> {
    let adapter = adapter
        .parse::<u64>()
        .map(AdapterId::new)
        .map_err(|_| "adapter must be an unsigned integer".to_owned())?;
    let channel = channel
        .parse::<u16>()
        .map(PhysicalChannelId::new)
        .map_err(|_| "channel must be an unsigned 16-bit integer".to_owned())?;
    if port.is_empty() {
        return Err("select one explicit serial port path".to_owned());
    }
    let mut receiver = state
        .live_gateway
        .lock()
        .map_err(|_| "live gateway state lock was poisoned".to_owned())?;
    if receiver.is_some() {
        return Err("a live gateway receive session is already open; stop it first".to_owned());
    }
    let mut serial = open_explicit(&port, adapter, channel, Duration::from_millis(50))
        .map_err(|error| error.to_string())?;
    serial
        .begin_capabilities(GatewayRequestId::new(1))
        .map_err(|error| error.to_string())?;
    let inspection = PhysicalSessionInspection::live_esp32_gateway(
        adapter,
        channel,
        LIVE_PHYSICAL_HISTORY_CAPACITY,
    )
    .map_err(|error| error.to_string())?;
    let report = desktop_live_gateway_report(&inspection)?;
    *receiver = Some(LiveGatewayReceiver {
        serial,
        inspection,
        started: Instant::now(),
    });
    Ok(report)
}

/// Reads one bounded serial chunk from the established receive-only session.
#[tauri::command]
fn poll_live_h1_gateway_receive(
    state: State<'_, DesktopState>,
) -> Result<DesktopLiveGatewayReport, String> {
    let mut receiver = state
        .live_gateway
        .lock()
        .map_err(|_| "live gateway state lock was poisoned".to_owned())?;
    let receiver = receiver
        .as_mut()
        .ok_or_else(|| "no live gateway receive session is open".to_owned())?;
    let received_at = HostReceiptTimeUs::new(
        u64::try_from(receiver.started.elapsed().as_micros()).unwrap_or(u64::MAX),
    );
    for event in receiver
        .serial
        .read_once(received_at)
        .map_err(|error| error.to_string())?
    {
        receiver
            .inspection
            .ingest(event)
            .map_err(|error| error.to_string())?;
    }
    desktop_live_gateway_report(&receiver.inspection)
}

/// Drops the local serial handle. This has no gateway/CAN command side effect.
#[tauri::command]
fn stop_live_h1_gateway_receive(state: State<'_, DesktopState>) -> Result<(), String> {
    let mut receiver = state
        .live_gateway
        .lock()
        .map_err(|_| "live gateway state lock was poisoned".to_owned())?;
    *receiver = None;
    Ok(())
}

fn motor_preset_for_token(token: &str) -> Result<MotorDemoPreset, String> {
    MotorDemoPreset::from_token(token).ok_or_else(|| {
        format!("unknown motor preset {token:?}; expected forward or forward-stop-reverse")
    })
}

fn session_id_for_token(token: &str) -> Result<MotorDemoSessionId, String> {
    let value = token
        .parse::<u64>()
        .map_err(|_| "invalid virtual motor session ID".to_owned())?;
    // Only IDs previously returned by the application can exist in its
    // workspace. This conversion preserves a decimal UI token without granting
    // a caller any capability beyond read-only continuation.
    MotorDemoWorkspace::session_id_from_token(value)
        .ok_or_else(|| "invalid virtual motor session ID".to_owned())
}

fn recording_inspection_id_for_token(
    token: &str,
) -> Result<DevelopmentRecordingInspectionId, String> {
    let value = token
        .parse::<u64>()
        .map_err(|_| "invalid development recording inspection ID".to_owned())?;
    DevelopmentRecordingInspectionWorkspace::inspection_id_from_token(value)
        .ok_or_else(|| "invalid development recording inspection ID".to_owned())
}

fn desktop_report_for(
    started: MotorDemoSessionStarted,
    page: MotorDbcTracePage,
) -> DesktopMotorReport {
    let summary = started.summary();
    DesktopMotorReport {
        session_id: started.session_id().value().to_string(),
        preset: summary.preset().token(),
        description: summary.preset().description(),
        duration_nanos: summary.duration_nanos().to_string(),
        final_state: desktop_motor_state(summary),
        trace_page: desktop_trace_page(page),
    }
}

fn desktop_motor_state(summary: MotorDemoSessionSummary) -> DesktopMotorState {
    let state = summary.final_state();
    DesktopMotorState {
        position_ticks: state.position_ticks(),
        moving: state.moving(),
        direction: format!("{:?}", state.direction()),
        at_min_end_stop: state.at_min_end_stop(),
        at_max_end_stop: state.at_max_end_stop(),
    }
}

fn desktop_trace_page(page: MotorDbcTracePage) -> DesktopTracePage {
    DesktopTracePage {
        rows: page.observations().iter().map(desktop_trace_row).collect(),
        has_more: page.has_more(),
        definition_revision: page.definition_revision(),
        signal_catalog: page
            .signal_catalog()
            .iter()
            .map(desktop_signal_catalog_entry)
            .collect(),
    }
}

fn desktop_signal_catalog_entry(entry: &MotorDbcSignalCatalogEntry) -> DesktopSignalCatalogEntry {
    DesktopSignalCatalogEntry {
        definition_revision: entry.definition_revision(),
        message_name: entry.message_name().to_owned(),
        signal_name: entry.signal_name().to_owned(),
        unit: entry.unit().to_owned(),
    }
}

fn desktop_trace_row(observation: &MotorDbcTraceObservation) -> DesktopTraceRow {
    let source = observation.source();
    let frame = source.frame();
    let payload = frame.payload().map_or_else(Vec::new, ToOwned::to_owned);
    let fixture_decoded = match source.decode() {
        MotorV1TraceDecode::Command(command) => format!(
            "accepted motor command: enabled={}; direction={:?}; speed={} %",
            command.enabled(),
            command.direction(),
            command.speed_percent()
        ),
        MotorV1TraceDecode::RejectedCommand(error) => format!("rejected motor command: {error:?}"),
        MotorV1TraceDecode::Status(status) => format!(
            "motor status: position={}; moving={}; direction={:?}; speed={} %; counter={}",
            status.position_ticks(),
            status.moving(),
            status.direction(),
            status.speed_percent(),
            status.rolling_counter()
        ),
        MotorV1TraceDecode::RejectedStatus(error) => format!("rejected motor status: {error:?}"),
        MotorV1TraceDecode::Other => "no motor-v1 interpretation".to_owned(),
    };

    DesktopTraceRow {
        sequence: source.sequence().value().to_string(),
        at_nanos: source.at().as_nanos().to_string(),
        identifier: format!("0x{:03x}", frame.identifier().raw()),
        identifier_format: if frame.identifier().is_standard() {
            "standard (11-bit)"
        } else {
            "extended (29-bit)"
        },
        form: format!("{:?}", frame.form()),
        has_payload: frame.payload().is_some(),
        payload,
        fixture_decoded,
        definition_decode: desktop_definition_decode(observation),
        capture_point: format!("{:?}", source.raw().capture_point()),
        provenance: format!("{:?}", source.raw().provenance()),
        caused_by_tx: source.raw().caused_by_tx().map(|tx| tx.value().to_string()),
    }
}

fn desktop_definition_decode(observation: &MotorDbcTraceObservation) -> DesktopDefinitionDecode {
    match observation.decode() {
        MotorDbcTraceDecode::NoMatchingMessage => DesktopDefinitionDecode::NoMatchingMessage,
        MotorDbcTraceDecode::StructuralRejection {
            message_name,
            reason,
        } => DesktopDefinitionDecode::StructuralRejection {
            message_name: message_name.clone(),
            reason: structural_rejection_text(reason),
        },
        MotorDbcTraceDecode::Decoded(message) => DesktopDefinitionDecode::Decoded {
            message_name: message.message_name().to_owned(),
            samples: message
                .samples()
                .iter()
                .map(|sample| DesktopSignalSample {
                    definition_revision: observation.definition_revision(),
                    message_name: message.message_name().to_owned(),
                    signal_name: sample.signal_name().to_owned(),
                    raw_value: sample.raw_value().to_string(),
                    enum_label: sample.enum_label().map(ToOwned::to_owned),
                    unit: sample.unit().to_owned(),
                    warnings: sample.warnings().iter().map(warning_text).collect(),
                })
                .collect(),
        },
    }
}

fn structural_rejection_text(reason: &StructuralRejection) -> String {
    match reason {
        StructuralRejection::WrongFrameForm { actual } => {
            format!("requires Classic CAN data, observed {actual:?}")
        }
        StructuralRejection::WrongPayloadLength { expected, actual } => {
            format!("requires DLC {expected}, observed payload length {actual}")
        }
    }
}

fn warning_text(warning: &SignalValidationWarning) -> String {
    match warning {
        SignalValidationWarning::OutsideDeclaredRange {
            signal_name,
            raw_value,
            minimum,
            maximum,
        } => format!(
            "{signal_name} raw value {raw_value} is outside declared range {minimum}..={maximum}"
        ),
    }
}

fn desktop_recording_report(
    started: DevelopmentRecordingInspectionStarted,
) -> DesktopRecordingReport {
    DesktopRecordingReport {
        inspection_id: started.inspection_id().value().to_string(),
        page: desktop_recording_page(started.page()),
    }
}

fn desktop_recording_page(page: &LocalRecordingAnalysisPage) -> DesktopRecordingPage {
    DesktopRecordingPage {
        recording_id: page.recording_id().value().to_string(),
        disposition: desktop_recording_disposition(page.disposition()),
        facts: page.facts().iter().map(desktop_recording_fact).collect(),
        has_more: page.has_more(),
    }
}

fn desktop_recording_disposition(
    disposition: LocalRecordingDisposition,
) -> DesktopRecordingDisposition {
    match disposition {
        LocalRecordingDisposition::Finalized {
            final_sequence,
            fact_count,
        } => DesktopRecordingDisposition::Finalized {
            final_sequence: final_sequence.to_string(),
            fact_count: fact_count.to_string(),
        },
        LocalRecordingDisposition::RecoverableUncleanPrefix {
            verified_through,
            fact_count,
        } => DesktopRecordingDisposition::UncleanVerifiedPrefix {
            verified_through: verified_through.map(|sequence| sequence.to_string()),
            fact_count: fact_count.to_string(),
        },
    }
}

fn desktop_recording_fact(fact: &RecordedCanJournalFact) -> DesktopRecordingFact {
    let (fact_type, detail, health, frame) = match fact.payload() {
        CanJournalPayload::RecordingStarted(value) => (
            "Recording started",
            format!("recording ID {}", value.recording_id().value()),
            true,
            None,
        ),
        CanJournalPayload::RecordingBackpressureChanged(value) => (
            "Recorder backpressure",
            if value.is_backpressured() {
                "entered virtual recorder backpressure".to_owned()
            } else {
                "left virtual recorder backpressure".to_owned()
            },
            true,
            None,
        ),
        CanJournalPayload::RecordingWriteFailed(value) => (
            "Recorder write failure",
            format!("writer reported {:?}", value.failure()),
            true,
            None,
        ),
        CanJournalPayload::RecordingPersistenceGap(value) => (
            "Recorder persistence gap",
            format!(
                "confirmed omitted canonical facts #{} through #{}",
                value.first_missing().value(),
                value.last_missing().value()
            ),
            true,
            None,
        ),
        CanJournalPayload::TransmitIntent(value) => (
            "Transmit intent",
            format!(
                "tx #{} requested at endpoint {:?} by {:?}",
                value.tx_id().value(),
                value.endpoint(),
                value.origin()
            ),
            false,
            Some(desktop_recorded_frame(value.frame())),
        ),
        CanJournalPayload::TransmitAccepted(value) => (
            "Transmit accepted",
            format!(
                "tx #{} admitted at endpoint {:?}",
                value.tx_id().value(),
                value.endpoint()
            ),
            false,
            None,
        ),
        CanJournalPayload::TransmitRejected(value) => (
            "Transmit rejected",
            format!(
                "tx #{} rejected at endpoint {:?}: {:?}",
                value.tx_id().value(),
                value.endpoint(),
                value.reason()
            ),
            false,
            None,
        ),
        CanJournalPayload::TransmitCompleted(value) => (
            "Transmit completed",
            format!(
                "tx #{} completed at endpoint {:?}: {:?}",
                value.tx_id().value(),
                value.endpoint(),
                value.evidence()
            ),
            false,
            None,
        ),
        CanJournalPayload::FrameObserved(value) => (
            "CAN frame observed",
            format!(
                "capture={:?}; provenance={:?}; caused by tx {}",
                value.capture_point(),
                value.provenance(),
                value.caused_by_tx().map_or_else(
                    || "none reported".to_owned(),
                    |tx| format!("#{}", tx.value())
                )
            ),
            false,
            Some(desktop_recorded_frame(value.frame())),
        ),
    };
    DesktopRecordingFact {
        sequence: fact.sequence().value().to_string(),
        at_nanos: fact.at().as_nanos().to_string(),
        fact_type,
        detail,
        health,
        frame,
    }
}

fn desktop_recorded_frame(frame: &cansim_application::CanFrame) -> DesktopRecordedFrame {
    DesktopRecordedFrame {
        identifier: format!("0x{:x}", frame.identifier().raw()),
        identifier_format: if frame.identifier().is_standard() {
            "standard (11-bit)"
        } else {
            "extended (29-bit)"
        },
        form: format!("{:?}", frame.form()),
        payload: frame.payload().map_or_else(Vec::new, ToOwned::to_owned),
        has_payload: frame.payload().is_some(),
    }
}

fn desktop_physical_motor_bench_report(
    report: PhysicalMotorBenchReport,
) -> DesktopPhysicalMotorBenchReport {
    DesktopPhysicalMotorBenchReport {
        source_label: report.source_label(),
        adapter: report.adapter().to_string(),
        channel: report.channel().to_string(),
        nominal_bitrate: report.nominal_bitrate(),
        finalized: report.finalized(),
        source_history_exhausted: report.source_history_exhausted(),
        facts: report
            .facts()
            .iter()
            .map(|fact| DesktopPhysicalMotorBenchFact {
                append_sequence: fact.append_sequence().to_string(),
                device_time_us: fact.device_time_us().map(|value| value.to_string()),
                kind: fact.kind(),
                detail: fact.detail().to_owned(),
                frame: fact.frame().map(|frame| DesktopRecordedFrame {
                    identifier: format!("0x{:03x}", frame.identifier()),
                    identifier_format: if frame.standard_identifier() {
                        "standard (11-bit)"
                    } else {
                        "extended (29-bit)"
                    },
                    form: "ClassicData".to_owned(),
                    payload: frame.payload().to_vec(),
                    has_payload: true,
                }),
            })
            .collect(),
        samples: report
            .samples()
            .iter()
            .map(|sample| DesktopPhysicalMotorBenchSample {
                raw_sequence: sample.raw_sequence().to_string(),
                segment: sample.segment().to_string(),
                device_time_us: sample.device_time_us().to_string(),
                actual_position_ticks: sample.actual_position_ticks(),
                target_position_ticks: sample.target_position_ticks(),
            })
            .collect(),
    }
}

fn desktop_live_gateway_report(
    inspection: &PhysicalSessionInspection,
) -> Result<DesktopLiveGatewayReport, String> {
    let page = inspection
        .page(None, 256)
        .map_err(|error| error.to_string())?;
    Ok(DesktopLiveGatewayReport {
        source_label: "Live ESP32 gateway — receive-only; HIL not yet verified",
        adapter: page.source().adapter().value().to_string(),
        channel: page.source().channel().value().to_string(),
        history_exhausted: page.history_exhausted(),
        facts: page
            .facts()
            .iter()
            .map(|fact| desktop_live_gateway_fact(fact.append_sequence().value(), fact.event()))
            .collect(),
        samples: inspection
            .samples()
            .iter()
            .map(|sample| DesktopPhysicalMotorBenchSample {
                raw_sequence: sample.raw_event().value().to_string(),
                segment: sample.segment().to_string(),
                device_time_us: sample.device_timestamp().time().value().to_string(),
                actual_position_ticks: sample.actual_position_ticks(),
                target_position_ticks: sample.target_position_ticks(),
            })
            .collect(),
    })
}

fn desktop_live_gateway_fact(
    append_sequence: u64,
    event: &PhysicalGatewayEvent,
) -> DesktopPhysicalMotorBenchFact {
    let device_time_us = event
        .gateway_metadata()
        .map(|metadata| metadata.device_timestamp().time().value().to_string());
    let (kind, detail, frame) = match event {
        PhysicalGatewayEvent::CanFrameObserved(observed) => (
            "CAN frame observed",
            format!("capture={:?}", observed.capture_point()),
            Some(desktop_recorded_frame(observed.frame())),
        ),
        PhysicalGatewayEvent::Capabilities(capabilities) => (
            "Gateway capabilities",
            format!(
                "nominal bitrate={} bit/s; classic={}; fd={}",
                capabilities.nominal_bitrate(),
                capabilities.supports_classic_can(),
                capabilities.supports_can_fd()
            ),
            None,
        ),
        PhysicalGatewayEvent::DataLoss(loss) => ("Gateway data loss", format!("{loss:?}"), None),
        PhysicalGatewayEvent::HostDataLoss(loss) => ("Host data loss", format!("{loss:?}"), None),
        PhysicalGatewayEvent::HostGatewayDisconnected(disconnected) => (
            "Host gateway disconnected",
            format!("{disconnected:?}"),
            None,
        ),
        PhysicalGatewayEvent::HostProtocolFault(fault) => {
            ("Host protocol fault", format!("{fault:?}"), None)
        }
        PhysicalGatewayEvent::ProtocolFault(fault) => {
            ("Gateway protocol fault", format!("{fault:?}"), None)
        }
        PhysicalGatewayEvent::ControllerStateChanged(state) => {
            ("Controller state", format!("{state:?}"), None)
        }
        PhysicalGatewayEvent::Health(health) => ("Gateway health", format!("{health:?}"), None),
        PhysicalGatewayEvent::TxAccepted(_) | PhysicalGatewayEvent::TxTerminalResult(_) => {
            ("Unexpected TX evidence", format!("{event:?}"), None)
        }
        PhysicalGatewayEvent::HostTxTerminalResultUnknown(unknown) => {
            ("Host TX result unknown", format!("{unknown:?}"), None)
        }
    };
    DesktopPhysicalMotorBenchFact {
        append_sequence: append_sequence.to_string(),
        device_time_us,
        kind,
        detail,
        frame,
    }
}

fn main() {
    tauri::Builder::default()
        .manage(DesktopState {
            motor_workspace: Mutex::new(MotorDemoWorkspace::default()),
            recording_workspace: Mutex::new(DevelopmentRecordingInspectionWorkspace::new(
                development_recording_fixture_path(),
            )),
            physical_fixture_sequence: Mutex::new(0),
            live_gateway: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            run_motor_preset,
            load_next_trace_page,
            open_development_recording_fixture,
            load_next_recording_fact_page,
            open_development_physical_motor_bench,
            start_live_h1_gateway_receive,
            poll_live_h1_gateway_receive,
            stop_live_h1_gateway_receive
        ])
        .run(tauri::generate_context!())
        .expect("Cansim Tauri desktop tracer failed");
}

fn development_recording_fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../target/cansim/recording-v1-demo")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_gateway_dto_is_explicitly_receive_only_and_not_a_fake_fixture() {
        let inspection = PhysicalSessionInspection::live_esp32_gateway(
            AdapterId::new(9),
            PhysicalChannelId::new(2),
            8,
        )
        .unwrap();

        let dto = desktop_live_gateway_report(&inspection).unwrap();

        assert_eq!(
            dto.source_label,
            "Live ESP32 gateway — receive-only; HIL not yet verified"
        );
        assert_eq!(dto.adapter, "9");
        assert_eq!(dto.channel, "2");
        assert!(dto.facts.is_empty());
        assert!(dto.samples.is_empty());
    }

    #[test]
    fn interleaved_pages_remain_bound_to_the_session_that_started_them() {
        let mut workspace = MotorDemoWorkspace::default();
        let forward = workspace.start(MotorDemoPreset::Forward).unwrap();
        let reverse = workspace
            .start(MotorDemoPreset::ForwardStopReverse)
            .unwrap();

        let forward_page = workspace
            .next_dbc_trace_page(forward.session_id(), TRACE_PAGE_SIZE)
            .unwrap();
        let reverse_page = workspace
            .next_dbc_trace_page(reverse.session_id(), TRACE_PAGE_SIZE)
            .unwrap();

        assert_eq!(forward_page.observations().len(), TRACE_PAGE_SIZE);
        assert_eq!(reverse_page.observations().len(), TRACE_PAGE_SIZE);
        assert_ne!(forward.session_id(), reverse.session_id());
        assert_eq!(desktop_trace_page(forward_page).rows[0].sequence, "3");
        let forward_next = workspace
            .next_dbc_trace_page(forward.session_id(), TRACE_PAGE_SIZE)
            .unwrap();
        let reverse_next = workspace
            .next_dbc_trace_page(reverse.session_id(), TRACE_PAGE_SIZE)
            .unwrap();
        assert_eq!(
            forward_next.observations()[0]
                .source()
                .frame()
                .payload()
                .unwrap(),
            [40, 0, 3, 100, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            reverse_next.observations()[1]
                .source()
                .frame()
                .payload()
                .unwrap(),
            [0, 0, 0]
        );
        let stale_session = MotorDemoWorkspace::session_id_from_token(999).unwrap();
        assert!(
            workspace
                .next_trace_page(stale_session, TRACE_PAGE_SIZE)
                .is_err()
        );
    }

    #[test]
    fn token_parser_rejects_non_virtual_inputs() {
        assert!(motor_preset_for_token("physical-can").is_err());
        assert!(session_id_for_token("not-a-session").is_err());
        assert!(recording_inspection_id_for_token("not-an-inspection").is_err());
    }

    #[test]
    fn desktop_dto_keeps_dbc_sample_identity_and_warning_status() {
        let mut workspace = MotorDemoWorkspace::default();
        let started = workspace
            .start(MotorDemoPreset::ForwardStopReverse)
            .unwrap();
        let page = workspace
            .next_dbc_trace_page(started.session_id(), TRACE_PAGE_SIZE)
            .unwrap();

        let dto = desktop_trace_page(page);
        assert_eq!(dto.definition_revision, "cansim.motor-v1-command.dbc:v0");
        assert_eq!(dto.signal_catalog.len(), 3);
        let DesktopDefinitionDecode::Decoded { samples, .. } = &dto.rows[0].definition_decode
        else {
            panic!("the command row must retain imported DBC samples");
        };
        assert_eq!(samples[2].signal_name, "SpeedPercent");
        assert_eq!(samples[2].raw_value, "100");
        assert_eq!(samples[2].definition_revision, dto.definition_revision);
        assert!(samples[2].warnings.is_empty());
    }

    #[test]
    fn desktop_recording_dto_labels_private_virtual_facts_without_replay_controls() {
        let directory = unique_recording_directory();
        cansim_application::run_recording_demo(&directory).unwrap();
        let analysis = cansim_application::LocalRecordingAnalysis::open(directory.clone()).unwrap();
        let dto = desktop_recording_page(&analysis.page(None, RECORDING_FACT_PAGE_SIZE).unwrap());

        assert!(matches!(
            dto.disposition,
            DesktopRecordingDisposition::Finalized { .. }
        ));
        assert!(
            dto.facts
                .iter()
                .any(|fact| fact.health && fact.fact_type == "Recording started")
        );
        assert!(
            dto.facts
                .iter()
                .any(|fact| fact.fact_type == "CAN frame observed" && fact.frame.is_some())
        );
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn desktop_recording_dto_preserves_unclean_prefix_horizon_without_inventing_a_tail() {
        let disposition =
            desktop_recording_disposition(LocalRecordingDisposition::RecoverableUncleanPrefix {
                verified_through: Some(7),
                fact_count: 7,
            });

        assert!(matches!(
            disposition,
            DesktopRecordingDisposition::UncleanVerifiedPrefix {
                verified_through: Some(ref sequence),
                ref fact_count,
            } if sequence == "7" && fact_count == "7"
        ));
    }

    #[test]
    fn desktop_physical_bench_dto_keeps_fake_source_loss_and_raw_chart_link() {
        let directory = unique_physical_fixture_directory();
        let fixture = create_physical_motor_bench_fixture(&directory).unwrap();
        let dto = desktop_physical_motor_bench_report(fixture.report());

        assert_eq!(dto.source_label, "Fake gateway test — not live hardware");
        assert_eq!(dto.nominal_bitrate, 500_000);
        assert!(dto.finalized);
        assert_eq!(dto.facts[2].kind, "Gateway data loss");
        assert_eq!(dto.samples[1].raw_sequence, "4");
        std::fs::remove_dir_all(directory).unwrap();
    }

    fn unique_recording_directory() -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("cansim-desktop-recording-{nonce}"))
    }

    fn unique_physical_fixture_directory() -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("cansim-desktop-physical-fixture-{nonce}"))
    }
}

#![forbid(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod portable_project;

#[cfg(test)]
const PYTHON: &str = if cfg!(windows) { "python" } else { "python3" };

mod browser_preview;
#[cfg(test)]
#[path = "../build_provenance.rs"]
mod build_provenance;
mod capture_workspace;
mod configured_measurement;
mod configured_scenario;
mod connection_diagnostics;
mod device_inventory;
mod finite_recordings;
mod gateway_lease;
mod guarded_diagnostics;
mod guarded_recording;
mod guarded_v2;
mod h1_recordings;
mod hardware_setup;
mod hardware_setup_storage;
mod jira_ticket;
mod latest_messages;
mod local_ticket;
mod matrix_explorer;
mod physical_latest_messages;
mod recording_settings;
mod servo_workbench;
mod source_folder;
mod support_report;
mod trace_interchange;
mod virtual_can_lin;
mod virtual_fd_arxml;
mod virtual_motor_project;
mod virtual_motor_workspace;
mod workspace_panel;

use latest_messages::{DesktopLatestMessages, desktop_latest_messages};
use physical_latest_messages::{DesktopPhysicalLatestMessages, desktop_physical_latest_messages};

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use cansim_application::{
    CanJournalPayload, DevelopmentRecordingInspectionId, DevelopmentRecordingInspectionStarted,
    DevelopmentRecordingInspectionWorkspace, LivePhysicalFeed, LocalRecordingAnalysisPage,
    LocalRecordingDisposition, MotorDbcSignalCatalogEntry, MotorDbcTraceDecode,
    MotorDbcTraceObservation, MotorDbcTracePage, MotorDemoPreset, MotorDemoSessionId,
    MotorDemoSessionStarted, MotorDemoSessionSummary, MotorDemoWorkspace, MotorV1TraceDecode,
    PhysicalMotorBenchReport, PhysicalMotorH2AuditKind, PhysicalMotorH2ControlState,
    PhysicalMotorH2DiagnosticConcern, PhysicalMotorH2DiagnosticSummary,
    PhysicalMotorH2EcuEffectEvidence, PhysicalMotorH2Session, PhysicalSessionInspection,
    RecordedCanJournalFact, SignalValidationWarning, StagedMotorTarget, StructuralRejection,
    create_physical_motor_bench_fixture,
};
use cansim_core::AdapterId;
use cansim_esp32_serial::{
    Esp32GatewaySerial, Esp32H2GatewayInbound, Esp32H2GatewayReadBatch, Esp32H2GatewaySerial,
    open_explicit, open_h2_explicit,
};
use cansim_physical::{
    GatewayRequestId, HostReceiptTimeUs, PhysicalChannelId, PhysicalGatewayEvent,
};
use serde::Serialize;
use tauri::{Manager, State};

const TRACE_PAGE_SIZE: usize = 4;
const RECORDING_FACT_PAGE_SIZE: usize = 16;
const PHYSICAL_BENCH_FIXTURE_PREFIX: &str = "cansim-desktop-physical-motor-bench";
const LIVE_PHYSICAL_HISTORY_CAPACITY: usize = 8_192;
const H2_CAPABILITY_RETRY_INTERVAL: Duration = Duration::from_millis(750);

/// Tauri owns synchronization only; the application workspace owns sessions,
/// their bounded continuation state, and virtual simulation truth.
struct DesktopState {
    gateway_leases: gateway_lease::GatewayLeases,
    motor_workspace: Mutex<MotorDemoWorkspace>,
    recording_workspace: Mutex<DevelopmentRecordingInspectionWorkspace>,
    physical_fixture_sequence: Mutex<u64>,
    live_gateway: Mutex<Option<LiveGatewayReceiver>>,
    live_h2_gateway: Mutex<Option<LiveH2Gateway>>,
}

/// Outer desktop adapter state for one operator-selected, receive-only port.
/// Cansim's application layer owns the typed evidence history; this type owns
/// only byte I/O and a monotonic host receipt clock.
struct LiveGatewayReceiver {
    serial: Esp32GatewaySerial<Box<dyn serialport::SerialPort>>,
    inspection: PhysicalSessionInspection,
    display_feed: LivePhysicalFeed,
    started: Instant,
    // Fields close serial before releasing shared app-instance ownership.
    _gateway_lease: gateway_lease::GatewayLease,
}

/// Desktop-owned byte I/O for one H2 session. The application-owned H2 session
/// remains the sole owner of command policy, request ordering, and evidence.
struct LiveH2Gateway {
    serial: Esp32H2GatewaySerial<Box<dyn serialport::SerialPort>>,
    session: PhysicalMotorH2Session,
    started: Instant,
    capability_request_id: GatewayRequestId,
    last_capability_request: Instant,
    observation_failed: bool,
    _gateway_lease: gateway_lease::GatewayLease,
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
    latest_messages: DesktopLatestMessages,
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
    fixture_position_ticks: Option<u16>,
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
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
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
    latest_messages: DesktopPhysicalLatestMessages,
    facts: Vec<DesktopPhysicalMotorBenchFact>,
    samples: Vec<DesktopPhysicalMotorBenchSample>,
}

/// Presentation DTO for one explicitly selected guarded H2 gateway session.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopLiveH2GatewayReport {
    source_label: &'static str,
    adapter: String,
    channel: String,
    history_exhausted: bool,
    control_state: DesktopH2ControlState,
    diagnostic: DesktopH2DiagnosticSummary,
    audit: Vec<DesktopH2AuditFact>,
    facts: Vec<DesktopPhysicalMotorBenchFact>,
    samples: Vec<DesktopPhysicalMotorBenchSample>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopH2DiagnosticSummary {
    capability: Option<DesktopH2CapabilitySummary>,
    current_status: Option<DesktopH2StatusEvidence>,
    ecu_effect: &'static str,
    detail: String,
    concerns: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopH2StatusEvidence {
    raw_history_sequence: String,
    actual_position_ticks: u16,
    target_position_ticks: u16,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopH2CapabilitySummary {
    nominal_bitrate: u32,
    supports_classic_can: bool,
    supports_can_fd: bool,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum DesktopH2ControlState {
    Disarmed,
    ArmPending {
        request_id: String,
    },
    Armed {
        expires_at_us: String,
    },
    MovePending {
        request_id: String,
        target_ticks: u16,
    },
    AwaitingControllerResult {
        tx_id: String,
    },
    CommandSettled,
    DisarmPending {
        request_id: String,
    },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopH2AuditFact {
    append_sequence: String,
    device_time_us: String,
    kind: &'static str,
    detail: String,
    physical_history_sequence: Option<String>,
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
    let latest = workspace
        .latest_messages(started.session_id(), 128)
        .map_err(|error| error.to_string())?;
    Ok(desktop_report_for(started, trace_page, latest))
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
    let gateway_lease = state.gateway_leases.claim("H1 receive")?;
    let mut receiver = state
        .live_gateway
        .lock()
        .map_err(|_| "live gateway state lock was poisoned".to_owned())?;
    if receiver.is_some() {
        return Err("a live gateway receive session is already open; stop it first".to_owned());
    }
    let h2 = state
        .live_h2_gateway
        .lock()
        .map_err(|_| "live H2 gateway state lock was poisoned".to_owned())?;
    if h2.is_some() {
        return Err("stop the guarded H2 session before opening receive-only H1".to_owned());
    }
    let inspection = PhysicalSessionInspection::live_esp32_gateway(
        adapter,
        channel,
        LIVE_PHYSICAL_HISTORY_CAPACITY,
    )
    .map_err(|error| error.to_string())?;
    let display_feed = LivePhysicalFeed::new(inspection.source(), LIVE_PHYSICAL_HISTORY_CAPACITY)
        .map_err(|error| error.to_string())?;
    let report = desktop_live_gateway_report(&inspection, &display_feed)?;
    let mut serial = open_explicit(&port, adapter, channel, Duration::from_millis(50))
        .map_err(|error| error.to_string())?;
    serial
        .begin_capabilities(GatewayRequestId::new(1))
        .map_err(|error| error.to_string())?;
    *receiver = Some(LiveGatewayReceiver {
        serial,
        inspection,
        display_feed,
        started: Instant::now(),
        _gateway_lease: gateway_lease,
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
    let events = receiver
        .serial
        .read_once(received_at)
        .map_err(|error| error.to_string())?;
    ingest_live_h1_events(&mut receiver.inspection, &mut receiver.display_feed, events)?;
    desktop_live_gateway_report(&receiver.inspection, &receiver.display_feed)
}

/// The existing reader publishes only accepted evidence. Display references
/// mirror finite inspection append order; the cache is not a second recorder.
fn ingest_live_h1_events(
    inspection: &mut PhysicalSessionInspection,
    display_feed: &mut LivePhysicalFeed,
    events: impl IntoIterator<Item = PhysicalGatewayEvent>,
) -> Result<(), String> {
    if inspection.source()
        != display_feed
            .page(None, 1)
            .map_err(|error| error.to_string())?
            .source
    {
        return Err("physical display source does not match receive inspection".to_owned());
    }
    for event in events {
        let accepted = inspection
            .ingest(event.clone())
            .map_err(|error| error.to_string())?;
        let reference = display_feed
            .publish(event)
            .map_err(|error| error.to_string())?;
        if reference.sequence() != accepted {
            return Err("physical display reference does not match accepted evidence".to_owned());
        }
    }
    Ok(())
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

/// Opens one explicit serial port for the separately flashed guarded H2 profile
/// and sends only its receive-side capability request. It neither arms nor
/// queues CAN transmission.
#[tauri::command]
fn start_live_h2_gateway(
    state: State<'_, DesktopState>,
    port: String,
    adapter: String,
    channel: String,
) -> Result<DesktopLiveH2GatewayReport, String> {
    let (adapter, channel) = selected_gateway_scope(&port, &adapter, &channel)?;
    let gateway_lease = state.gateway_leases.claim("H2 guarded control")?;
    let h1 = state
        .live_gateway
        .lock()
        .map_err(|_| "live gateway state lock was poisoned".to_owned())?;
    if h1.is_some() {
        return Err("stop the receive-only H1 session before opening H2".to_owned());
    }
    let mut h2 = state
        .live_h2_gateway
        .lock()
        .map_err(|_| "live H2 gateway state lock was poisoned".to_owned())?;
    if h2.is_some() {
        return Err("a live H2 gateway session is already open; stop it first".to_owned());
    }
    let mut serial = open_h2_explicit(&port, adapter, channel, Duration::from_millis(50))
        .map_err(|error| error.to_string())?;
    let capability_request_id = GatewayRequestId::new(1);
    serial
        .begin_capabilities(capability_request_id)
        .map_err(|error| error.to_string())?;
    let session = PhysicalMotorH2Session::live_esp32_gateway(
        adapter,
        channel,
        LIVE_PHYSICAL_HISTORY_CAPACITY,
        LIVE_PHYSICAL_HISTORY_CAPACITY,
    )
    .map_err(|error| error.to_string())?;
    let report = desktop_live_h2_gateway_report(&session)?;
    *h2 = Some(LiveH2Gateway {
        serial,
        session,
        started: Instant::now(),
        capability_request_id,
        last_capability_request: Instant::now(),
        observation_failed: false,
        _gateway_lease: gateway_lease,
    });
    Ok(report)
}

/// Polls one established H2 stream. Raw observations and typed control results
/// are mapped through the application session before any presentation report.
#[tauri::command]
fn poll_live_h2_gateway(
    state: State<'_, DesktopState>,
) -> Result<DesktopLiveH2GatewayReport, String> {
    let mut h2 = state
        .live_h2_gateway
        .lock()
        .map_err(|_| "live H2 gateway state lock was poisoned".to_owned())?;
    let h2 = h2
        .as_mut()
        .ok_or_else(|| "no live H2 gateway session is open".to_owned())?;
    let received_at = host_received_at(h2.started);
    let batch = h2.serial.read_once(received_at).map_err(|error| {
        h2.observation_failed = true;
        error.to_string()
    })?;
    ingest_h2_read_batch(&mut h2.session, batch, &mut h2.observation_failed)?;
    if h2_capability_retry_due(&h2.session, h2.last_capability_request.elapsed()) {
        h2.serial
            .retry_capabilities(h2.capability_request_id)
            .map_err(|error| error.to_string())?;
        h2.last_capability_request = Instant::now();
    }
    desktop_live_h2_gateway_report(&h2.session)
}

fn ingest_h2_read_batch(
    session: &mut PhysicalMotorH2Session,
    batch: Esp32H2GatewayReadBatch,
    observation_failed: &mut bool,
) -> Result<(), String> {
    let mut first_error = None;
    for inbound in batch {
        let result = match inbound {
            Err(error) => Err(error.to_string()),
            Ok(Esp32H2GatewayInbound::Physical(event)) => session
                .ingest_gateway_event(event)
                .map(|_| ())
                .map_err(|error| error.to_string()),
            Ok(Esp32H2GatewayInbound::Control(response)) => session
                .ingest_control_response(response)
                .map(|_| ())
                .map_err(|error| error.to_string()),
        };
        if let Err(error) = result {
            *observation_failed = true;
            first_error.get_or_insert(error);
        }
    }
    // Bytes were consumed before application admission. Retain every admissible
    // item even after a failure, then notify the existing frontend fault latch.
    // A later successful poll can show retained facts but never re-enable TX.
    first_error.map_or(Ok(()), Err)
}

fn require_h2_observation_continuity(observation_failed: bool) -> Result<(), String> {
    if observation_failed {
        Err("H2 observation failure is latched; reconnect before Arm or Apply".to_owned())
    } else {
        Ok(())
    }
}

/// Some USB-UART boards reset when the host opens the serial device. Retrying
/// the correlated, read-side handshake after boot is safe; it cannot cross the
/// Arm/target boundary and stops as soon as any capability evidence is held.
fn h2_capability_retry_due(session: &PhysicalMotorH2Session, elapsed: Duration) -> bool {
    elapsed >= H2_CAPABILITY_RETRY_INTERVAL && !h2_has_capability_evidence(session)
}

fn h2_has_capability_evidence(session: &PhysicalMotorH2Session) -> bool {
    session
        .inspection()
        .page(None, LIVE_PHYSICAL_HISTORY_CAPACITY)
        .ok()
        .is_some_and(|page| {
            page.facts()
                .iter()
                .any(|fact| matches!(fact.event(), PhysicalGatewayEvent::Capabilities(_)))
        })
}

/// Dispatches the only supported physical authority request: explicit arm.
#[tauri::command]
fn arm_live_h2_gateway(
    state: State<'_, DesktopState>,
) -> Result<DesktopLiveH2GatewayReport, String> {
    let mut h2_guard = live_h2_gateway_mut(&state)?;
    let h2 = h2_guard
        .as_mut()
        .expect("live H2 gateway helper verified the option is present");
    require_h2_observation_continuity(h2.observation_failed)?;
    require_h2_capability_evidence(&h2.session)?;
    h2.session
        .request_arm(&mut h2.serial)
        .map_err(|error| format!("could not dispatch H2 arm: {error:?}"))?;
    desktop_live_h2_gateway_report(&h2.session)
}

/// Dispatches one validated `motor-target-v1` target, never a caller-composed
/// CAN identifier, DLC, or payload.
#[tauri::command]
fn apply_live_h2_target(
    state: State<'_, DesktopState>,
    target_ticks: u16,
) -> Result<DesktopLiveH2GatewayReport, String> {
    let target = StagedMotorTarget::move_to(target_ticks).map_err(|error| error.to_string())?;
    let mut h2_guard = live_h2_gateway_mut(&state)?;
    let h2 = h2_guard
        .as_mut()
        .expect("live H2 gateway helper verified the option is present");
    require_h2_observation_continuity(h2.observation_failed)?;
    h2.session
        .request_move_to(&mut h2.serial, target)
        .map_err(|error| format!("could not dispatch H2 target: {error:?}"))?;
    desktop_live_h2_gateway_report(&h2.session)
}

/// Dispatches explicit disarm only after a grant is armed or its one target has
/// a terminal result. It never silently cleans up another failed operation.
#[tauri::command]
fn disarm_live_h2_gateway(
    state: State<'_, DesktopState>,
) -> Result<DesktopLiveH2GatewayReport, String> {
    let mut h2_guard = live_h2_gateway_mut(&state)?;
    let h2 = h2_guard
        .as_mut()
        .expect("live H2 gateway helper verified the option is present");
    h2.session
        .request_disarm(&mut h2.serial)
        .map_err(|error| format!("could not dispatch H2 disarm: {error:?}"))?;
    desktop_live_h2_gateway_report(&h2.session)
}

/// Drops the local port only after gateway-confirmed disarm. A user who needs
/// to abandon a failed physical session must do so outside this normal demo
/// workflow and record the resulting unknown outcome later in H3.
#[tauri::command]
fn stop_live_h2_gateway(state: State<'_, DesktopState>) -> Result<(), String> {
    let mut h2 = state
        .live_h2_gateway
        .lock()
        .map_err(|_| "live H2 gateway state lock was poisoned".to_owned())?;
    let Some(session) = h2.as_ref() else {
        return Ok(());
    };
    if !matches!(
        session.session.control_state(),
        PhysicalMotorH2ControlState::Disarmed
    ) {
        return Err(
            "explicit gateway-confirmed disarm is required before disconnecting H2".to_owned(),
        );
    }
    *h2 = None;
    Ok(())
}

fn selected_gateway_scope(
    port: &str,
    adapter: &str,
    channel: &str,
) -> Result<(AdapterId, PhysicalChannelId), String> {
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
    Ok((adapter, channel))
}

fn host_received_at(started: Instant) -> HostReceiptTimeUs {
    HostReceiptTimeUs::new(u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX))
}

/// The desktop does not infer that a successful USB open means that a CAN
/// controller is ready. H2 must retain an in-scope, exact fixture capability
/// report before it sends even the Arm request.
fn require_h2_capability_evidence(session: &PhysicalMotorH2Session) -> Result<(), String> {
    let page = session
        .inspection()
        .page(None, 256)
        .map_err(|error| error.to_string())?;
    let Some(capabilities) = page.facts().iter().find_map(|fact| match fact.event() {
        PhysicalGatewayEvent::Capabilities(capabilities) => Some(capabilities),
        _ => None,
    }) else {
        return Err("wait for the H2 gateway capability report before arming".to_owned());
    };
    if capabilities.nominal_bitrate() != 500_000 || !capabilities.supports_classic_can() {
        return Err(
            "H2 requires a Classic-CAN 500,000 bit/s gateway capability report before arming"
                .to_owned(),
        );
    }
    Ok(())
}

fn live_h2_gateway_mut<'a>(
    state: &'a State<'_, DesktopState>,
) -> Result<std::sync::MutexGuard<'a, Option<LiveH2Gateway>>, String> {
    let h2 = state
        .live_h2_gateway
        .lock()
        .map_err(|_| "live H2 gateway state lock was poisoned".to_owned())?;
    if h2.is_none() {
        return Err("no live H2 gateway session is open".to_owned());
    }
    Ok(h2)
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
    latest: cansim_application::VirtualLatestMessageSnapshot,
) -> DesktopMotorReport {
    let summary = started.summary();
    DesktopMotorReport {
        session_id: started.session_id().value().to_string(),
        preset: summary.preset().token(),
        description: summary.preset().description(),
        duration_nanos: summary.duration_nanos().to_string(),
        final_state: desktop_motor_state(summary),
        trace_page: desktop_trace_page(page),
        latest_messages: desktop_latest_messages(latest),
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
        fixture_position_ticks: match source.decode() {
            MotorV1TraceDecode::Status(status) => Some(status.position_ticks()),
            _ => None,
        },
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
        StructuralRejection::WrongFrameForm { expected, actual } => {
            let expected = match expected {
                cansim_core::CanFrameForm::ClassicData => "Classic CAN data",
                cansim_core::CanFrameForm::ClassicRemote => "Classic CAN remote",
                cansim_core::CanFrameForm::FdData => "CAN FD data",
            };
            format!("requires {expected}, observed {actual:?}")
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
    display_feed: &LivePhysicalFeed,
) -> Result<DesktopLiveGatewayReport, String> {
    let page = inspection
        .page(None, 256)
        .map_err(|error| error.to_string())?;
    Ok(DesktopLiveGatewayReport {
        source_label: "Live ESP32 gateway — receive-only; HIL not yet verified",
        adapter: page.source().adapter().value().to_string(),
        channel: page.source().channel().value().to_string(),
        history_exhausted: page.history_exhausted(),
        latest_messages: desktop_physical_latest_messages(
            display_feed
                .latest_messages(128)
                .map_err(|error| error.to_string())?,
        ),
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

fn desktop_live_h2_gateway_report(
    session: &PhysicalMotorH2Session,
) -> Result<DesktopLiveH2GatewayReport, String> {
    let inspection = session.inspection();
    let page = inspection
        .page(None, 256)
        .map_err(|error| error.to_string())?;
    Ok(DesktopLiveH2GatewayReport {
        source_label: "Live ESP32 H2 gateway — guarded motor target; HIL not yet verified",
        adapter: page.source().adapter().value().to_string(),
        channel: page.source().channel().value().to_string(),
        history_exhausted: page.history_exhausted(),
        control_state: desktop_h2_control_state(session.control_state()),
        diagnostic: desktop_h2_diagnostic_summary(&session.diagnostic_summary()),
        audit: session.audit().iter().map(desktop_h2_audit_fact).collect(),
        facts: page
            .facts()
            .iter()
            .map(|fact| desktop_live_h2_gateway_fact(fact.append_sequence().value(), fact.event()))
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

fn desktop_h2_diagnostic_summary(
    summary: &PhysicalMotorH2DiagnosticSummary,
) -> DesktopH2DiagnosticSummary {
    let (ecu_effect, detail) = match summary.ecu_effect() {
        PhysicalMotorH2EcuEffectEvidence::NoControllerTerminal => (
            "No controller terminal evidence",
            "No controller terminal result has been retained yet.".to_owned(),
        ),
        PhysicalMotorH2EcuEffectEvidence::ControllerSuccessButNoLaterStatus { tx_id } => (
            "Controller complete; ECU effect unproven",
            format!(
                "Controller TX #{} succeeded, but no later exact motor status is retained.",
                tx_id.value()
            ),
        ),
        PhysicalMotorH2EcuEffectEvidence::ControllerSuccessWithLaterStatus { tx_id, status } => (
            "Later ECU status retained",
            format!(
                "Controller TX #{} succeeded; later status reports actual={} target={}.",
                tx_id.value(),
                status.actual_position_ticks(),
                status.target_position_ticks()
            ),
        ),
        PhysicalMotorH2EcuEffectEvidence::ControllerDidNotSucceed { tx_id, outcome } => (
            "Controller did not succeed",
            format!(
                "Controller TX #{} terminal outcome: {outcome:?}.",
                tx_id.value()
            ),
        ),
    };
    DesktopH2DiagnosticSummary {
        current_status: summary
            .current_status()
            .map(|status| DesktopH2StatusEvidence {
                raw_history_sequence: status.raw_history_sequence().value().to_string(),
                actual_position_ticks: status.actual_position_ticks(),
                target_position_ticks: status.target_position_ticks(),
            }),
        capability: summary
            .capability()
            .map(|capability| DesktopH2CapabilitySummary {
                nominal_bitrate: capability.nominal_bitrate(),
                supports_classic_can: capability.supports_classic_can(),
                supports_can_fd: capability.supports_can_fd(),
            }),
        ecu_effect,
        detail,
        concerns: summary
            .concerns()
            .iter()
            .map(desktop_h2_diagnostic_concern)
            .collect(),
    }
}

fn desktop_h2_diagnostic_concern(concern: &PhysicalMotorH2DiagnosticConcern) -> String {
    match concern {
        PhysicalMotorH2DiagnosticConcern::GatewayDataLoss {
            raw_history_sequence,
        } => format!(
            "gateway data loss at physical #{}",
            raw_history_sequence.value()
        ),
        PhysicalMotorH2DiagnosticConcern::HostDataLoss {
            raw_history_sequence,
        } => format!(
            "host data loss at physical #{}",
            raw_history_sequence.value()
        ),
        PhysicalMotorH2DiagnosticConcern::GatewayProtocolFault {
            raw_history_sequence,
        } => format!(
            "gateway protocol fault at physical #{}",
            raw_history_sequence.value()
        ),
        PhysicalMotorH2DiagnosticConcern::HostProtocolFault {
            raw_history_sequence,
        } => format!(
            "host protocol fault at physical #{}",
            raw_history_sequence.value()
        ),
        PhysicalMotorH2DiagnosticConcern::GatewayDisconnected {
            raw_history_sequence,
        } => format!(
            "gateway disconnected at physical #{}",
            raw_history_sequence.value()
        ),
        PhysicalMotorH2DiagnosticConcern::TerminalOutcomeUnknown {
            raw_history_sequence,
        } => format!(
            "controller terminal outcome unknown at physical #{}",
            raw_history_sequence.value()
        ),
    }
}

fn desktop_h2_control_state(state: PhysicalMotorH2ControlState) -> DesktopH2ControlState {
    match state {
        PhysicalMotorH2ControlState::Disarmed => DesktopH2ControlState::Disarmed,
        PhysicalMotorH2ControlState::ArmPending { request_id } => {
            DesktopH2ControlState::ArmPending {
                request_id: request_id.value().to_string(),
            }
        }
        PhysicalMotorH2ControlState::Armed { expires_at } => DesktopH2ControlState::Armed {
            expires_at_us: expires_at.value().to_string(),
        },
        PhysicalMotorH2ControlState::MovePending {
            request_id,
            target_ticks,
        } => DesktopH2ControlState::MovePending {
            request_id: request_id.value().to_string(),
            target_ticks,
        },
        PhysicalMotorH2ControlState::AwaitingControllerResult { tx_id } => {
            DesktopH2ControlState::AwaitingControllerResult {
                tx_id: tx_id.value().to_string(),
            }
        }
        PhysicalMotorH2ControlState::CommandSettled => DesktopH2ControlState::CommandSettled,
        PhysicalMotorH2ControlState::DisarmPending { request_id } => {
            DesktopH2ControlState::DisarmPending {
                request_id: request_id.value().to_string(),
            }
        }
    }
}

fn desktop_h2_audit_fact(
    fact: &cansim_application::PhysicalMotorH2AuditFact,
) -> DesktopH2AuditFact {
    let (kind, detail) = match fact.kind() {
        PhysicalMotorH2AuditKind::ArmGranted { expires_at } => (
            "Gateway arm granted",
            format!("expires at gateway time {} µs", expires_at.value()),
        ),
        PhysicalMotorH2AuditKind::ControllerAccepted { tx_id } => (
            "Controller accepted target",
            format!("controller TX #{} accepted", tx_id.value()),
        ),
        PhysicalMotorH2AuditKind::ControllerTerminal { tx_id, outcome } => (
            "Controller terminal result",
            format!("controller TX #{}: {outcome:?}", tx_id.value()),
        ),
        PhysicalMotorH2AuditKind::TargetRejected { reason } => {
            ("Gateway rejected target", format!("reason={reason:?}"))
        }
        PhysicalMotorH2AuditKind::Disarmed => ("Gateway disarmed", "grant invalidated".to_owned()),
    };
    DesktopH2AuditFact {
        append_sequence: fact.append_sequence().to_string(),
        device_time_us: fact
            .metadata()
            .device_timestamp()
            .time()
            .value()
            .to_string(),
        kind,
        detail,
        physical_history_sequence: fact
            .physical_history_sequence()
            .map(|sequence| sequence.value().to_string()),
    }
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

/// H2 shares the raw physical-event projection with the receive-only panel,
/// except that accepted/terminal TX evidence is the expected result of its
/// deliberately restricted lifecycle rather than a protocol anomaly.
fn desktop_live_h2_gateway_fact(
    append_sequence: u64,
    event: &PhysicalGatewayEvent,
) -> DesktopPhysicalMotorBenchFact {
    let mut fact = desktop_live_gateway_fact(append_sequence, event);
    match event {
        PhysicalGatewayEvent::TxAccepted(accepted) => {
            fact.kind = "Controller target accepted";
            fact.detail = format!("controller TX #{} accepted", accepted.tx_id().value());
        }
        PhysicalGatewayEvent::TxTerminalResult(result) => {
            fact.kind = "Controller terminal result";
            fact.detail = format!(
                "controller TX #{}: {:?}",
                result.tx_id().value(),
                result.outcome()
            );
        }
        _ => {}
    }
    fact
}

// Release kits keep editable examples alongside the Windows executable.
// Only a development build with no kit directory can use the source checkout.
// An incomplete or inaccessible kit must report its own error.
fn windows_kit_examples(executable: &std::path::Path) -> Option<PathBuf> {
    if !executable.extension()?.eq_ignore_ascii_case("exe") {
        return None;
    }
    let examples = executable.parent()?.join("Examples");
    if cfg!(debug_assertions) && matches!(examples.try_exists(), Ok(false)) {
        return None;
    }
    Some(examples)
}

fn main() {
    if std::env::args()
        .skip(1)
        .any(|argument| argument == "--export-browser-preview")
    {
        if std::env::args().len() != 2 {
            eprintln!("--export-browser-preview accepts no additional arguments");
            std::process::exit(1);
        }
        match browser_preview::export() {
            Ok(path) => println!("Read-only browser preview snapshots: {}", path.display()),
            Err(error) => {
                eprintln!("Preview export failed: {error}");
                std::process::exit(1);
            }
        }
        return;
    }
    let gateway_leases = gateway_lease::GatewayLeases::default();
    let capture_leases = gateway_leases.clone();
    tauri::Builder::default()
        .manage(configured_measurement::NativeConfiguredMeasurement::default())
        .setup(move |app| {
            let root = app.path().app_data_dir()?.join("capture-recordings");
            app.manage(capture_workspace::NativeCaptureWorkspace::new(
                capture_leases.registry(),
                root,
            )?);
            Ok(())
        })
        .manage(recording_settings::RecordingSettingsIo::default())
        .manage(finite_recordings::NativeFiniteRecordings::default())
        .manage(h1_recordings::NativeH1Recordings::default())
        .manage(guarded_v2::NativeGuardedV2::default())
        .manage(hardware_setup::NativeCanSetup::default())
        .manage(hardware_setup_storage::CanSetupStorageIo::default())
        .manage(virtual_motor_workspace::NativeVirtualMotorWorkspace::default())
        .manage(virtual_motor_workspace::NativeGraphics::default())
        .manage(virtual_motor_workspace::NativeVirtualAiAccess::default())
        .manage(DesktopState {
            gateway_leases,
            motor_workspace: Mutex::new(MotorDemoWorkspace::default()),
            recording_workspace: Mutex::new(DevelopmentRecordingInspectionWorkspace::new(
                development_recording_fixture_path(),
            )),
            physical_fixture_sequence: Mutex::new(0),
            live_gateway: Mutex::new(None),
            live_h2_gateway: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            portable_project::preview_portable_project,
            portable_project::release_portable_project,
            source_folder::inspect_workbench_source_folder,
            source_folder::reveal_workbench_source_folder,
            configured_scenario::run_configured_scenario,
            configured_scenario::validate_configured_scenario,
            configured_scenario::open_configured_scenario,
            configured_scenario::save_configured_scenario,
            configured_measurement::inspect_configured_workspace,
            configured_measurement::save_configured_recording,
            configured_measurement::list_configured_recordings,
            configured_measurement::open_configured_recording,
            configured_measurement::configured_recording_job,
            configured_measurement::query_configured_recording,
            configured_measurement::start_configured_measurement,
            configured_measurement::operate_configured_measurement,
            configured_measurement::stop_configured_measurement,
            configured_measurement::get_configured_measurement,
            configured_measurement::current_configured_measurement,
            servo_workbench::prepare_servo_workbench,
            servo_workbench::check_servo_bench_network,
            servo_workbench::save_servo_workbench,
            servo_workbench::list_servo_workbenches,
            servo_workbench::open_servo_workbench,
            guarded_v2::bind_guarded_v2_servo_workbench,
            virtual_motor_workspace::load_servo_workbench_virtual,
            capture_workspace::get_capture_workspace,
            capture_workspace::inspect_capture_workspace_definition,
            capture_workspace::configure_capture_workspace,
            capture_workspace::enable_capture_workspace,
            capture_workspace::disable_capture_workspace,
            capture_workspace::review_capture_fault,
            capture_workspace::close_capture_source,
            capture_workspace::capture_workspace_operation,
            capture_workspace::get_capture_ai_access,
            capture_workspace::enable_capture_ai_access,
            capture_workspace::disable_capture_ai_access,
            capture_workspace::save_capture_workspace_definition,
            matrix_explorer::inspect_servo_arxml_matrix,
            matrix_explorer::inspect_virtual_fd_example_matrix,
            virtual_fd_arxml::run_virtual_fd_arxml_demo,
            jira_ticket::jira_ticket_example,
            jira_ticket::prepare_jira_ticket,
            local_ticket::run_local_ticket,
            local_ticket::compare_local_ticket,
            trace_interchange::inspect_blf_trace,
            trace_interchange::export_blf_trace,
            trace_interchange::save_trace_export,
            trace_interchange::inspect_asc_trace,
            trace_interchange::export_asc_trace,
            virtual_can_lin::run_virtual_can_lin_demo,
            guarded_v2::bind_guarded_v2_workspace_actions,
            virtual_motor_workspace::load_virtual_motor_workspace,
            virtual_motor_workspace::load_virtual_servo_example,
            virtual_motor_workspace::run_virtual_two_motor_demo,
            virtual_motor_project::inspect_virtual_motor_project,
            virtual_motor_project::open_virtual_motor_project,
            virtual_motor_project::save_new_virtual_motor_project,
            virtual_motor_project::execute_virtual_motor_project,
            virtual_motor_workspace::run_virtual_lin_demo,
            virtual_motor_workspace::preview_servo_panel_draft,
            virtual_motor_workspace::save_new_servo_panel_draft,
            virtual_motor_workspace::get_virtual_motor_workspace,
            virtual_motor_workspace::get_virtual_arxml_selection,
            virtual_motor_workspace::install_virtual_arxml,
            virtual_motor_workspace::clear_virtual_arxml,
            virtual_motor_workspace::project_virtual_arxml,
            virtual_motor_workspace::project_virtual_arxml_watch,
            virtual_motor_workspace::open_virtual_graphics,
            virtual_motor_workspace::get_detached_virtual_graphics,
            virtual_motor_workspace::redock_virtual_graphics,
            virtual_motor_workspace::virtual_graphics_detached,
            virtual_motor_workspace::control_virtual_motor_workspace,
            virtual_motor_workspace::list_virtual_recordings,
            virtual_motor_workspace::discover_virtual_recordings,
            virtual_motor_workspace::open_virtual_catalog_recording,
            virtual_motor_workspace::get_virtual_workspace_job,
            virtual_motor_workspace::open_virtual_recording,
            virtual_motor_workspace::close_virtual_recording_inspection,
            virtual_motor_workspace::read_virtual_recording,
            virtual_motor_workspace::get_virtual_ai_access,
            virtual_motor_workspace::enable_virtual_ai_access,
            virtual_motor_workspace::disable_virtual_ai_access,
            hardware_setup::get_can_hardware_setup,
            hardware_setup::save_can_hardware_binding,
            hardware_setup::remove_can_hardware_binding,
            hardware_setup_storage::store_can_hardware_setup,
            hardware_setup_storage::load_can_hardware_setup,
            guarded_v2::start_configured_guarded_v2_monitor,
            support_report::export_guarded_v2_support_report,
            guarded_v2::start_guarded_v2_monitor,
            guarded_v2::list_guarded_v2_monitors,
            guarded_v2::release_guarded_v2_monitor,
            guarded_v2::get_guarded_v2_monitor,
            guarded_v2::stop_guarded_v2_capture,
            guarded_v2::stop_guarded_v2_measurement,
            guarded_v2::close_guarded_v2_monitor,
            guarded_v2::finish_guarded_v2_audit,
            guarded_v2::command_guarded_v2,
            guarded_v2::close_guarded_v2_trace_admission,
            guarded_v2::finish_guarded_v2_trace,
            guarded_v2::inspect_guarded_v2_recording,
            h1_recordings::start_h1_recording,
            h1_recordings::list_h1_recordings,
            h1_recordings::get_h1_recording_health,
            h1_recordings::stop_h1_recording,
            h1_recordings::finalize_h1_recording,
            h1_recordings::forget_h1_recording,
            h1_recordings::reopen_h1_recording,
            finite_recordings::start_fake_motor_recording,
            finite_recordings::list_finite_recordings,
            finite_recordings::get_finite_recording_health,
            finite_recordings::advance_fake_motor_recording,
            finite_recordings::stop_finite_recording,
            finite_recordings::finalize_finite_recording,
            finite_recordings::forget_finite_recording,
            finite_recordings::reopen_finite_recording,
            recording_settings::get_recording_storage_settings,
            recording_settings::save_recording_storage_settings,
            device_inventory::list_serial_device_candidates,
            run_motor_preset,
            load_next_trace_page,
            open_development_recording_fixture,
            load_next_recording_fact_page,
            open_development_physical_motor_bench,
            start_live_h1_gateway_receive,
            poll_live_h1_gateway_receive,
            stop_live_h1_gateway_receive,
            start_live_h2_gateway,
            poll_live_h2_gateway,
            arm_live_h2_gateway,
            apply_live_h2_target,
            disarm_live_h2_gateway,
            stop_live_h2_gateway
        ])
        .run(tauri::generate_context!())
        .expect("Cansim Tauri desktop tracer failed");
}

fn development_recording_fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../target/cansim/recording-v1-demo")
}

#[cfg(test)]
mod tests {
    #[test]
    fn wrong_frame_form_reports_the_expected_form() {
        use super::StructuralRejection;
        use cansim_core::CanFrameForm;
        assert_eq!(
            super::structural_rejection_text(&StructuralRejection::WrongFrameForm {
                expected: CanFrameForm::FdData,
                actual: CanFrameForm::ClassicData,
            }),
            "requires CAN FD data, observed ClassicData"
        );
        assert_eq!(
            super::structural_rejection_text(&StructuralRejection::WrongFrameForm {
                expected: CanFrameForm::ClassicData,
                actual: CanFrameForm::FdData,
            }),
            "requires Classic CAN data, observed FdData"
        );
    }
    use super::*;
    use cansim_core::CanTxId;
    use cansim_physical::{
        DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayStreamSequence,
        PhysicalConfigEpoch, PhysicalEventMetadata, PhysicalTimeUs, PhysicalTxAccepted,
    };

    #[test]
    fn h2_batch_desktop_retains_tail_and_latches_fault_before_returning_first_error() {
        let mut session = PhysicalMotorH2Session::live_esp32_gateway(
            AdapterId::new(1),
            PhysicalChannelId::new(0),
            8,
            8,
        )
        .unwrap();
        let events = cansim_application::development_physical_motor_bench_events();
        let mut failed = false;
        let result = ingest_h2_read_batch(
            &mut session,
            vec![
                Ok(Esp32H2GatewayInbound::Physical(events[0].clone())),
                Err(cansim_esp32_serial::Esp32H2SerialError::Packet(
                    cansim_physical::GatewayPacketDecodeError::CobsMalformed,
                )),
                Ok(Esp32H2GatewayInbound::Physical(events[1].clone())),
                Err(cansim_esp32_serial::Esp32H2SerialError::Control(
                    cansim_physical::GatewayTxControlError::UnexpectedResponse,
                )),
            ],
            &mut failed,
        );
        let report = desktop_live_h2_gateway_report(&session).unwrap();
        assert_eq!(report.facts.len(), 2);
        assert_eq!(report.samples.len(), 1);
        assert!(result.unwrap_err().contains("malformed H2 gateway packet"));
        assert!(failed);
        assert!(require_h2_observation_continuity(failed).is_err());
        ingest_h2_read_batch(&mut session, vec![], &mut failed).unwrap();
        assert!(
            failed,
            "later successful polls cannot restore command eligibility"
        );
        assert!(require_h2_observation_continuity(false).is_ok());
    }

    #[test]
    fn h2_batch_desktop_continues_after_application_admission_error() {
        let mut session = PhysicalMotorH2Session::live_esp32_gateway(
            AdapterId::new(1),
            PhysicalChannelId::new(0),
            8,
            8,
        )
        .unwrap();
        let events = cansim_application::development_physical_motor_bench_events();
        let foreign = PhysicalGatewayEvent::TxAccepted(PhysicalTxAccepted::new(
            physical_metadata(1),
            CanTxId::new(1),
        ));
        let mut failed = false;
        assert!(
            ingest_h2_read_batch(
                &mut session,
                vec![
                    Ok(Esp32H2GatewayInbound::Physical(events[0].clone())),
                    Ok(Esp32H2GatewayInbound::Physical(foreign)),
                    Ok(Esp32H2GatewayInbound::Physical(events[1].clone())),
                ],
                &mut failed
            )
            .is_err()
        );
        assert_eq!(session.inspection().snapshot().facts().len(), 2);
        assert!(failed);
    }

    #[test]
    fn live_gateway_monitor_uses_all_admitted_facts_beyond_the_first_trace_page() {
        use cansim_core::{CanCapturePoint, CanFrame, CanIdentifier};
        use cansim_physical::PhysicalCanFrameObserved;
        let mut inspection = PhysicalSessionInspection::live_esp32_gateway(
            AdapterId::new(9),
            PhysicalChannelId::new(2),
            512,
        )
        .unwrap();
        let mut feed = LivePhysicalFeed::new(inspection.source(), 512).unwrap();
        for sequence in 1..=300 {
            let frame =
                CanFrame::classic_data(CanIdentifier::standard(0x7ab).unwrap(), &[42]).unwrap();
            let event = PhysicalGatewayEvent::CanFrameObserved(
                PhysicalCanFrameObserved::new(
                    physical_metadata(sequence),
                    CanCapturePoint::AdapterBusCapture,
                    frame,
                )
                .unwrap(),
            );
            ingest_live_h1_events(&mut inspection, &mut feed, [event]).unwrap();
        }
        let dto =
            serde_json::to_value(desktop_live_gateway_report(&inspection, &feed).unwrap()).unwrap();
        assert_eq!(dto["facts"].as_array().unwrap().len(), 256);
        assert_eq!(dto["latestMessages"]["retainedObservations"], "300");
        let row = &dto["latestMessages"]["rows"][0];
        assert_eq!(row["rawSequence"], "300");
        assert_eq!(row["retainedObservedCount"], "300");
        assert_eq!(row["identifier"], "0x7ab");
        assert_eq!(row["deviceTimeUs"], "3000");
        assert!(
            dto["samples"].as_array().unwrap().is_empty(),
            "no motor decoder assumption"
        );
    }

    #[test]
    fn live_gateway_display_refuses_foreign_source_and_never_publishes_refused_intake() {
        let mut inspection = PhysicalSessionInspection::live_esp32_gateway(
            AdapterId::new(1),
            PhysicalChannelId::new(0),
            1,
        )
        .unwrap();
        let mut foreign = LivePhysicalFeed::new(
            cansim_physical::PhysicalHistorySource::FakeGatewayTest {
                adapter: AdapterId::new(1),
                channel: PhysicalChannelId::new(0),
            },
            4,
        )
        .unwrap();
        let events = cansim_application::development_physical_motor_bench_events();
        assert!(ingest_live_h1_events(&mut inspection, &mut foreign, [events[0].clone()]).is_err());
        assert!(inspection.snapshot().facts().is_empty());
        assert!(foreign.page(None, 1).unwrap().rows.is_empty());
        let mut feed = LivePhysicalFeed::new(inspection.source(), 4).unwrap();
        ingest_live_h1_events(&mut inspection, &mut feed, [events[0].clone()]).unwrap();
        assert!(ingest_live_h1_events(&mut inspection, &mut feed, [events[1].clone()]).is_err());
        assert_eq!(feed.latest_messages(1).unwrap().retained_facts, 1);
        assert_eq!(inspection.snapshot().facts().len(), 1);
    }

    #[test]
    fn live_gateway_dto_is_explicitly_receive_only_and_not_a_fake_fixture() {
        let inspection = PhysicalSessionInspection::live_esp32_gateway(
            AdapterId::new(9),
            PhysicalChannelId::new(2),
            8,
        )
        .unwrap();

        let feed = LivePhysicalFeed::new(inspection.source(), 8).unwrap();
        let dto = desktop_live_gateway_report(&inspection, &feed).unwrap();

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
    fn live_h2_gateway_dto_starts_disarmed_with_no_synthetic_evidence() {
        let session = PhysicalMotorH2Session::live_esp32_gateway(
            AdapterId::new(9),
            PhysicalChannelId::new(2),
            8,
            8,
        )
        .unwrap();

        let dto = desktop_live_h2_gateway_report(&session).unwrap();

        assert_eq!(
            dto.source_label,
            "Live ESP32 H2 gateway — guarded motor target; HIL not yet verified"
        );
        assert_eq!(dto.adapter, "9");
        assert_eq!(dto.channel, "2");
        assert!(matches!(dto.control_state, DesktopH2ControlState::Disarmed));
        assert_eq!(dto.diagnostic.ecu_effect, "No controller terminal evidence");
        assert!(dto.diagnostic.capability.is_none());
        assert!(dto.audit.is_empty());
        assert!(dto.facts.is_empty());
        assert!(dto.samples.is_empty());
    }

    #[test]
    fn h2_dto_keeps_chart_but_clears_current_status_after_disconnect() {
        let mut session = PhysicalMotorH2Session::live_esp32_gateway(
            AdapterId::new(9),
            PhysicalChannelId::new(2),
            8,
            8,
        )
        .unwrap();
        session
            .ingest_gateway_event(PhysicalGatewayEvent::CanFrameObserved(
                cansim_physical::PhysicalCanFrameObserved::new(
                    physical_metadata(1),
                    cansim_core::CanCapturePoint::AdapterBusCapture,
                    cansim_core::CanFrame::classic_data(
                        cansim_core::CanIdentifier::standard(0x101).unwrap(),
                        &[10, 0, 0xd5, 0x02, 0x03, 0, 100, 0],
                    )
                    .unwrap(),
                )
                .unwrap(),
            ))
            .unwrap();
        let dto = desktop_live_h2_gateway_report(&session).unwrap();
        let current = dto.diagnostic.current_status.unwrap();
        assert_eq!(current.actual_position_ticks, 10);
        assert_eq!(current.target_position_ticks, 725);
        assert_eq!(current.raw_history_sequence, "1");
        session
            .ingest_gateway_event(PhysicalGatewayEvent::HostGatewayDisconnected(
                cansim_physical::HostGatewayDisconnected::new(
                    cansim_physical::HostEventMetadata::new(
                        Some(physical_metadata(1).scope()),
                        cansim_physical::HostReceiptTimeUs::new(55),
                    ),
                ),
            ))
            .unwrap();
        let dto = desktop_live_h2_gateway_report(&session).unwrap();
        assert!(dto.diagnostic.current_status.is_none());
        assert_eq!(dto.samples.len(), 1);
        assert_eq!(dto.diagnostic.concerns.len(), 1);
        assert!(dto.diagnostic.concerns[0].contains("disconnected"));
    }

    #[test]
    fn h2_arm_requires_retained_capability_evidence_before_serial_dispatch() {
        let session = PhysicalMotorH2Session::live_esp32_gateway(
            AdapterId::new(9),
            PhysicalChannelId::new(2),
            8,
            8,
        )
        .unwrap();

        assert_eq!(
            require_h2_capability_evidence(&session),
            Err("wait for the H2 gateway capability report before arming".to_owned())
        );
    }

    #[test]
    fn h2_retries_only_after_the_bounded_boot_handshake_interval_without_capabilities() {
        let session = PhysicalMotorH2Session::live_esp32_gateway(
            AdapterId::new(9),
            PhysicalChannelId::new(2),
            8,
            8,
        )
        .unwrap();

        assert!(!h2_capability_retry_due(
            &session,
            H2_CAPABILITY_RETRY_INTERVAL - Duration::from_millis(1)
        ));
        assert!(h2_capability_retry_due(
            &session,
            H2_CAPABILITY_RETRY_INTERVAL
        ));
    }

    #[test]
    fn receive_only_and_h2_reports_do_not_swap_tx_evidence_meaning() {
        let accepted = PhysicalGatewayEvent::TxAccepted(PhysicalTxAccepted::new(
            physical_metadata(7),
            CanTxId::new(3),
        ));

        assert_eq!(
            desktop_live_gateway_fact(1, &accepted).kind,
            "Unexpected TX evidence"
        );
        let h2 = desktop_live_h2_gateway_fact(1, &accepted);
        assert_eq!(h2.kind, "Controller target accepted");
        assert_eq!(h2.detail, "controller TX #3 accepted");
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

    fn physical_metadata(sequence: u64) -> PhysicalEventMetadata {
        PhysicalEventMetadata::new(
            AdapterId::new(9),
            PhysicalChannelId::new(2),
            GatewayBootId::new(4),
            PhysicalConfigEpoch::new(1),
            GatewayStreamSequence::new(sequence),
            DeviceTimestamp::new(
                PhysicalTimeUs::new(sequence * 10),
                DeviceTimestampProvenance::SoftwareReceive,
            ),
            HostReceiptTimeUs::new(sequence * 100),
        )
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

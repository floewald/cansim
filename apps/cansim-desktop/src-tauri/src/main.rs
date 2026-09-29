#![forbid(unsafe_code)]

use std::sync::Mutex;

use cansim_application::{
    MotorDbcSignalCatalogEntry, MotorDbcTraceDecode, MotorDbcTraceObservation, MotorDbcTracePage,
    MotorDemoPreset, MotorDemoSessionId, MotorDemoSessionStarted, MotorDemoSessionSummary,
    MotorDemoWorkspace, MotorV1TraceDecode, SignalValidationWarning, StructuralRejection,
};
use serde::Serialize;
use tauri::State;

const TRACE_PAGE_SIZE: usize = 4;

/// Tauri owns synchronization only; the application workspace owns sessions,
/// their bounded continuation state, and virtual simulation truth.
struct DesktopState {
    workspace: Mutex<MotorDemoWorkspace>,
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

#[tauri::command]
fn run_motor_preset(
    state: State<'_, DesktopState>,
    preset: String,
) -> Result<DesktopMotorReport, String> {
    let preset = motor_preset_for_token(&preset)?;
    let mut workspace = state
        .workspace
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
        .workspace
        .lock()
        .map_err(|_| "virtual motor workspace lock was poisoned".to_owned())?;
    let page = workspace
        .next_dbc_trace_page(session_id, TRACE_PAGE_SIZE)
        .map_err(|error| error.to_string())?;
    Ok(desktop_trace_page(page))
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

fn main() {
    tauri::Builder::default()
        .manage(DesktopState {
            workspace: Mutex::new(MotorDemoWorkspace::default()),
        })
        .invoke_handler(tauri::generate_handler![
            run_motor_preset,
            load_next_trace_page
        ])
        .run(tauri::generate_context!())
        .expect("Cansim Tauri desktop tracer failed");
}

#[cfg(test)]
mod tests {
    use super::*;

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
}

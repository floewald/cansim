#![forbid(unsafe_code)]

use std::sync::Mutex;

use cansim_application::{
    MotorDemoPreset, MotorDemoSessionId, MotorDemoSessionStarted, MotorDemoSessionSummary,
    MotorDemoWorkspace, MotorTraceObservation, MotorTracePage, MotorV1TraceDecode,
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
    decoded: String,
    capture_point: String,
    provenance: String,
    caused_by_tx: Option<String>,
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
        .next_trace_page(started.session_id(), TRACE_PAGE_SIZE)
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
        .next_trace_page(session_id, TRACE_PAGE_SIZE)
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
    page: MotorTracePage,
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

fn desktop_trace_page(page: MotorTracePage) -> DesktopTracePage {
    DesktopTracePage {
        rows: page.observations().iter().map(desktop_trace_row).collect(),
        has_more: page.has_more(),
    }
}

fn desktop_trace_row(observation: &MotorTraceObservation) -> DesktopTraceRow {
    let frame = observation.frame();
    let payload = frame.payload().map_or_else(Vec::new, ToOwned::to_owned);
    let decoded = match observation.decode() {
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
        sequence: observation.sequence().value().to_string(),
        at_nanos: observation.at().as_nanos().to_string(),
        identifier: format!("0x{:03x}", frame.identifier().raw()),
        identifier_format: if frame.identifier().is_standard() {
            "standard (11-bit)"
        } else {
            "extended (29-bit)"
        },
        form: format!("{:?}", frame.form()),
        has_payload: frame.payload().is_some(),
        payload,
        decoded,
        capture_point: format!("{:?}", observation.raw().capture_point()),
        provenance: format!("{:?}", observation.raw().provenance()),
        caused_by_tx: observation
            .raw()
            .caused_by_tx()
            .map(|tx| tx.value().to_string()),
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
            .next_trace_page(forward.session_id(), TRACE_PAGE_SIZE)
            .unwrap();
        let reverse_page = workspace
            .next_trace_page(reverse.session_id(), TRACE_PAGE_SIZE)
            .unwrap();

        assert_eq!(forward_page.observations().len(), TRACE_PAGE_SIZE);
        assert_eq!(reverse_page.observations().len(), TRACE_PAGE_SIZE);
        assert_ne!(forward.session_id(), reverse.session_id());
        assert_eq!(desktop_trace_page(forward_page).rows[0].sequence, "3");
        let forward_next = workspace
            .next_trace_page(forward.session_id(), TRACE_PAGE_SIZE)
            .unwrap();
        let reverse_next = workspace
            .next_trace_page(reverse.session_id(), TRACE_PAGE_SIZE)
            .unwrap();
        assert_eq!(
            forward_next.observations()[0].frame().payload().unwrap(),
            [40, 0, 3, 100, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            reverse_next.observations()[1].frame().payload().unwrap(),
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
}

#![forbid(unsafe_code)]

use std::sync::Mutex;

use cansim_application::{
    MotorDemoPreset, MotorDemoSession, MotorTraceCursor, MotorTraceObservation, MotorTraceQuery,
    MotorV1TraceDecode,
};
use serde::Serialize;
use tauri::State;

const TRACE_PAGE_SIZE: usize = 4;

/// UI-owned continuation state for one already-completed virtual preset.
///
/// The contained application session owns the immutable simulation/journal;
/// this adapter retains only the cursor required to page its observation view.
struct DesktopTraceSession {
    session: MotorDemoSession,
    next_cursor: Option<MotorTraceCursor>,
}

struct DesktopState {
    trace_session: Mutex<Option<DesktopTraceSession>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopMotorReport {
    preset: &'static str,
    description: &'static str,
    duration_nanos: u64,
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
    sequence: u64,
    at_nanos: u64,
    identifier: String,
    identifier_format: &'static str,
    form: String,
    payload: Vec<u8>,
    has_payload: bool,
    decoded: String,
    capture_point: String,
    provenance: String,
    caused_by_tx: Option<u64>,
}

#[tauri::command]
fn run_motor_preset(
    state: State<'_, DesktopState>,
    preset: String,
) -> Result<DesktopMotorReport, String> {
    let preset = motor_preset_for_token(&preset)?;
    let mut trace_session = DesktopTraceSession {
        session: MotorDemoSession::start(preset).map_err(|error| error.to_string())?,
        next_cursor: None,
    };
    let report = desktop_report_for(&mut trace_session)?;

    let mut stored_session = state
        .trace_session
        .lock()
        .map_err(|_| "desktop trace session lock was poisoned".to_owned())?;
    *stored_session = Some(trace_session);
    Ok(report)
}

/// Loads the next bounded observation page for the selected virtual preset.
///
/// It has no argument for a raw CAN frame, adapter, endpoint, or bus: this
/// command can only continue the fixed read-only trace view created above.
#[tauri::command]
fn load_next_trace_page(state: State<'_, DesktopState>) -> Result<DesktopTracePage, String> {
    let mut stored_session = state
        .trace_session
        .lock()
        .map_err(|_| "desktop trace session lock was poisoned".to_owned())?;
    let trace_session = selected_trace_session(&mut stored_session)?;
    next_trace_page_for(trace_session)
}

fn selected_trace_session(
    stored_session: &mut Option<DesktopTraceSession>,
) -> Result<&mut DesktopTraceSession, String> {
    stored_session
        .as_mut()
        .ok_or_else(|| "choose a virtual motor preset before loading trace rows".to_owned())
}

fn motor_preset_for_token(token: &str) -> Result<MotorDemoPreset, String> {
    MotorDemoPreset::from_token(token).ok_or_else(|| {
        format!("unknown motor preset {token:?}; expected forward or forward-stop-reverse")
    })
}

fn desktop_report_for(
    trace_session: &mut DesktopTraceSession,
) -> Result<DesktopMotorReport, String> {
    let report = trace_session
        .session
        .report()
        .map_err(|error| error.to_string())?;
    let final_state = report.final_state();

    Ok(DesktopMotorReport {
        preset: report.preset().token(),
        description: report.preset().description(),
        duration_nanos: report.duration_nanos(),
        final_state: DesktopMotorState {
            position_ticks: final_state.position_ticks(),
            moving: final_state.moving(),
            direction: format!("{:?}", final_state.direction()),
            at_min_end_stop: final_state.at_min_end_stop(),
            at_max_end_stop: final_state.at_max_end_stop(),
        },
        trace_page: next_trace_page_for(trace_session)?,
    })
}

fn next_trace_page_for(
    trace_session: &mut DesktopTraceSession,
) -> Result<DesktopTracePage, String> {
    let query = match trace_session.next_cursor {
        Some(cursor) => MotorTraceQuery::after(cursor, TRACE_PAGE_SIZE),
        None => MotorTraceQuery::first(TRACE_PAGE_SIZE),
    }
    .map_err(|error| error.to_string())?;
    let page = trace_session.session.query_trace(query);
    trace_session.next_cursor = Some(page.next_cursor());

    Ok(DesktopTracePage {
        rows: page.observations().iter().map(desktop_trace_row).collect(),
        has_more: page.has_more(),
    })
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
        MotorV1TraceDecode::RejectedCommand(error) => {
            format!("rejected motor command: {error:?}")
        }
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
        sequence: observation.sequence().value(),
        at_nanos: observation.at().as_nanos(),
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
        caused_by_tx: observation.raw().caused_by_tx().map(|tx| tx.value()),
    }
}

fn main() {
    tauri::Builder::default()
        .manage(DesktopState {
            trace_session: Mutex::new(None),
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

    fn trace_session_for(preset: MotorDemoPreset) -> DesktopTraceSession {
        DesktopTraceSession {
            session: MotorDemoSession::start(preset).unwrap(),
            next_cursor: None,
        }
    }

    #[test]
    fn forward_stop_reverse_maps_pages_from_the_virtual_observation_query() {
        let mut session = trace_session_for(MotorDemoPreset::ForwardStopReverse);
        let report = desktop_report_for(&mut session).unwrap();

        assert_eq!(report.preset, "forward-stop-reverse");
        assert_eq!(report.final_state.position_ticks, 10);
        assert!(report.final_state.moving);
        assert_eq!(report.final_state.direction, "Reverse");
        assert_eq!(report.trace_page.rows.len(), TRACE_PAGE_SIZE);
        assert!(report.trace_page.has_more);
        assert_eq!(report.trace_page.rows[0].sequence, 3);
        assert_eq!(report.trace_page.rows[0].form, "ClassicData");
        assert_eq!(report.trace_page.rows[0].payload, vec![1, 1, 100]);
        assert_eq!(report.trace_page.rows[1].form, "FdData");
        assert!(
            report.trace_page.rows[0]
                .decoded
                .starts_with("accepted motor command")
        );

        let second_page = next_trace_page_for(&mut session).unwrap();
        assert_eq!(second_page.rows.len(), TRACE_PAGE_SIZE);
        assert_eq!(second_page.rows[1].payload, vec![0, 0, 0]);
    }

    #[test]
    fn token_parser_rejects_a_non_virtual_preset() {
        let error = motor_preset_for_token("physical-can").unwrap_err();

        assert!(error.contains("unknown motor preset"));
        assert!(error.contains("forward-stop-reverse"));
    }

    #[test]
    fn paging_without_a_selected_virtual_session_is_rejected() {
        assert!(matches!(
            selected_trace_session(&mut None),
            Err(error) if error.contains("choose a virtual motor preset")
        ));
    }
}

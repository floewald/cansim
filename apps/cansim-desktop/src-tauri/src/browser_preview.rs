//! Completed Rust-generated reports for read-only browser visual inspection.
//! There is no serial provider, controller or hardware command in this path.

use super::{
    DesktopMotorReport, MotorDemoPreset, MotorDemoWorkspace, TRACE_PAGE_SIZE, desktop_report_for,
    desktop_trace_page,
};
use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize)]
struct PreviewBundle {
    version: u8,
    reports: Vec<DesktopMotorReport>,
}

fn bundle() -> Result<PreviewBundle, String> {
    let mut workspace = MotorDemoWorkspace::default();
    let mut reports = Vec::new();
    for preset in [
        MotorDemoPreset::Forward,
        MotorDemoPreset::ForwardStopReverse,
    ] {
        let started = workspace.start(preset).map_err(|error| error.to_string())?;
        let page = workspace
            .next_dbc_trace_page(started.session_id(), TRACE_PAGE_SIZE)
            .map_err(|error| error.to_string())?;
        let latest = workspace
            .latest_messages(started.session_id(), 128)
            .map_err(|error| error.to_string())?;
        let mut report = desktop_report_for(started, page, latest);
        while report.trace_page.has_more {
            let page = workspace
                .next_dbc_trace_page(started.session_id(), TRACE_PAGE_SIZE)
                .map_err(|error| error.to_string())?;
            let page = desktop_trace_page(page);
            report.trace_page.rows.extend(page.rows);
            report.trace_page.has_more = page.has_more;
            if report.trace_page.rows.len() > 256 {
                return Err("preview exceeds 256 rows".into());
            }
        }
        reports.push(report);
    }
    Ok(PreviewBundle {
        version: 2,
        reports,
    })
}

/// Only this known ignored generated asset is written; normal startup never
/// exports and browser requests cannot trigger a Rust process or hardware I/O.
pub fn export() -> Result<PathBuf, String> {
    let data = serde_json::to_vec_pretty(&bundle()?).map_err(|error| error.to_string())?;
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../public");
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let path = directory.join("browser-preview.json");
    std::fs::write(&path, data).map_err(|error| error.to_string())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn completed_snapshot_counts_are_independent_of_first_trace_page() {
        let mut workspace = MotorDemoWorkspace::default();
        let started = workspace.start(MotorDemoPreset::Forward).unwrap();
        let page = workspace
            .next_dbc_trace_page(started.session_id(), TRACE_PAGE_SIZE)
            .unwrap();
        let latest = workspace
            .latest_messages(started.session_id(), 128)
            .unwrap();
        let value = serde_json::to_value(desktop_report_for(started, page, latest)).unwrap();
        assert_eq!(value["tracePage"]["rows"].as_array().unwrap().len(), 4);
        assert_eq!(value["tracePage"]["hasMore"], true);
        assert_eq!(value["latestMessages"]["totalObservations"], "11");
        assert_eq!(value["latestMessages"]["rows"][0]["observedCount"], "10");
        assert_eq!(value["latestMessages"]["rows"][0]["latestSequence"], "43");
    }
    #[test]
    fn snapshot_decoded_message_name_matches_the_frontend_contract() {
        let value = serde_json::to_value(bundle().unwrap()).unwrap();
        let decoded = value["reports"][0]["tracePage"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["definitionDecode"]["kind"] == "decoded")
            .unwrap();
        assert!(decoded["definitionDecode"]["messageName"].is_string());
        assert!(decoded.get("fixturePositionTicks").is_some());
    }
    #[test]
    fn browser_preview_snapshots_are_bounded_rust_reports_with_typed_position_and_no_fake_pages() {
        let bundle = bundle().unwrap();
        assert_eq!(bundle.version, 2);
        assert_eq!(bundle.reports.len(), 2);
        for report in bundle.reports {
            assert!(!report.trace_page.has_more);
            assert!(report.trace_page.rows.len() <= 256);
            assert!(
                report
                    .trace_page
                    .rows
                    .iter()
                    .any(|row| row.fixture_position_ticks.is_some())
            );
            assert!(
                report
                    .trace_page
                    .rows
                    .iter()
                    .any(|row| row.fixture_position_ticks.is_none())
            );
            for row in report.trace_page.rows {
                if row.fixture_position_ticks.is_some() {
                    assert_eq!(row.form, "FdData");
                }
                if row.identifier == "0x100" {
                    assert!(row.fixture_position_ticks.is_none());
                }
            }
        }
    }
}

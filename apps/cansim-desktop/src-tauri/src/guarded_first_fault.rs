//! Private historical failure attachment. No source/control or implicit export.
use cansim_esp32_serial::FirstFaultCapture;
use cansim_physical::gateway_fault_payload_v2::FaultReport;
use serde::Serialize;
use std::{
    fs::{File, OpenOptions},
    io::Write,
    path::Path,
    sync::Mutex,
};
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FirstFaultView {
    path: String,
    pub(crate) status: &'static str,
    request_id: String,
    report: Option<serde_json::Value>,
    error: Option<String>,
    pub(crate) export_status: &'static str,
    export_error: Option<String>,
    historical_only: bool,
}
pub(crate) struct FirstFaultAttachment {
    capture: FirstFaultCapture,
    path: String,
    file: Mutex<Option<File>>,
    export: Mutex<(&'static str, Option<String>)>,
}
impl FirstFaultAttachment {
    pub(crate) fn create(directory: &Path, capture: FirstFaultCapture) -> Result<Self, String> {
        let path = directory.join("first-fault.json");
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let file = options
            .open(&path)
            .map_err(|e| format!("first-fault diagnostic preflight: {e}"))?;
        Ok(Self {
            capture,
            path: path.to_string_lossy().into_owned(),
            file: Mutex::new(Some(file)),
            export: Mutex::new(("pending", None)),
        })
    }
    pub(crate) fn view(&self) -> FirstFaultView {
        let state = self.capture.snapshot();
        let (export_status, export_error) = self
            .export
            .lock()
            .map(|e| e.clone())
            .unwrap_or(("unavailable", Some("export receipt unavailable".into())));
        FirstFaultView {
            path: self.path.clone(),
            status: state.status,
            request_id: state.request_id.to_string(),
            report: state.report.map(|r| report_value(r, state.restart)),
            error: state.error,
            export_status,
            export_error,
            historical_only: true,
        }
    }
    pub(crate) fn finish(&self) {
        let file = match self.file.lock() {
            Ok(mut f) => f.take(),
            Err(_) => {
                if let Ok(mut state) = self.export.lock() {
                    *state = ("exportFailed", Some("first-fault file unavailable".into()))
                }
                return;
            }
        };
        let Some(mut file) = file else { return };
        let result = (|| {
            let state = self.capture.snapshot();
            let value = serde_json::json!({"schema":"cansim-native-first-fault-v1","historicalOnly":true,"requestId":state.request_id.to_string(),"status":state.status,"report":state.report.map(|r|report_value(r,state.restart)),"error":state.error});
            serde_json::to_writer(&mut file, &value).map_err(|e| e.to_string())?;
            file.flush().map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())
        })();
        if let Ok(mut state) = self.export.lock() {
            *state = if let Err(e) = result {
                ("exportFailed", Some(e))
            } else {
                ("exported", None)
            }
        }
    }
}
fn report_value(
    report: FaultReport,
    restart: Option<cansim_physical::gateway_restart_payload_v2::RestartDiagnostics>,
) -> serde_json::Value {
    let first=report.first.map(|f|{
        let status=match f.status{Ok(s)=>serde_json::json!({"available":true,"provenance":"post-detection SDK sample","state":s.state,"txErrors":s.tx_errors,"rxErrors":s.rx_errors,"rxMissed":s.rx_missed,"rxOverruns":s.rx_overruns,"busErrors":s.bus_errors,"arbitrationLost":s.arbitration_lost,"rxQueued":s.rx_queued,"txQueued":s.tx_queued}),Err(e)=>serde_json::json!({"available":false,"sdkCode":e})};
        serde_json::json!({"reason":format!("{:?}",f.reason),"stage":format!("{:?}",f.stage),"deviceTimeUs":f.device_time_us.map(|t|t.to_string()),"errorCode":f.error_code,"alerts":f.alerts,"canStatus":status})
    });
    let mut result = serde_json::json!({"boot":report.boot.to_string(),"configuration":report.configuration.to_string(),"captureEpoch":report.capture_epoch.to_string(),"firstFault":first,"timeProvenance":"handler device software clock; not wire/event time"});
    if let Some(r) = restart {
        result["restart"] = serde_json::json!({"resetReason":r.reset_reason,"retention":format!("{:?}",r.disposition),"provenance":"current reset reason only; retained record may predate an uninstrumented cold or brownout reset","previous":r.previous.map(|b|serde_json::json!({"boot":b.boot.to_string(),"sequence":b.sequence.to_string(),"stage":b.stage,"phase":format!("{:?}",b.phase),"deviceTimeUs":b.device_time_us.map(|t|t.to_string()),"errorCode":b.error_code,"alerts":b.alerts}))});
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restart_json_retains_boot_identity_and_explicit_uncertainty() {
        use cansim_physical::gateway_restart_payload_v2::*;
        let value = report_value(
            FaultReport {
                boot: 8,
                configuration: 1,
                capture_epoch: 0,
                first: None,
            },
            Some(RestartDiagnostics {
                reset_reason: 5,
                disposition: RetentionDisposition::Valid,
                previous: Some(Breadcrumb {
                    boot: u64::MAX,
                    sequence: 2,
                    stage: 40,
                    phase: ProgressPhase::Entered,
                    device_time_us: Some(123),
                    error_code: 0,
                    alerts: 0,
                }),
            }),
        );
        assert_eq!(value["restart"]["previous"]["boot"], u64::MAX.to_string());
        assert_eq!(value["restart"]["previous"]["deviceTimeUs"], "123");
        assert!(
            value["restart"]["provenance"]
                .as_str()
                .unwrap()
                .contains("uninstrumented cold or brownout")
        );
        assert!(
            report_value(
                FaultReport {
                    boot: 8,
                    configuration: 1,
                    capture_epoch: 0,
                    first: None
                },
                None
            )
            .get("restart")
            .is_none()
        );
    }
    #[test]
    fn preflight_never_overwrites_and_failed_export_is_not_retried_or_made_successful() {
        let dir = std::env::temp_dir().join(format!(
            "cansim-rust-fault-export-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let probe = FirstFaultCapture::new(cansim_physical::GatewayRequestId::new(1001)).unwrap();
        let attachment = FirstFaultAttachment::create(&dir, probe.clone()).unwrap();
        assert!(FirstFaultAttachment::create(&dir, probe).is_err());
        assert_eq!(
            std::fs::metadata(dir.join("first-fault.json"))
                .unwrap()
                .len(),
            0
        );
        // Controlled failing sink, not a source failure or a permission change.
        *attachment.file.lock().unwrap() = Some(File::open(dir.join("first-fault.json")).unwrap());
        attachment.finish();
        let failed = attachment.view();
        assert_eq!(failed.export_status, "exportFailed");
        assert_eq!(failed.status, "notRequested");
        assert!(failed.export_error.is_some());
        attachment.finish();
        assert_eq!(attachment.view().export_status, "exportFailed");
    }
}

//! Optional original-I/O prefix. Never source health, audit or TX authority.
use crate::connection_diagnostics::{ConnectionLifecycle, TrackedPort};
use cansim_esp32_serial::{CaptureLimits, CaptureSnapshot, DiagnosticCapture};
use serde::Serialize;
#[path = "guarded_first_fault.rs"]
mod first_fault;
use first_fault::{FirstFaultAttachment, FirstFaultView};
use std::{
    fs::{File, OpenOptions},
    path::Path,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DiagnosticReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    first_fault: Option<FirstFaultView>,
    path: String,
    pub(crate) status: &'static str,
    max_events: usize,
    max_bytes: usize,
    max_us: u64,
    pub(crate) retained_events: Option<usize>,
    retained_bytes: Option<usize>,
    truncation: Option<String>,
    error: Option<String>,
    connection: ConnectionReport,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ConnectionReport {
    path: String,
    status: &'static str,
    error: Option<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DiagnosticSummary {
    #[serde(skip_serializing_if = "Option::is_none")]
    first_fault_status: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    first_fault_export_status: Option<&'static str>,
    status: &'static str,
    max_events: usize,
    max_bytes: usize,
    max_us: u64,
    retained_events: Option<usize>,
    retained_bytes: Option<usize>,
    truncated: bool,
    error_present: bool,
    connection_status: &'static str,
    connection_error_present: bool,
}
impl DiagnosticReport {
    pub(crate) fn support_summary(&self) -> DiagnosticSummary {
        DiagnosticSummary {
            first_fault_status: self.first_fault.as_ref().map(|f| f.status),
            first_fault_export_status: self.first_fault.as_ref().map(|f| f.export_status),
            status: self.status,
            max_events: self.max_events,
            max_bytes: self.max_bytes,
            max_us: self.max_us,
            retained_events: self.retained_events,
            retained_bytes: self.retained_bytes,
            truncated: self.truncation.is_some(),
            error_present: self.error.is_some(),
            connection_status: self.connection.status,
            connection_error_present: self.connection.error.is_some(),
        }
    }
}
pub(crate) struct NativeDiagnostics {
    first_fault: Option<FirstFaultAttachment>,
    capture: DiagnosticCapture,
    file: Mutex<Option<File>>,
    attempted: AtomicBool,
    report: Mutex<DiagnosticReport>,
    path: String,
    lifecycle: ConnectionLifecycle,
    connection_file: Mutex<Option<File>>,
    connection_path: String,
}
impl NativeDiagnostics {
    #[cfg(test)]
    pub(crate) fn create(directory: &Path) -> Result<Self, String> {
        Self::create_with_first_fault(directory, None)
    }
    pub(crate) fn create_with_first_fault(
        directory: &Path,
        probe: Option<cansim_esp32_serial::FirstFaultCapture>,
    ) -> Result<Self, String> {
        let path = directory.join("serial.diag");
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let file = options
            .open(&path)
            .map_err(|e| format!("diagnostic preflight: {e}"))?;
        let connection_path = directory.join("connection.diag");
        let connection_file = options
            .open(&connection_path)
            .map_err(|e| format!("connection diagnostic preflight: {e}"))?;
        let connection_path = connection_path.to_string_lossy().into_owned();
        let path = path.to_string_lossy().into_owned();
        Ok(Self {
            first_fault: probe
                .map(|p| FirstFaultAttachment::create(directory, p))
                .transpose()?,
            capture: DiagnosticCapture::new(
                CaptureLimits::new(4096, 65536, 30_000_000).expect("fixed diagnostic bounds"),
            ),
            file: Mutex::new(Some(file)),
            attempted: AtomicBool::new(false),
            report: Mutex::new(Self::report(&path, &connection_path, "collecting")),
            lifecycle: ConnectionLifecycle::new(),
            connection_file: Mutex::new(Some(connection_file)),
            connection_path,
            path,
        })
    }
    fn report(path: &str, connection_path: &str, status: &'static str) -> DiagnosticReport {
        DiagnosticReport {
            first_fault: None,
            path: path.into(),
            status,
            max_events: 4096,
            max_bytes: 65536,
            max_us: 30_000_000,
            retained_events: None,
            retained_bytes: None,
            truncation: None,
            error: None,
            connection: ConnectionReport {
                path: connection_path.into(),
                status: "collecting",
                error: None,
            },
        }
    }
    pub(crate) fn capture(&self) -> DiagnosticCapture {
        self.capture.clone()
    }
    pub(crate) fn connection_snapshot(&self) -> crate::connection_diagnostics::ConnectionSnapshot {
        self.lifecycle.snapshot()
    }
    pub(crate) fn observe_open<P>(
        &self,
        open: impl FnOnce() -> Result<P, String>,
    ) -> Result<TrackedPort<P>, String> {
        self.lifecycle.observe_open(open)
    }
    // Poll only the small receipt, never copy the original prefix while live.
    pub(crate) fn view(&self) -> DiagnosticReport {
        let mut report = self.report.lock().map(|r| r.clone()).unwrap_or_else(|_| {
            let mut r = Self::report(&self.path, &self.connection_path, "unavailable");
            r.error = Some("diagnostic report unavailable; no completeness claim".into());
            r
        });
        report.first_fault = self.first_fault.as_ref().map(|f| f.view());
        report
    }
    pub(crate) fn finish(&self) {
        self.finish_with(|snapshot, mut file| {
            snapshot.write_text(&mut file)?;
            file.sync_all()
        });
    }
    // Caller must first release/join the source, outside the workspace lock.
    // Taking the file is brief; neither report/file mutex spans export I/O.
    pub(crate) fn finish_with(
        &self,
        export: impl FnOnce(CaptureSnapshot, File) -> std::io::Result<()>,
    ) {
        if self.attempted.swap(true, Ordering::AcqRel) {
            return;
        }
        let mut report = Self::report(&self.path, &self.connection_path, "exporting");
        if let Ok(mut state) = self.report.lock() {
            *state = report.clone();
        }
        let result = (|| {
            let file = self
                .file
                .lock()
                .map_err(|_| "diagnostic output unavailable".to_owned())?
                .take()
                .ok_or("diagnostic output already consumed".to_owned())?;
            let snapshot = self.capture.snapshot().map_err(str::to_owned)?;
            report.retained_events = Some(snapshot.records.len());
            report.retained_bytes = Some(snapshot.retained_bytes);
            report.truncation = snapshot
                .truncation
                .map(|t| format!("{:?} at {} host µs", t.reason, t.at_us));
            export(snapshot, file).map_err(|e| format!("diagnostic export: {e}"))
        })();
        report.status = if result.is_ok() {
            "exported"
        } else {
            "exportFailed"
        };
        report.error = result.err();
        if let Ok(mut state) = self.report.lock() {
            *state = report;
        }
        self.finish_connection_with(|snapshot, mut file| {
            serde_json::to_writer_pretty(&mut file, snapshot)?;
            file.sync_all()
        });
        if let Some(fault) = &self.first_fault {
            fault.finish();
        }
    }
    fn finish_connection_with(
        &self,
        export: impl FnOnce(
            &crate::connection_diagnostics::ConnectionSnapshot,
            File,
        ) -> std::io::Result<()>,
    ) {
        let result = (|| {
            let file = self
                .connection_file
                .lock()
                .map_err(|_| "connection output unavailable".to_owned())?
                .take()
                .ok_or("connection output already consumed".to_owned())?;
            // Caller already released the port. No filesystem work on its worker/drop.
            export(&self.lifecycle.snapshot(), file)
                .map_err(|e| format!("connection diagnostic export: {e}"))
        })();
        if let Ok(mut report) = self.report.lock() {
            report.connection.status = if result.is_ok() {
                "exported"
            } else {
                "exportFailed"
            };
            report.connection.error = result.err();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn original_io_is_bounded_and_exported_only_once() {
        let dir = directory();
        let d = NativeDiagnostics::create(&dir).unwrap();
        let collecting = d.view();
        let mut io = cansim_esp32_serial::DiagnosticSerial::new(
            std::io::Cursor::new(vec![7, 8]),
            d.capture(),
        );
        let mut b = [0; 1];
        io.read_exact(&mut b).unwrap();
        assert_eq!(b, [7]);
        io.write_all(&[9]).unwrap();
        io.flush().unwrap();
        assert_eq!(std::fs::metadata(dir.join("serial.diag")).unwrap().len(), 0);
        drop(io);
        d.finish();
        let text = std::fs::read_to_string(dir.join("serial.diag")).unwrap();
        assert!(text.contains("read ok:1 07"));
        assert!(text.contains("write ok:1 09"));
        assert!(text.contains("flush ok:0 -"));
        assert_eq!(d.view().connection.status, "exported");
        let companion = std::fs::read(dir.join("connection.diag")).unwrap();
        assert_eq!(d.view().status, "exported");
        assert_eq!(d.view().retained_events, Some(3));
        let mut contract = serde_json::json!({"collecting":collecting, "exported":d.view()});
        contract["collecting"]["path"] = serde_json::json!("<private-attempt>/serial.diag");
        contract["exported"]["path"] = serde_json::json!("<private-attempt>/serial.diag");
        contract["collecting"]["connection"]["path"] =
            serde_json::json!("<private-attempt>/connection.diag");
        contract["exported"]["connection"]["path"] =
            serde_json::json!("<private-attempt>/connection.diag");
        assert_eq!(
            contract,
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../tests/fixtures/guarded-v2-diagnostics.json"
            ))
            .unwrap()
        );
        d.finish();
        assert_eq!(
            std::fs::read(dir.join("connection.diag")).unwrap(),
            companion
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("serial.diag")).unwrap(),
            text
        );
        assert!(NativeDiagnostics::create(&dir).is_err());
        assert_eq!(
            std::fs::read_to_string(dir.join("serial.diag")).unwrap(),
            text
        );
    }

    fn directory() -> std::path::PathBuf {
        directory_at(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        )
    }

    fn directory_at(timestamp: u128) -> std::path::PathBuf {
        // SystemTime precision is not a uniqueness guarantee: parallel tests
        // can receive the same sample, even when expressed as nanoseconds.
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "cansim-native-diag-{}-{}-{}",
            std::process::id(),
            timestamp,
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        ));
        std::fs::create_dir(&dir).unwrap();
        dir
    }

    #[test]
    fn diagnostic_test_directories_are_unique_even_with_the_same_clock_sample() {
        let first = directory_at(0);
        let second = directory_at(0);
        assert_ne!(first, second);
        std::fs::remove_dir(first).unwrap();
        std::fs::remove_dir(second).unwrap();
    }

    #[test]
    fn truncated_prefix_and_export_failure_stay_explicit_without_retry() {
        let d = NativeDiagnostics::create(&directory()).unwrap();
        let mut io = cansim_esp32_serial::DiagnosticSerial::new(std::io::sink(), d.capture());
        // Whole oversized call is delegated but not retained as a fake partial.
        io.write_all(&vec![1; 65537]).unwrap();
        drop(io);
        d.finish();
        assert_eq!(d.view().retained_events, Some(0));
        assert!(d.view().truncation.unwrap().contains("ByteLimit"));

        let failed = NativeDiagnostics::create(&directory()).unwrap();
        failed.finish_with(|_, _| Err(std::io::Error::from(std::io::ErrorKind::StorageFull)));
        assert_eq!(failed.view().status, "exportFailed");
        assert_eq!(
            failed.view().connection.status,
            "exported",
            "byte export failure must not hide connection receipt"
        );
        assert!(failed.view().error.unwrap().contains("diagnostic export"));
        failed.finish_with(|_, _| panic!("failed export must not retry"));
    }

    #[test]
    fn connection_export_failure_is_independent_and_preflight_never_overwrites() {
        let dir = directory();
        let d = NativeDiagnostics::create(&dir).unwrap();
        drop(d.connection_file.lock().unwrap().take());
        d.finish();
        assert_eq!(d.view().status, "exported");
        assert_eq!(d.view().connection.status, "exportFailed");
        assert!(d.view().connection.error.is_some());
        let dir = directory();
        std::fs::write(dir.join("connection.diag"), b"user-owned existing evidence").unwrap();
        assert!(NativeDiagnostics::create(&dir).is_err());
        assert_eq!(
            std::fs::read(dir.join("connection.diag")).unwrap(),
            b"user-owned existing evidence"
        );
    }
}

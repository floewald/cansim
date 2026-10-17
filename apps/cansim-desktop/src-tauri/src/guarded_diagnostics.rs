//! Optional original-I/O prefix. Never source health, audit or TX authority.
use cansim_esp32_serial::{CaptureLimits, CaptureSnapshot, DiagnosticCapture};
use serde::Serialize;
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
    path: String,
    pub(crate) status: &'static str,
    max_events: usize,
    max_bytes: usize,
    max_us: u64,
    pub(crate) retained_events: Option<usize>,
    retained_bytes: Option<usize>,
    truncation: Option<String>,
    error: Option<String>,
}
pub(crate) struct NativeDiagnostics {
    capture: DiagnosticCapture,
    file: Mutex<Option<File>>,
    attempted: AtomicBool,
    report: Mutex<DiagnosticReport>,
    path: String,
}
impl NativeDiagnostics {
    pub(crate) fn create(directory: &Path) -> Result<Self, String> {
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
        let path = path.to_string_lossy().into_owned();
        Ok(Self {
            capture: DiagnosticCapture::new(
                CaptureLimits::new(4096, 65536, 30_000_000).expect("fixed diagnostic bounds"),
            ),
            file: Mutex::new(Some(file)),
            attempted: AtomicBool::new(false),
            report: Mutex::new(Self::report(&path, "collecting")),
            path,
        })
    }
    fn report(path: &str, status: &'static str) -> DiagnosticReport {
        DiagnosticReport {
            path: path.into(),
            status,
            max_events: 4096,
            max_bytes: 65536,
            max_us: 30_000_000,
            retained_events: None,
            retained_bytes: None,
            truncation: None,
            error: None,
        }
    }
    pub(crate) fn capture(&self) -> DiagnosticCapture {
        self.capture.clone()
    }
    // Poll only the small receipt, never copy the original prefix while live.
    pub(crate) fn view(&self) -> DiagnosticReport {
        self.report.lock().map(|r| r.clone()).unwrap_or_else(|_| {
            let mut r = Self::report(&self.path, "unavailable");
            r.error = Some("diagnostic report unavailable; no completeness claim".into());
            r
        })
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
        let mut report = Self::report(&self.path, "exporting");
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
        assert_eq!(d.view().status, "exported");
        assert_eq!(d.view().retained_events, Some(3));
        let mut contract = serde_json::json!({"collecting":collecting, "exported":d.view()});
        contract["collecting"]["path"] = serde_json::json!("<private-attempt>/serial.diag");
        contract["exported"]["path"] = serde_json::json!("<private-attempt>/serial.diag");
        assert_eq!(
            contract,
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../tests/fixtures/guarded-v2-diagnostics.json"
            ))
            .unwrap()
        );
        d.finish();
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
        let dir = std::env::temp_dir().join(format!(
            "cansim-native-diag-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        dir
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
        assert!(failed.view().error.unwrap().contains("diagnostic export"));
        failed.finish_with(|_, _| panic!("failed export must not retry"));
    }
}

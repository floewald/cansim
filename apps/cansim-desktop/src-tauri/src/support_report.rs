//! Explicit local support export. No transport, lifecycle or authority actions.

use crate::connection_diagnostics::{AppIdentity, ConnectionSnapshot, app_identity};
use crate::guarded_diagnostics::DiagnosticSummary;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};

const MAX_SERIAL_BYTES: usize = 512 * 1024;
const MAX_ERROR_BYTES: usize = 1024;
const MAX_REPORT_BYTES: usize = 1024 * 1024;

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ReportOptions {
    #[serde(default)]
    pub(crate) include_serial_log: bool,
    #[serde(default)]
    pub(crate) include_error_details: bool,
}
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttemptSummary {
    pub(crate) id: String,
    pub(crate) phase: &'static str,
    pub(crate) source_state: Option<String>,
    pub(crate) capture_stop_confirmed: Option<bool>,
    pub(crate) omitted_records: Option<String>,
    pub(crate) omitted_bytes: Option<String>,
    pub(crate) error_present: bool,
    pub(crate) status_unavailable: bool,
    pub(crate) audit_finished: bool,
    pub(crate) audit_finish_attempted: bool,
    pub(crate) recording: Option<RecordingSummary>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RecordingSummary {
    pub(crate) submitted: String,
    pub(crate) acknowledged: String,
    pub(crate) finished: bool,
    pub(crate) closed: bool,
    pub(crate) admission_closed: bool,
    pub(crate) finish_attempted: bool,
    pub(crate) failure_present: bool,
    pub(crate) limit_reason: Option<String>,
}
#[derive(Default)]
pub(crate) struct ErrorDetails {
    pub(crate) primary: Option<String>,
    pub(crate) storage: Option<String>,
    pub(crate) command: Option<String>,
    pub(crate) truncated: bool,
}
impl ErrorDetails {
    pub(crate) fn copy(
        primary: Option<&str>,
        storage: Option<&str>,
        command: Option<&str>,
    ) -> Self {
        Self {
            primary: primary.map(bounded_error),
            storage: storage.map(bounded_error),
            command: command.map(bounded_error),
            truncated: [primary, storage, command]
                .iter()
                .any(|s| s.is_some_and(|s| s.len() > MAX_ERROR_BYTES)),
        }
    }
}
pub(crate) struct ReportSource {
    pub(crate) attempt: AttemptSummary,
    pub(crate) diagnostics: Option<DiagnosticSummary>,
    pub(crate) connection: Option<ConnectionSnapshot>,
    // Resolved only by the native owned-attempt registry, never a UI path.
    pub(crate) serial_path: Option<PathBuf>,
    pub(crate) errors: ErrorDetails,
}
pub(crate) fn bounded_error(s: &str) -> String {
    let mut end = s.len().min(MAX_ERROR_BYTES);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_owned()
}
#[derive(Serialize)]
struct BoundedErrors {
    primary: Option<String>,
    storage: Option<String>,
    command: Option<String>,
    truncated: bool,
}
impl From<&ErrorDetails> for BoundedErrors {
    fn from(v: &ErrorDetails) -> Self {
        let bounded = |s: &Option<String>| s.as_deref().map(bounded_error);
        Self {
            primary: bounded(&v.primary),
            storage: bounded(&v.storage),
            command: bounded(&v.command),
            truncated: v.truncated
                || [&v.primary, &v.storage, &v.command]
                    .iter()
                    .any(|s| s.as_ref().is_some_and(|s| s.len() > MAX_ERROR_BYTES)),
        }
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Attachment {
    status: &'static str,
    max_bytes: usize,
    bytes: Option<usize>,
    text: Option<String>,
}
impl Attachment {
    fn status(status: &'static str) -> Self {
        Self {
            status,
            max_bytes: MAX_SERIAL_BYTES,
            bytes: None,
            text: None,
        }
    }
}
fn serial_attachment(source: &ReportSource, requested: bool) -> Attachment {
    if !requested {
        return Attachment::status("notRequested");
    }
    let Some(path) = &source.serial_path else {
        return Attachment::status("unavailable");
    };
    let metadata = match fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_file() => m,
        Ok(_) => return Attachment::status("notRegularFile"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Attachment::status("missing"),
        Err(_) => return Attachment::status("readFailed"),
    };
    if metadata.len() > MAX_SERIAL_BYTES as u64 {
        return Attachment::status("tooLarge");
    }
    let file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return Attachment::status("readFailed"),
    };
    // Check the opened handle too; this is not a hostile-filesystem race guarantee.
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Attachment::status("notRegularFile");
    }
    let mut bytes = Vec::new();
    if file
        .take(MAX_SERIAL_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .is_err()
    {
        return Attachment::status("readFailed");
    }
    if bytes.len() > MAX_SERIAL_BYTES {
        return Attachment::status("tooLarge");
    }
    let count = bytes.len();
    match String::from_utf8(bytes) {
        Ok(text) => Attachment {
            status: "included",
            max_bytes: MAX_SERIAL_BYTES,
            bytes: Some(count),
            text: Some(text),
        },
        Err(_) => Attachment::status("invalidUtf8"),
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SupportReport<'a> {
    schema: &'static str,
    app: AppIdentity,
    attempt: &'a AttemptSummary,
    firmware_identity: &'static str,
    diagnostic_status: &'a Option<DiagnosticSummary>,
    connection_lifecycle: &'a Option<ConnectionSnapshot>,
    attachment_choices: ReportOptions,
    serial_log: Attachment,
    error_details: Option<BoundedErrors>,
    excluded: [&'static str; 5],
    limits: ReportLimits,
    scope: &'static str,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReportLimits {
    report_bytes: usize,
    serial_bytes: usize,
    error_detail_bytes: usize,
}
struct Capped(Vec<u8>);
impl Write for Capped {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if b.len() > MAX_REPORT_BYTES.saturating_sub(self.0.len()) {
            return Err(std::io::ErrorKind::FileTooLarge.into());
        }
        self.0.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn encode(report: &SupportReport<'_>) -> Result<Vec<u8>, ()> {
    let mut output = Capped(Vec::new());
    serde_json::to_writer_pretty(&mut output, report).map_err(|_| ())?;
    Ok(output.0)
}
fn report_bytes(
    source: &ReportSource,
    options: ReportOptions,
) -> Result<(Vec<u8>, &'static str), String> {
    let suffix = source
        .attempt
        .id
        .strip_prefix("guarded-v2-")
        .ok_or("invalid report attempt")?;
    if !suffix
        .parse::<u64>()
        .is_ok_and(|i| i > 0 && i.to_string() == suffix)
    {
        return Err("invalid report attempt".into());
    }
    let mut report = SupportReport {
        schema: "cansim-local-support-v1",
        app: app_identity(),
        attempt: &source.attempt,
        firmware_identity: "unverified",
        diagnostic_status: &source.diagnostics,
        connection_lifecycle: &source.connection,
        attachment_choices: options,
        serial_log: serial_attachment(source, options.include_serial_log),
        error_details: options
            .include_error_details
            .then(|| BoundedErrors::from(&source.errors)),
        excluded: [
            "trace files",
            "command audit files",
            "environment and arguments",
            "OS dumps",
            "automatic upload",
        ],
        limits: ReportLimits {
            report_bytes: MAX_REPORT_BYTES,
            serial_bytes: MAX_SERIAL_BYTES,
            error_detail_bytes: MAX_ERROR_BYTES,
        },
        scope: "Closed owned-attempt status snapshot; not a crash dump, firmware attestation or proof of complete bus capture. Default metadata omits endpoint/path fields; requested sensitive attachments are unredacted and may contain paths or payloads.",
    };
    match encode(&report) {
        Ok(bytes) => Ok((bytes, report.serial_log.status)),
        Err(()) if report.serial_log.status == "included" => {
            report.serial_log = Attachment::status("reportBudgetExceeded");
            encode(&report)
                .map(|bytes| (bytes, report.serial_log.status))
                .map_err(|_| "support metadata exceeds report budget".into())
        }
        Err(()) => Err("support metadata exceeds report budget".into()),
    }
}
pub(crate) fn write_report(
    source: &ReportSource,
    output: &Path,
    options: ReportOptions,
) -> Result<&'static str, String> {
    write_report_with(source, output, options, |mut file, bytes| {
        file.write_all(bytes)?;
        file.sync_all()
    })
}
fn write_report_with(
    source: &ReportSource,
    output: &Path,
    options: ReportOptions,
    persist: impl FnOnce(File, &[u8]) -> std::io::Result<()>,
) -> Result<&'static str, String> {
    let (bytes, status) = report_bytes(source, options)?;
    let mut open = OpenOptions::new();
    open.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        open.mode(0o600);
    }
    let file = open
        .open(output)
        .map_err(|_| "could not create new support report; existing output is never overwritten")?;
    persist(file, &bytes)
        .map(|()| status)
        .map_err(|_| "support report write/sync failed; partial output may remain".into())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExportReceipt {
    attempt_id: String,
    pub(crate) path: String,
    serial_log_status: &'static str,
}
pub(crate) fn export_owned(
    state: &crate::guarded_v2::NativeGuardedV2,
    id: &str,
    directory: &Path,
    options: ReportOptions,
) -> Result<ExportReceipt, String> {
    let source = state.support_source(id)?; // Workspace lock is released on return.
    match fs::symlink_metadata(directory) {
        Ok(m) if m.file_type().is_dir() => (),
        Ok(_) => return Err("support-report directory must not be a symlink or file".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let mut builder = fs::DirBuilder::new();
            builder.recursive(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            builder
                .create(directory)
                .map_err(|_| "could not create private support-report directory")?;
        }
        Err(_) => return Err("could not inspect support-report directory".into()),
    }
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| "support clock unavailable")?
        .as_nanos();
    let output = directory.join(format!(
        "support-{}-{time:x}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    // Status comes from the actual persisted report, not the requested option.
    let status = write_report(&source, &output, options)?;
    Ok(ExportReceipt {
        attempt_id: id.into(),
        path: output.to_string_lossy().into_owned(),
        serial_log_status: status,
    })
}

#[tauri::command]
pub(crate) async fn export_guarded_v2_support_report(
    app: tauri::AppHandle,
    attempt_id: String,
    options: ReportOptions,
) -> Result<ExportReceipt, String> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || {
        let directory = app
            .path()
            .app_local_data_dir()
            .map_err(|_| "support-report location unavailable")?
            .join("support-reports");
        export_owned(
            &app.state::<crate::guarded_v2::NativeGuardedV2>(),
            &attempt_id,
            &directory,
            options,
        )
    })
    .await
    .map_err(|_| "support-report worker failed; export status uncertain")?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let p = std::env::temp_dir().join(format!(
                "cansim-support-{}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&p).unwrap();
            Self(p)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn source(f: &Fixture) -> ReportSource {
        let log = f.0.join("serial.diag");
        fs::write(&log, b"private UART bytes 010203; path /private/user\n").unwrap();
        ReportSource {
            attempt: AttemptSummary {
                id: "guarded-v2-1".into(),
                phase: "setupFailed",
                error_present: true,
                ..AttemptSummary::default()
            },
            diagnostics: None,
            connection: None,
            serial_path: Some(log),
            errors: ErrorDetails {
                primary: Some("open failed /private/user SECRET".into()),
                ..ErrorDetails::default()
            },
        }
    }
    fn read(f: &Fixture, name: &str) -> serde_json::Value {
        serde_json::from_slice(&fs::read(f.0.join(name)).unwrap()).unwrap()
    }
    #[test]
    fn support_report_accepts_non_reused_attempt_sequence_and_rejects_noncanonical_ids() {
        let f = Fixture::new();
        let mut s = source(&f);
        s.attempt.id = "guarded-v2-9".into();
        assert!(report_bytes(&s, ReportOptions::default()).is_ok());
        for id in ["guarded-v2-0", "guarded-v2-01", "guarded-v2-../9"] {
            s.attempt.id = id.into();
            assert!(report_bytes(&s, ReportOptions::default()).is_err());
        }
    }
    #[test]
    fn support_report_default_is_allowlisted_and_sensitive_choices_are_explicit() {
        let f = Fixture::new();
        let s = source(&f);
        write_report(&s, &f.0.join("default.json"), ReportOptions::default()).unwrap();
        let v = read(&f, "default.json");
        let text = v.to_string();
        assert_eq!(v["schema"], "cansim-local-support-v1");
        assert_eq!(v["attempt"]["errorPresent"], true);
        assert_eq!(v["serialLog"]["status"], "notRequested");
        assert!(v["errorDetails"].is_null());
        for secret in ["SECRET", "/private/user", "010203", "serial.diag"] {
            assert!(!text.contains(secret));
        }
        write_report(
            &s,
            &f.0.join("explicit.json"),
            ReportOptions {
                include_serial_log: true,
                include_error_details: true,
            },
        )
        .unwrap();
        let v = read(&f, "explicit.json");
        assert_eq!(v["serialLog"]["status"], "included");
        assert_eq!(
            v["serialLog"]["text"],
            fs::read_to_string(s.serial_path.as_ref().unwrap()).unwrap()
        );
        assert!(
            v["errorDetails"]["primary"]
                .as_str()
                .unwrap()
                .contains("SECRET")
        );
        assert_eq!(v["firmwareIdentity"], "unverified");
    }
    #[test]
    fn support_report_bounds_attachments_errors_and_never_overwrites() {
        let f = Fixture::new();
        let mut s = source(&f);
        fs::write(
            s.serial_path.as_ref().unwrap(),
            vec![b'a'; MAX_SERIAL_BYTES + 1],
        )
        .unwrap();
        s.errors.primary = Some("é".repeat(2000));
        let opts = ReportOptions {
            include_serial_log: true,
            include_error_details: true,
        };
        write_report(&s, &f.0.join("large.json"), opts).unwrap();
        let v = read(&f, "large.json");
        assert_eq!(v["serialLog"]["status"], "tooLarge");
        assert!(v["errorDetails"]["primary"].as_str().unwrap().len() <= MAX_ERROR_BYTES);
        assert_eq!(v["errorDetails"]["truncated"], true);
        let before = fs::read(f.0.join("large.json")).unwrap();
        assert!(write_report(&s, &f.0.join("large.json"), opts).is_err());
        assert_eq!(fs::read(f.0.join("large.json")).unwrap(), before);
        // Escaped bytes can fit the input cap while exceeding the JSON budget.
        fs::write(s.serial_path.as_ref().unwrap(), vec![0u8; MAX_SERIAL_BYTES]).unwrap();
        write_report(&s, &f.0.join("budget.json"), opts).unwrap();
        assert_eq!(
            read(&f, "budget.json")["serialLog"]["status"],
            "reportBudgetExceeded"
        );
        assert!(fs::metadata(f.0.join("budget.json")).unwrap().len() <= MAX_REPORT_BYTES as u64);
    }
    #[test]
    fn support_report_missing_invalid_and_failed_storage_leave_source_untouched() {
        let f = Fixture::new();
        let s = source(&f);
        let opts = ReportOptions {
            include_serial_log: true,
            ..ReportOptions::default()
        };
        fs::remove_file(s.serial_path.as_ref().unwrap()).unwrap();
        write_report(&s, &f.0.join("missing.json"), opts).unwrap();
        assert_eq!(read(&f, "missing.json")["serialLog"]["status"], "missing");
        fs::create_dir(s.serial_path.as_ref().unwrap()).unwrap();
        write_report(&s, &f.0.join("directory.json"), opts).unwrap();
        assert_eq!(
            read(&f, "directory.json")["serialLog"]["status"],
            "notRegularFile"
        );
        assert!(write_report(&s, &f.0.join("absent").join("report.json"), opts).is_err());
        assert!(
            write_report_with(&s, &f.0.join("failed.json"), opts, |mut file, bytes| {
                file.write_all(&bytes[..16])?;
                Err(std::io::ErrorKind::StorageFull.into())
            })
            .unwrap_err()
            .contains("partial output may remain")
        );
        assert_eq!(fs::metadata(f.0.join("failed.json")).unwrap().len(), 16);
        assert!(s.errors.primary.as_ref().unwrap().contains("SECRET"));
    }
    #[test]
    fn support_report_unknown_encoding_and_metadata_budget_are_explicit() {
        let f = Fixture::new();
        let mut s = source(&f);
        fs::write(s.serial_path.as_ref().unwrap(), [0xff, 0xfe]).unwrap();
        write_report(
            &s,
            &f.0.join("invalid.json"),
            ReportOptions {
                include_serial_log: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            read(&f, "invalid.json")["serialLog"]["status"],
            "invalidUtf8"
        );
        s.attempt.source_state = Some("x".repeat(MAX_REPORT_BYTES + 1));
        assert!(write_report(&s, &f.0.join("metadata.json"), Default::default()).is_err());
        assert!(!f.0.join("metadata.json").exists());
        assert!(
            serde_json::from_value::<ReportOptions>(serde_json::json!({"inputPath":"/unowned"}))
                .is_err()
        );
        assert!(
            serde_json::from_value::<ReportOptions>(serde_json::json!({"includeSerialLog":"true"}))
                .is_err()
        );
    }
    #[cfg(unix)]
    #[test]
    fn support_report_refuses_symlinks_and_uses_private_output() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let f = Fixture::new();
        let s = source(&f);
        let input = s.serial_path.as_ref().unwrap();
        fs::remove_file(input).unwrap();
        let secret = f.0.join("secret");
        fs::write(&secret, b"never copied").unwrap();
        symlink(&secret, input).unwrap();
        write_report(
            &s,
            &f.0.join("report.json"),
            ReportOptions {
                include_serial_log: true,
                ..ReportOptions::default()
            },
        )
        .unwrap();
        assert_eq!(
            read(&f, "report.json")["serialLog"]["status"],
            "notRegularFile"
        );
        assert_eq!(
            fs::metadata(f.0.join("report.json"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        symlink(&secret, f.0.join("output-link")).unwrap();
        assert!(write_report(&s, &f.0.join("output-link"), ReportOptions::default()).is_err());
        assert_eq!(fs::read(secret).unwrap(), b"never copied");
    }
}

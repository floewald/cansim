//! Explicit native binding of the existing audited worker. No command API yet.

use crate::gateway_lease::GatewayLeases;
use cansim_application::*;
use cansim_physical::{
    gateway_capture_admission_v2::CaptureAdmissionKindV2,
    gateway_evidence_payload_v2::EvidenceBodyV2, gateway_tx_payload_v2::TxScopeV2,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    hash::{BuildHasher, Hasher},
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::Manager;

struct NativePort(Box<dyn RxSessionV2Port + Send>);
impl RxSessionV2Port for NativePort {
    fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
        self.0.read(b)
    }
    fn write_frame(&mut self, b: &[u8]) -> Result<(), String> {
        self.0.write_frame(b)
    }
}
type Clock = Box<dyn FnMut() -> u64 + Send>;
type Worker = BackgroundGuardedMotorSessionV2Owner<NativePort, Clock>;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeGuardedRequest {
    port: String,
    profile: String,
    isolated_bench: bool,
    servo_disconnected: bool,
}
impl NativeGuardedRequest {
    fn validate(&self) -> Result<(), String> {
        if self.profile != "session-v2-guarded"
            || !self.isolated_bench
            || !self.servo_disconnected
            || self.port.is_empty()
            || self.port.len() > 256
            || self.port.trim() != self.port
            || self.port.chars().any(char::is_control)
        {
            return Err(
                "explicit guarded-v2 endpoint, isolated bench and disconnected servo required"
                    .into(),
            );
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeGuardedSnapshot {
    attempt_id: String,
    port: String,
    destination: String,
    operation: &'static str,
    connected: bool,
    joined: bool,
    source_state: Option<String>,
    capture_stop_confirmed: Option<bool>,
    source_omitted_records: Option<String>,
    source_omitted_bytes: Option<String>,
    receipt_kind: &'static str,
    armed: bool,
    disarm_confirmed: bool,
    audit_finished: bool,
    error: Option<String>,
    total_records: String,
    display_omitted: String,
    observations: Vec<NativeFrame>,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NativeFrame {
    record_index: String,
    identifier: String,
    extended: bool,
    frame_form: String,
    payload: Option<Vec<u8>>,
    device_time_us: String,
}
struct Attempt {
    port: String,
    destination: PathBuf,
    operation: &'static str,
    worker: Option<Worker>,
    handle: Option<GuardedMotorSessionV2Handle>,
    setup_records: Vec<RxSessionV2Record>,
    setup_receipt: Option<Box<RxSessionV2Receipt>>,
    joined: bool,
    audit_finished: bool,
    error: Option<String>,
}
#[derive(Default)]
pub struct NativeGuardedV2(Mutex<BTreeMap<String, Attempt>>);
fn nonce() -> [u8; 16] {
    // Correlation, not authentication or reusable transmit authority.
    let mut b = [0; 16];
    for half in b.chunks_exact_mut(8) {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write(b"native-guarded-v2");
        half.copy_from_slice(&h.finish().to_le_bytes());
    }
    if b == [0; 16] {
        b[0] = 1;
    }
    b
}
fn hex_nonce() -> String {
    nonce().iter().map(|b| format!("{b:02x}")).collect()
}
fn frame(record: &RxSessionV2Record, index: u64) -> Option<NativeFrame> {
    if let RxSessionV2Record::Admission(a) = record
        && let CaptureAdmissionKindV2::Evidence {
            value,
            concern: None,
        } = &a.classification
        && let EvidenceBodyV2::Frame { frame, .. } = &value.body
    {
        return Some(NativeFrame {
            record_index: index.to_string(),
            identifier: format!("0x{:03x}", frame.identifier().raw()),
            extended: frame.identifier().is_extended(),
            frame_form: format!("{:?}", frame.form()),
            payload: frame.payload().map(<[u8]>::to_vec),
            device_time_us: value.metadata.device_time_us.to_string(),
        });
    }
    None
}
impl Attempt {
    fn snapshot(&self, id: &str) -> Result<NativeGuardedSnapshot, String> {
        let page = self
            .handle
            .as_ref()
            .map(|h| h.page(None, 128))
            .transpose()?;
        let view = self.handle.as_ref().map(|h| h.snapshot()).transpose()?;
        let receipt = self
            .setup_receipt
            .as_deref()
            .or_else(|| self.worker.as_ref().and_then(|w| w.receipt()));
        let setup_records = receipt
            .map(|r| r.records.as_slice())
            .unwrap_or(&self.setup_records);
        let (total, omitted, observations) = if let Some(p) = page {
            (
                view.as_ref().unwrap().total_records,
                p.omitted_before_page,
                p.records
                    .iter()
                    .enumerate()
                    .filter_map(|(i, r)| frame(r, p.omitted_before_page + i as u64))
                    .collect(),
            )
        } else {
            let n = setup_records.len().saturating_sub(128);
            (
                setup_records.len() as u64,
                n as u64,
                setup_records
                    .iter()
                    .enumerate()
                    .skip(n)
                    .filter_map(|(i, r)| frame(r, i as u64))
                    .collect(),
            )
        };
        Ok(NativeGuardedSnapshot {
            attempt_id: id.into(),
            port: self.port.clone(),
            destination: self.destination.to_string_lossy().into_owned(),
            operation: self.operation,
            connected: view.as_ref().is_some_and(|v| !v.closed),
            joined: self.joined,
            source_state: view
                .as_ref()
                .and_then(|v| v.control.source_state.map(|s| format!("{s:?}")))
                .or_else(|| receipt.map(|r| format!("{:?}", r.state))),
            capture_stop_confirmed: receipt.map(|r| r.stop_confirmed),
            source_omitted_records: receipt.map(|r| r.omitted_records.to_string()),
            source_omitted_bytes: receipt.map(|r| r.omitted_bytes.to_string()),
            receipt_kind: if receipt.is_some() {
                "closedSourceReceipt"
            } else if view.is_some() {
                "backgroundView"
            } else {
                "setupPrefixOnly"
            },
            // A closed snapshot is historical and must never expose live permission.
            armed: view.as_ref().is_some_and(|v| !v.closed && v.control.armed),
            disarm_confirmed: view.as_ref().is_some_and(|v| v.control.disarm_confirmed),
            audit_finished: self.audit_finished,
            error: self.error.clone().or_else(|| {
                view.as_ref().and_then(|v| {
                    v.worker_failure
                        .clone()
                        .or(v.control.first_fault.clone())
                        .or(v.control.audit_failure.clone())
                })
            }),
            total_records: total.to_string(),
            display_omitted: omitted.to_string(),
            observations,
        })
    }
}
struct SetupFailure {
    message: String,
    records: Vec<RxSessionV2Record>,
    receipt: Option<Box<RxSessionV2Receipt>>,
}
impl From<String> for SetupFailure {
    fn from(message: String) -> Self {
        Self {
            message,
            records: vec![],
            receipt: None,
        }
    }
}
fn failed(rx: RxSessionV2Owner<NativePort, Clock>, message: String) -> SetupFailure {
    let receipt = rx.close();
    SetupFailure {
        message: receipt
            .first_fault
            .clone()
            .map_or_else(|| message.clone(), |f| format!("{message}: {f}")),
        records: vec![],
        receipt: Some(Box::new(receipt)),
    }
}
fn setup(
    registry: &ConnectionReservationRegistry,
    destination: &Path,
    nonce: [u8; 16],
    opener: impl FnOnce() -> Result<NativePort, String>,
) -> Result<Worker, SetupFailure> {
    // Preflight actual create-new storage BEFORE opening serial; successful
    // preflight is not a guarantee against later disk failure. Leave evidence.
    std::fs::create_dir_all(destination.parent().ok_or("missing parent".to_owned())?)
        .map_err(|e| e.to_string())?;
    std::fs::create_dir(destination).map_err(|e| e.to_string())?;
    let mut probe = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination.join("storage-preflight"))
        .map_err(|e| e.to_string())?;
    probe
        .write_all(b"guarded-v2 native setup; not command audit\n")
        .and_then(|_| probe.sync_all())
        .map_err(|e| e.to_string())?;
    drop(probe);
    let started = Instant::now();
    let clock: Clock =
        Box::new(move || u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX));
    let mut rx = RxSessionV2Owner::open_guarded_observer(
        registry,
        nonce,
        500000,
        RxSessionV2Limits::default(),
        opener,
        clock,
    )?;
    while rx.state() != RxSessionV2State::Capturing {
        if rx.state() == RxSessionV2State::Failed || started.elapsed() >= Duration::from_secs(3) {
            return Err(failed(
                rx,
                "capture handshake failed/deadline; no control requested".into(),
            ));
        }
        rx.poll();
        std::thread::sleep(Duration::from_millis(1));
    }
    let ready = rx.records().iter().find_map(|r| match r {
        RxSessionV2Record::Admission(a) => match a.classification {
            CaptureAdmissionKindV2::Ready {
                value,
                duplicate: false,
            } => Some(value),
            _ => None,
        },
        _ => None,
    });
    let Some(ready) = ready else {
        return Err(failed(rx, "matching Ready unavailable".into()));
    };
    let context = GuardedAuditContextV1 {
        run_id: crate::guarded_v2::nonce(),
        source: RxSessionV2ArchiveSource {
            origin: RxSessionV2ArchiveOrigin::LiveEsp32Gateway,
            adapter: 1,
            channel: 0,
        },
        scope: TxScopeV2 {
            identity: cansim_physical::gateway_session_payload_v2::CaptureIdentityV2 {
                boot: ready.proposal.boot,
                capture_epoch: ready.capture_epoch,
                nonce: ready.proposal.nonce,
            },
            configuration: ready.configuration,
        },
    };
    let sink = match GuardedAuditRecordingV1::create(destination.join("commands.audit"), context) {
        Ok(s) => s,
        Err(e) => return Err(failed(rx, format!("required audit create: {e}"))),
    };
    let audit = match GuardedAuditWorkerV1::start(32, sink) {
        Ok(a) => a,
        Err(e) => return Err(failed(rx, e)),
    };
    // Consuming attachment/spawn APIs return no receipt on failure. Preserve
    // the original handshake prefix, without inventing a closed whole receipt.
    let prefix = rx.records().to_vec();
    let owner = GuardedMotorSessionV2Owner::attach(rx, audit).map_err(|message| SetupFailure {
        message,
        records: prefix.clone(),
        receipt: None,
    })?;
    BackgroundGuardedMotorSessionV2Owner::start(owner, 128).map_err(|message| SetupFailure {
        message,
        records: prefix,
        receipt: None,
    })
}
impl NativeGuardedV2 {
    fn lock(&self) -> Result<std::sync::MutexGuard<'_, BTreeMap<String, Attempt>>, String> {
        self.0
            .lock()
            .map_err(|_| "native guarded workspace poisoned".into())
    }
    fn start_with(
        &self,
        leases: &GatewayLeases,
        settings: &RecordingStorageSettings,
        request: NativeGuardedRequest,
        opener: impl FnOnce() -> Result<NativePort, String>,
        nonce: [u8; 16],
    ) -> Result<NativeGuardedSnapshot, String> {
        request.validate()?;
        let id;
        let destination = settings
            .effective_directory()
            .join(format!("guarded-v2-{}", hex_nonce()));
        {
            let mut rows = self.lock()?;
            if rows.len() == 8 || rows.values().any(|r| !r.joined) {
                return Err(
                    "join the existing source first; maximum eight retained attempts".into(),
                );
            }
            id = format!("guarded-v2-{}", rows.len() + 1);
            rows.insert(
                id.clone(),
                Attempt {
                    port: request.port,
                    destination: destination.clone(),
                    operation: "starting",
                    worker: None,
                    handle: None,
                    setup_records: vec![],
                    setup_receipt: None,
                    joined: false,
                    audit_finished: false,
                    error: None,
                },
            );
        }
        // The slot remains visibly Starting, but no workspace lock spans I/O.
        let opened = setup(&leases.registry(), &destination, nonce, opener);
        let mut rows = self.lock()?;
        let row = rows.get_mut(&id).ok_or("native attempt missing")?;
        match opened {
            Ok(worker) => {
                row.handle = Some(worker.handle());
                row.worker = Some(worker);
                row.operation = "idle";
            }
            Err(f) => {
                row.error = Some(f.message);
                row.setup_records = f.records;
                row.setup_receipt = f.receipt;
                row.joined = true;
                row.operation = "setupFailed";
            }
        }
        row.snapshot(&id)
    }
    fn status(&self, id: &str) -> Result<NativeGuardedSnapshot, String> {
        self.lock()?
            .get(id)
            .ok_or("unknown guarded attempt")?
            .snapshot(id)
    }
    fn list(&self) -> Result<Vec<NativeGuardedSnapshot>, String> {
        self.lock()?.iter().map(|(id, r)| r.snapshot(id)).collect()
    }
    fn stop(&self, id: &str) -> Result<NativeGuardedSnapshot, String> {
        let rows = self.lock()?;
        let r = rows.get(id).ok_or("unknown guarded attempt")?;
        if r.operation != "idle" || r.joined {
            return Err("capture is busy or joined".into());
        }
        r.handle.as_ref().ok_or("no source")?.request_capture_stop();
        r.snapshot(id)
    }
    fn take_worker(
        &self,
        id: &str,
        operation: &'static str,
        require_join: bool,
    ) -> Result<Worker, String> {
        let mut rows = self.lock()?;
        let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
        if r.operation != "idle" || r.joined != require_join || (require_join && r.audit_finished) {
            return Err("guarded lifecycle action refused: busy, wrong order or repeated".into());
        }
        let w = r.worker.take().ok_or("no guarded worker")?;
        r.operation = operation;
        Ok(w)
    }
    fn close(&self, id: &str) -> Result<NativeGuardedSnapshot, String> {
        let mut worker = self.take_worker(id, "joining", false)?;
        let result = worker.close(); // Resource release only: never hidden Stop/Disarm.
        let mut rows = self.lock()?;
        let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
        r.joined = true;
        r.operation = "idle";
        r.error = r.error.clone().or(result.err());
        r.worker = Some(worker);
        r.snapshot(id)
    }
    fn finish(&self, id: &str) -> Result<NativeGuardedSnapshot, String> {
        let mut worker = self.take_worker(id, "finishingAudit", true)?;
        let result = worker.finish_audit();
        let mut rows = self.lock()?;
        let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
        r.operation = "idle";
        match result {
            Ok(s) => r.audit_finished = s.finished,
            Err(e) => {
                r.error.get_or_insert(e);
                r.operation = "auditFailed";
            }
        }
        r.worker = Some(worker);
        r.snapshot(id)
    }
}

#[tauri::command]
pub async fn start_guarded_v2_monitor(
    app: tauri::AppHandle,
    request: NativeGuardedRequest,
) -> Result<NativeGuardedSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        request.validate()?;
        let settings = crate::recording_settings::resolve_for_start(&app)?;
        let port = request.port.clone();
        app.state::<NativeGuardedV2>().start_with(
            &app.state::<crate::DesktopState>().gateway_leases,
            &settings,
            request,
            || {
                cansim_esp32_serial::open_session_v2_guarded_explicit(&port)
                    .map(|p| NativePort(Box::new(p)))
            },
            nonce(),
        )
    })
    .await
    .map_err(|e| format!("native guarded setup unavailable: {e}"))?
}
#[tauri::command]
pub fn list_guarded_v2_monitors(
    state: tauri::State<'_, NativeGuardedV2>,
) -> Result<Vec<NativeGuardedSnapshot>, String> {
    state.list()
}
#[tauri::command]
pub fn get_guarded_v2_monitor(
    state: tauri::State<'_, NativeGuardedV2>,
    attempt_id: String,
) -> Result<NativeGuardedSnapshot, String> {
    state.status(&attempt_id)
}
#[tauri::command]
pub fn stop_guarded_v2_capture(
    state: tauri::State<'_, NativeGuardedV2>,
    attempt_id: String,
) -> Result<NativeGuardedSnapshot, String> {
    state.stop(&attempt_id)
}
#[tauri::command]
pub async fn close_guarded_v2_monitor(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<NativeGuardedSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || app.state::<NativeGuardedV2>().close(&attempt_id))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn finish_guarded_v2_audit(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<NativeGuardedSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || app.state::<NativeGuardedV2>().finish(&attempt_id))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_esp32_serial::SessionV2GuardedSerial;
    use cansim_physical::{
        gateway_packet_v2::GatewayPacketV2Codec, gateway_session_payload_v2::SessionPayloadV2,
    };
    use std::{
        collections::VecDeque,
        io::{self, Read, Write},
        sync::{Arc, Mutex},
        time::Duration,
    };

    fn vector(text: &str, key: &str) -> Vec<u8> {
        text.lines()
            .find_map(|l| l.strip_prefix(&format!("{key} ")))
            .unwrap()
            .as_bytes()
            .chunks_exact(2)
            .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
            .collect()
    }
    #[derive(Default)]
    struct Peer {
        writes: Vec<SessionPayloadV2>,
        closed: bool,
        incoming: VecDeque<u8>,
        fail_read: bool,
        block: Option<(
            std::sync::mpsc::SyncSender<()>,
            std::sync::mpsc::Receiver<()>,
        )>,
    }
    struct Wire {
        peer: Arc<Mutex<Peer>>,
        queued: VecDeque<u8>,
        output: Vec<u8>,
    }
    impl Read for Wire {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            let block = self.peer.lock().unwrap().block.take();
            if let Some((entered, release)) = block {
                entered.send(()).unwrap();
                release.recv_timeout(Duration::from_secs(5)).unwrap();
            }
            {
                let mut p = self.peer.lock().unwrap();
                if p.fail_read {
                    return Err(io::ErrorKind::BrokenPipe.into());
                }
                if self.queued.is_empty() {
                    self.queued.extend(p.incoming.drain(..));
                }
            }
            let n = b.len().min(self.queued.len());
            for v in &mut b[..n] {
                *v = self.queued.pop_front().unwrap();
            }
            if n == 0 {
                Err(io::ErrorKind::TimedOut.into())
            } else {
                Ok(n)
            }
        }
    }
    impl Write for Wire {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            self.output.extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            let packet =
                GatewayPacketV2Codec::decode_framed(&std::mem::take(&mut self.output)).unwrap();
            // This peer deliberately cannot answer Arm/target/Disarm. Any such
            // write makes the native observation-only composition test fail.
            let control = SessionPayloadV2::decode(&packet).expect("capture control only");
            let text = include_str!("../../../../hil/fixtures/gateway-guarded-runtime-v2.hex");
            let reply = match control {
                SessionPayloadV2::Discover => vector(
                    include_str!("../../../../hil/fixtures/session-v2-rx-cli.hex"),
                    "read.0",
                ),
                SessionPayloadV2::Start(_) => vector(text, "mixed.0"),
                // Only one RX frame was emitted; the guarded-cycle Stop vector
                // follows TX results too and would contain the wrong horizon.
                SessionPayloadV2::Stop(_) => vector(
                    include_str!("../../../../hil/fixtures/session-v2-rx-cli.hex"),
                    "read.3",
                ),
                _ => panic!("unexpected native write"),
            };
            self.peer.lock().unwrap().writes.push(control);
            self.queued.extend(reply);
            Ok(())
        }
    }
    impl Drop for Wire {
        fn drop(&mut self) {
            self.peer.lock().unwrap().closed = true;
        }
    }
    fn request() -> NativeGuardedRequest {
        NativeGuardedRequest {
            port: "fake-endpoint".into(),
            profile: "session-v2-guarded".into(),
            isolated_bench: true,
            servo_disconnected: true,
        }
    }
    fn fixture() -> (std::path::PathBuf, RecordingStorageSettings) {
        let dir = std::env::temp_dir().join(format!("cansim-native-v2-{}", hex_nonce()));
        let settings = RecordingStorageSettings::resolve(&dir, None).unwrap();
        (dir, settings)
    }
    fn open(peer: Arc<Mutex<Peer>>) -> NativePort {
        NativePort(Box::new(SessionV2GuardedSerial::new(Wire {
            peer,
            queued: VecDeque::new(),
            output: vec![],
        })))
    }
    #[test]
    fn guarded_v2_preflight_and_shared_lease_refuse_before_opener() {
        let state = NativeGuardedV2::default();
        let leases = crate::gateway_lease::GatewayLeases::default();
        let (dir, settings) = fixture();
        let mut bad = request();
        bad.profile = "legacy-h2".into();
        assert!(
            state
                .start_with(
                    &leases,
                    &settings,
                    bad,
                    || panic!("must not open"),
                    [0x11; 16]
                )
                .is_err()
        );
        assert!(!dir.exists());
        let lease = leases.claim("legacy H2").unwrap();
        assert!(
            state
                .start_with(
                    &leases,
                    &settings,
                    request(),
                    || panic!("occupied"),
                    [0x11; 16]
                )
                .is_ok()
        );
        let rows = state.list().unwrap();
        assert!(rows[0].error.is_some());
        assert!(!rows[0].connected);
        drop(lease);
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn guarded_v2_real_transport_owner_and_audit_lifecycle_without_tx() {
        let state = NativeGuardedV2::default();
        let leases = crate::gateway_lease::GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let first = state
            .start_with(
                &leases,
                &settings,
                request(),
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        assert!(first.connected);
        assert!(!first.armed);
        assert_eq!(first.source_state.as_deref(), Some("Capturing"));
        assert!(leases.claim("H1 recording").is_err());
        assert!(
            state
                .start_with(
                    &leases,
                    &settings,
                    request(),
                    || panic!("second opener"),
                    [0x11; 16]
                )
                .is_err()
        );
        assert!(state.close("foreign").is_err());
        for _ in 0..3 {
            assert!(state.status(&first.attempt_id).unwrap().connected);
        }
        assert_eq!(
            peer.lock().unwrap().writes.len(),
            2,
            "passive reads cannot write/poll serial"
        );
        peer.lock().unwrap().incoming.extend(vector(
            include_str!("../../../../hil/fixtures/session-v2-rx-cli.hex"),
            "read.2",
        ));
        let mut observed = None;
        for _ in 0..1000 {
            let value = state.status(&first.attempt_id).unwrap();
            if !value.observations.is_empty() {
                observed = Some(value);
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let mut value =
            serde_json::to_value(observed.expect("native background admits C-produced CAN"))
                .unwrap();
        value["destination"] = serde_json::json!("/test-owned/guarded-v2-attempt");
        // Normalize only the test-owned random destination. All status, original
        // record identity, payload and device-time fields come from the producer.
        assert_eq!(
            value,
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../tests/fixtures/guarded-v2-native.json"
            ))
            .unwrap()
        );
        assert!(state.finish(&first.attempt_id).is_err());
        state.stop(&first.attempt_id).unwrap();
        for _ in 0..1000 {
            if !state.status(&first.attempt_id).unwrap().connected {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(leases.claim("still awaiting explicit join").is_err());
        let closed = state.close(&first.attempt_id).unwrap();
        assert!(closed.joined && !closed.connected);
        assert_eq!(closed.capture_stop_confirmed, Some(true));
        assert!(
            closed.error.is_none(),
            "clean source Stop must not be confused with resource-only closure: {:?}",
            closed.error
        );
        assert!(peer.lock().unwrap().closed);
        assert!(leases.claim("released after join").is_ok());
        assert!(state.close(&first.attempt_id).is_err());
        let finished = state.finish(&first.attempt_id).unwrap();
        assert!(finished.audit_finished);
        let reopened = open_guarded_audit_v1(
            std::path::Path::new(&finished.destination).join("commands.audit"),
        )
        .unwrap();
        assert!(
            !reopened
                .entries
                .iter()
                .any(|e| matches!(e, GuardedAuditEntryV1::Intent { .. })),
            "no intent or implicit Disarm"
        );
        assert_eq!(peer.lock().unwrap().writes.len(), 3);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_storage_failure_and_source_fault_retain_honest_state() {
        let state = NativeGuardedV2::default();
        let leases = crate::gateway_lease::GatewayLeases::default();
        let (dir, settings) = fixture();
        std::fs::write(&dir, b"not a directory").unwrap();
        let failed = state
            .start_with(
                &leases,
                &settings,
                request(),
                || panic!("storage must precede open"),
                [0x11; 16],
            )
            .unwrap();
        assert!(failed.joined && failed.error.is_some() && !failed.connected);
        assert!(!failed.audit_finished);
        assert!(state.finish(&failed.attempt_id).is_err());
        std::fs::remove_file(&dir).unwrap();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let live = state
            .start_with(
                &leases,
                &settings,
                request(),
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        peer.lock().unwrap().fail_read = true;
        for _ in 0..1000 {
            if !state.status(&live.attempt_id).unwrap().connected {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let fault = state.status(&live.attempt_id).unwrap();
        assert!(!fault.connected && fault.error.is_some() && !fault.joined);
        assert!(!fault.disarm_confirmed && !fault.armed);
        assert!(leases.claim("source failed but not joined").is_err());
        assert!(
            state.close(&failed.attempt_id).is_err(),
            "old failed attempt cannot join replacement"
        );
        state.close(&live.attempt_id).unwrap();
        assert!(leases.claim("source joined").is_ok());
        assert_eq!(
            peer.lock().unwrap().writes.len(),
            2,
            "fault/close cannot issue hidden Stop or Disarm"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_failed_handshake_retains_complete_receipt_not_just_prefix() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer {
            fail_read: true,
            ..Peer::default()
        }));
        let result = state
            .start_with(
                &leases,
                &settings,
                request(),
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        assert_eq!(result.receipt_kind, "closedSourceReceipt");
        assert_eq!(result.source_state.as_deref(), Some("Failed"));
        assert_eq!(result.capture_stop_confirmed, Some(false));
        assert_eq!(result.source_omitted_records.as_deref(), Some("0"));
        assert_eq!(result.source_omitted_bytes.as_deref(), Some("0"));
        let rows = state.lock().unwrap();
        let receipt = rows[&result.attempt_id].setup_receipt.as_ref().unwrap();
        assert!(!receipt.records.is_empty() && receipt.first_fault.is_some());
        assert!(peer.lock().unwrap().closed);
        assert!(leases.claim("failed setup source released").is_ok());
        drop(rows);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_blocked_source_join_does_not_block_passive_native_status() {
        use std::sync::mpsc;
        let state = Arc::new(NativeGuardedV2::default());
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let live = state
            .start_with(
                &leases,
                &settings,
                request(),
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        let (entered, waiting) = mpsc::sync_channel(1);
        let (release, continue_read) = mpsc::sync_channel(1);
        peer.lock().unwrap().block = Some((entered, continue_read));
        waiting.recv_timeout(Duration::from_secs(2)).unwrap();
        let other = state.clone();
        let id = live.attempt_id.clone();
        let closer = std::thread::spawn(move || other.close(&id));
        let other = state.clone();
        let id = live.attempt_id.clone();
        let (reply, received) = mpsc::sync_channel(1);
        let query = std::thread::spawn(move || {
            for _ in 0..1000 {
                let value = other.status(&id).unwrap();
                if value.operation == "joining" {
                    reply.send(value).unwrap();
                    return;
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        });
        let status = received.recv_timeout(Duration::from_secs(2));
        let held = leases.claim("blocked join still owns gateway").is_err();
        // Release before asserting, so a broken mutex implementation cannot
        // strand test threads/storage behind the deliberate external-I/O block.
        release.send(()).unwrap();
        query.join().unwrap();
        let closed = closer.join().unwrap().unwrap();
        assert_eq!(status.unwrap().operation, "joining");
        assert!(held);
        assert!(closed.joined && peer.lock().unwrap().closed);
        assert!(leases.claim("explicit join released").is_ok());
        let _ = std::fs::remove_dir_all(dir);
    }
}

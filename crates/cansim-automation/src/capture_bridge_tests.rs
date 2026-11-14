use serde_json::json;

use super::*;
use cansim_application::*;
use cansim_esp32_serial::{C5_RECEIVE_SETUP_PROVIDER, C5ReceiveSelection, C5ReceiveSetupProvider};
use cansim_physical::session_v3_recording::RxSessionV3ArchiveOrigin;
use std::{
    collections::VecDeque,
    sync::{Mutex, atomic::AtomicUsize, mpsc},
    thread,
    time::Instant,
};
struct Fixture {
    bytes: VecDeque<u8>,
    writes: usize,
}
fn fixture(name: &str) -> Vec<u8> {
    let text = include_str!("../../../hil/fixtures/c5-wire3-sdk-receive.hex");
    let hex = text
        .lines()
        .find_map(|l| {
            let (k, v) = l.split_once(' ')?;
            (k == name).then_some(v)
        })
        .unwrap();
    hex.as_bytes()
        .chunks_exact(2)
        .map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap())
        .collect()
}
impl RxSessionV3Port for Fixture {
    fn write_frame(&mut self, _: &[u8]) -> Result<(), String> {
        self.writes += 1;
        self.bytes.extend(match self.writes {
            1 => fixture("sdk_report"),
            2 => fixture("sdk_ready"),
            3 => [
                fixture("sdk_frame0"),
                fixture("sdk_frame1"),
                fixture("sdk_stopped"),
            ]
            .concat(),
            _ => panic!("no retry"),
        });
        Ok(())
    }
    fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
        let n = b.len().min(self.bytes.len());
        for x in &mut b[..n] {
            *x = self.bytes.pop_front().unwrap();
        }
        Ok(n)
    }
}
fn until(mut f: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(3);
    while !f() {
        assert!(Instant::now() < end);
        thread::sleep(Duration::from_millis(1));
    }
}

struct Provider {
    calls: Arc<AtomicUsize>,
    blocked: Mutex<Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>>,
    fail_open: bool,
}
impl CaptureSourceProvider for Provider {
    fn start(
        &self,
        target: &CanChannelBinding,
        registry: &ConnectionReservationRegistry,
        lifetime: Duration,
    ) -> Result<BackgroundRxSessionV3Owner, String> {
        let mut setup = CanHardwareSetup::default();
        setup
            .set(0, target.clone(), &[&C5ReceiveSetupProvider])
            .unwrap();
        let selected =
            C5ReceiveSelection::resolve(&setup, setup.revision(), target.network()).unwrap();
        let calls = self.calls.clone();
        let blocked = self.blocked.lock().unwrap().take();
        let fail = self.fail_open;
        let start = Instant::now();
        selected.start_with(
            registry,
            [0x11; 16],
            lifetime,
            move |endpoint| {
                assert_eq!(endpoint, "never-open-real-port");
                calls.fetch_add(1, Ordering::SeqCst);
                if let Some((entered, release)) = blocked {
                    entered.send(()).unwrap();
                    release.recv().unwrap();
                }
                if fail {
                    return Err("injected external open failure".into());
                }
                Ok(Fixture {
                    bytes: VecDeque::new(),
                    writes: 0,
                })
            },
            move || start.elapsed().as_micros() as u64,
        )
    }
}
fn definition(policy: PhysicalCapturePolicy) -> CaptureWorkspaceDefinition {
    CaptureWorkspaceDefinition::validate(
        "C5".into(),
        "Fixture capture".into(),
        CanChannelBinding::new_fd(
            "FD",
            C5_RECEIVE_SETUP_PROVIDER,
            "never-open-real-port",
            0,
            500000,
            2000000,
        )
        .unwrap(),
        policy,
        &[&C5ReceiveSetupProvider],
    )
    .unwrap()
}
fn prepared(
    blocked: Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>,
) -> (CaptureWorkspaceHost, crate::CaptureApi, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let provider = Arc::new(Provider {
        calls: calls.clone(),
        blocked: Mutex::new(blocked),
        fail_open: false,
    });
    let host = CaptureWorkspaceHost::new(ConnectionReservationRegistry::new(1).unwrap(), provider)
        .unwrap();
    let def = definition(PhysicalCapturePolicy::SelectedChannelUntilRevoked);
    let scope = host
        .install(host.client().snapshot().unwrap().scope, Some(def.clone()))
        .unwrap()
        .scope;
    host.enable(scope, &def, true).unwrap();
    let api = crate::CaptureApi::new(
        host.client(),
        std::env::temp_dir().join("cansim-capture-bridge-tests"),
        RxSessionV3ArchiveOrigin::SyntheticCFixture,
    )
    .unwrap();
    (host, api, calls)
}
fn args(value: Value) -> Box<RawValue> {
    RawValue::from_string(value.to_string()).unwrap()
}
fn start_args(api: &crate::CaptureApi) -> Box<RawValue> {
    let s = api.snapshot().unwrap();
    args(
        json!({"scope":s["scope"],"target":s["definition"]["target"],"attempt":s["next_attempt"],"lifetime_ms":5000}),
    )
}
fn attempt_args(api: &crate::CaptureApi) -> Value {
    let s = api.snapshot().unwrap();
    json!({"scope":s["scope"],"attempt":s["attempt"]["attempt"]})
}
#[test]
fn queued_bridge_start_refuses_after_connection_revoke_disable_or_replacement() {
    for action in 0..3 {
        let (host, mut api, calls) = prepared(None);
        let (entered, observed) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let wait = Mutex::new(wait);
        api.before_start = Some(Arc::new(move || {
            entered.send(()).unwrap();
            wait.lock().unwrap().recv().unwrap();
        }));
        let request = start_args(&api);
        let mut bridge = DesktopBridge::start_with_capture(
            Arc::new(Mutex::new(SharedVirtualWorkspace::default())),
            false,
            api.clone(),
            true,
        )
        .unwrap();
        let revocable = bridge.capture.as_ref().unwrap().clone();
        let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
        let result = thread::spawn(move || client.call_tool("cansim_capture_start", &request));
        observed.recv_timeout(Duration::from_secs(2)).unwrap();
        if action == 0 {
            let close = thread::spawn(move || bridge.close());
            // Wait for the exact revoke barrier, not a guessed scheduling delay.
            until(|| revocable.snapshot().is_err());
            release.send(()).unwrap();
            assert!(
                result.join().unwrap().unwrap()["isError"]
                    .as_bool()
                    .unwrap()
            );
            close.join().unwrap().unwrap();
        } else {
            let scope = host.client().snapshot().unwrap().scope;
            if action == 1 {
                host.disable(scope).unwrap();
            } else {
                host.install(scope, Some(definition(PhysicalCapturePolicy::ReadOnly)))
                    .unwrap();
            }
            release.send(()).unwrap();
            assert_eq!(result.join().unwrap().unwrap()["isError"], true);
            bridge.close().unwrap();
        }
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!(host.client().snapshot().unwrap().attempt.is_none());
    }
}
#[test]
fn bridge_revocation_after_admission_does_not_cancel_or_relabel_the_source() {
    let (entered, observed) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    let (host, api, calls) = prepared(Some((entered, wait)));
    let mut bridge = DesktopBridge::start_with_capture(
        Arc::new(Mutex::new(SharedVirtualWorkspace::default())),
        false,
        api.clone(),
        true,
    )
    .unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    assert_eq!(
        client
            .call_tool("cansim_capture_start", &start_args(&api))
            .unwrap()["isError"],
        false
    );
    observed.recv_timeout(Duration::from_secs(2)).unwrap();
    let before = host.client().snapshot().unwrap();
    bridge.close().unwrap();
    let after = host.client().snapshot().unwrap();
    assert_eq!(after.scope, before.scope);
    assert_eq!(after.grant, CaptureGrantState::Enabled);
    assert!(!after.attempt.unwrap().source.closed);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    host.shutdown(before.attempt.unwrap().attempt).unwrap();
    release.send(()).unwrap();
    until(|| host.client().snapshot().unwrap().attempt.unwrap().collected);
    assert!(
        !host
            .client()
            .snapshot()
            .unwrap()
            .attempt
            .unwrap()
            .stop_confirmed
    );
}
#[test]
fn actual_bridge_and_native_api_share_sdk_frames_stop_archive_and_release() {
    let (host, api, calls) = prepared(None);
    let mut bridge = DesktopBridge::start_with_capture(
        Arc::new(Mutex::new(SharedVirtualWorkspace::default())),
        false,
        api.clone(),
        true,
    )
    .unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let start = start_args(&api);
    assert_eq!(
        client.call_tool("cansim_capture_start", &start).unwrap()["isError"],
        false
    );
    assert_eq!(
        client.call_tool("cansim_capture_start", &start).unwrap()["isError"],
        true
    );
    until(|| api.snapshot().unwrap()["attempt"]["source"]["phase"] == "Capturing");
    assert_eq!(
        client
            .call_tool("cansim_capture_stop", &args(attempt_args(&api)))
            .unwrap()["isError"],
        false
    );
    until(|| api.snapshot().unwrap()["attempt"]["collected"] == true);
    let status = client
        .call_tool("cansim_capture_status", &args(json!({})))
        .unwrap();
    assert_eq!(status["structuredContent"], api.snapshot().unwrap());
    assert_eq!(
        status["structuredContent"]["attempt"]["stop_confirmed"],
        true
    );
    let mut page = attempt_args(&api);
    page["limit"] = json!(32);
    let rows = client
        .call_tool("cansim_capture_page", &args(page.clone()))
        .unwrap();
    let frames: Vec<_> = rows["structuredContent"]["records"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|r| r.get("frame"))
        .collect();
    assert_eq!(frames.len(), 2);
    assert!(
        rows["structuredContent"]["records"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r.get("frame").is_some())
            .all(|r| r["admitted"] == true)
    );
    let receipt = host.client().receipt(1).unwrap().unwrap();
    let mut rejected=receipt.records.iter().find(|r|matches!(r,RxSessionV3Record::Admission(a) if matches!(a.classification,cansim_physical::gateway_capture_admission_v3::CaptureAdmissionKindV3::Evidence{..}))).unwrap().clone();
    if let RxSessionV3Record::Admission(a) = &mut rejected
        && let cansim_physical::gateway_capture_admission_v3::CaptureAdmissionKindV3::Evidence {
            concern,
            ..
        } = &mut a.classification
    {
        *concern = Some(
            cansim_physical::gateway_capture_admission_v3::CaptureAdmissionFaultV3::SequenceGap {
                expected: 0,
                observed: 1,
            },
        );
    }
    let projected = crate::capture_runtime::record_json(&rejected);
    assert_eq!(projected["admitted"], false);
    assert!(
        projected.get("frame").is_some(),
        "rejected decoded frame remains evidence"
    );

    assert!(
        frames
            .iter()
            .all(|f| f["frame_form"] == "fd_data" && f["data"].as_array().unwrap().len() == 64)
    );
    assert!(serde_json::to_vec(&rows).unwrap().len() < MAX_REPLY_BYTES);
    page["limit"] = json!(33);
    assert_eq!(
        client
            .call_tool("cansim_capture_page", &args(page))
            .unwrap()["isError"],
        true
    );
    let request = args(attempt_args(&api));
    assert_eq!(
        client.call_tool("cansim_capture_export", &request).unwrap()["isError"],
        false
    );
    until(|| api.snapshot().unwrap()["attempt"]["export"]["state"] != "writing");
    let saved = api.snapshot().unwrap();
    assert_eq!(saved["attempt"]["export"]["state"], "complete");
    let path = std::path::PathBuf::from(saved["attempt"]["archive_path"].as_str().unwrap());
    let archive = open_rx_session_v3_archive(&path).unwrap();
    assert_eq!(
        archive.source.origin,
        RxSessionV3ArchiveOrigin::SyntheticCFixture
    );
    assert_eq!(archive.receipt.frames, 2);
    assert!(archive.receipt.stop_confirmed);
    assert_eq!(
        client
            .call_tool("cansim_capture_release", &request)
            .unwrap()["isError"],
        false
    );
    assert!(path.is_file());
    assert!(api.snapshot().unwrap()["attempt"].is_null());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    bridge.close().unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(path.parent().unwrap()).unwrap();
}

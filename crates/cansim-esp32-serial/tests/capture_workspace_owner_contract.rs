use cansim_application::*;
use cansim_esp32_serial::{C5_RECEIVE_SETUP_PROVIDER, C5ReceiveSelection, C5ReceiveSetupProvider};
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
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
    policy: PhysicalCapturePolicy,
    provider: Arc<Provider>,
    registry: ConnectionReservationRegistry,
) -> (
    CaptureWorkspaceHost,
    CaptureWorkspaceClient,
    CaptureWorkspaceSnapshot,
) {
    let host = CaptureWorkspaceHost::new(registry, provider).unwrap();
    let client = host.client();
    let def = definition(policy);
    let loaded = host
        .install(client.snapshot().unwrap().scope, Some(def.clone()))
        .unwrap();
    let enabled = host.enable(loaded.scope, &def, true).unwrap();
    (host, client, enabled)
}
fn good_provider() -> Arc<Provider> {
    Arc::new(Provider {
        calls: Arc::default(),
        blocked: Mutex::new(None),
        fail_open: false,
    })
}
fn request(s: &CaptureWorkspaceSnapshot) -> CaptureStartRequest {
    CaptureStartRequest {
        scope: s.scope,
        target: s.definition.as_ref().unwrap().target().clone(),
        attempt: s.next_attempt,
        lifetime: Duration::from_secs(5),
    }
}
fn finish(client: &CaptureWorkspaceClient, s: &CaptureWorkspaceSnapshot) {
    until(|| {
        client.snapshot().unwrap().attempt.unwrap().source.phase
            == Some(RxSessionV3State::Capturing)
    });
    client.stop(s.scope, s.next_attempt).unwrap();
    until(|| client.snapshot().unwrap().attempt.unwrap().collected);
    let receipt = client.receipt(s.next_attempt).unwrap().unwrap();
    assert!(receipt.stop_confirmed);
    assert_eq!(receipt.frames, 2);
}
#[test]
fn sdk_worker_receipt_export_release_and_multiple_explicit_captures_share_one_grant() {
    let provider = good_provider();
    let (_host, client, s) = prepared(
        PhysicalCapturePolicy::SelectedChannelUntilRevoked,
        provider.clone(),
        ConnectionReservationRegistry::new(1).unwrap(),
    );
    let started = client.start(request(&s)).unwrap();
    assert_eq!(
        started.attempt.as_ref().unwrap().definition,
        *s.definition.as_ref().unwrap()
    );
    assert!(client.release(s.next_attempt).is_err());
    assert!(client.start(request(&s)).is_err());
    finish(&client, &s);
    let original = client.receipt(s.next_attempt).unwrap().unwrap();
    assert!(
        !client
            .page(s.next_attempt, None, 256)
            .unwrap()
            .records
            .is_empty()
    );
    let path = std::env::temp_dir().join(format!(
        "capture-workspace-{}-{}.csrx",
        std::process::id(),
        s.scope.instance
    ));
    let source = cansim_physical::session_v3_recording::RxSessionV3ArchiveSource {
        origin: cansim_physical::session_v3_recording::RxSessionV3ArchiveOrigin::SyntheticCFixture,
        adapter: 1,
        channel: 0,
    };
    client.export(s.next_attempt, &path, source).unwrap();
    until(|| {
        client.snapshot().unwrap().attempt.unwrap().export != Some(RxSessionV3ExportStatus::Writing)
    });
    assert_eq!(
        client.snapshot().unwrap().attempt.unwrap().export,
        Some(RxSessionV3ExportStatus::Complete)
    );
    assert_eq!(
        open_rx_session_v3_archive(&path).unwrap().receipt,
        *original
    );
    std::fs::remove_file(path).unwrap();
    let next = client.release(s.next_attempt).unwrap();
    assert!(client.page(s.next_attempt, None, 1).is_err());
    assert!(client.start(request(&s)).is_err());
    client.start(request(&next)).unwrap();
    finish(&client, &next);
    assert_eq!(provider.calls.load(Ordering::SeqCst), 2);
    assert!(client.snapshot().unwrap().fault.is_none());
}
#[test]
fn single_use_grant_remains_consumed_and_slow_failed_export_never_changes_source_health() {
    let (_host, client, s) = prepared(
        PhysicalCapturePolicy::OneCapturePerApproval,
        good_provider(),
        ConnectionReservationRegistry::new(1).unwrap(),
    );
    client.start(request(&s)).unwrap();
    assert_eq!(
        client.snapshot().unwrap().grant,
        CaptureGrantState::Consumed
    );
    finish(&client, &s);
    let (send, recv) = mpsc::channel();
    client
        .export_with(s.next_attempt, move |_| {
            recv.recv().unwrap();
            Err("storage unavailable".into())
        })
        .unwrap();
    assert!(client.release(s.next_attempt).is_err());
    send.send(()).unwrap();
    until(|| {
        client.snapshot().unwrap().attempt.unwrap().export != Some(RxSessionV3ExportStatus::Writing)
    });
    let state = client.release(s.next_attempt).unwrap();
    assert_eq!(state.grant, CaptureGrantState::Consumed);
    assert!(state.fault.is_none());
    assert!(client.start(request(&state)).is_err());
}
#[test]
fn replacement_during_blocked_open_preserves_old_scope_lease_and_fault_until_review() {
    let (entered, observed) = mpsc::channel();
    let (release, blocked) = mpsc::channel();
    let provider = Arc::new(Provider {
        calls: Arc::default(),
        blocked: Mutex::new(Some((entered, blocked))),
        fail_open: false,
    });
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let (host, client, s) = prepared(
        PhysicalCapturePolicy::SelectedChannelUntilRevoked,
        provider.clone(),
        registry.clone(),
    );
    client.start(request(&s)).unwrap();
    observed.recv_timeout(Duration::from_secs(2)).unwrap();
    let replaced = host
        .install(
            s.scope,
            Some(definition(PhysicalCapturePolicy::OneCapturePerApproval)),
        )
        .unwrap();
    assert_eq!(
        replaced.attempt.as_ref().unwrap().definition,
        *s.definition.as_ref().unwrap()
    );
    assert_eq!(replaced.attempt.as_ref().unwrap().scope, s.scope);
    assert!(client.release(s.next_attempt).is_err());
    assert!(
        host.enable(replaced.scope, replaced.definition.as_ref().unwrap(), true)
            .is_err()
    );
    assert!(
        registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "other owner"
            )
            .is_err()
    );
    assert!(client.start(request(&s)).is_err());
    release.send(()).unwrap();
    until(|| client.snapshot().unwrap().attempt.unwrap().collected);
    let failed = client.snapshot().unwrap();
    assert_eq!(failed.grant, CaptureGrantState::Faulted);
    assert!(!failed.attempt.as_ref().unwrap().stop_confirmed);
    assert!(
        registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "other owner"
            )
            .is_ok()
    );
    let released = client.release(s.next_attempt).unwrap();
    let reloaded = host.install(released.scope, released.definition).unwrap();
    assert_eq!(reloaded.fault, failed.fault);
    let reviewed = host.review_fault(reloaded.scope, s.next_attempt).unwrap();
    assert_eq!(reviewed.grant, CaptureGrantState::Disabled);
    assert!(client.start(request(&reviewed)).is_err());
    assert_eq!(provider.calls.load(Ordering::SeqCst), 1);
}
#[test]
fn worker_open_failure_is_latched_and_disable_does_not_cancel_dispatched_capture() {
    let provider = Arc::new(Provider {
        calls: Arc::default(),
        blocked: Mutex::new(None),
        fail_open: true,
    });
    let (_host, client, s) = prepared(
        PhysicalCapturePolicy::OneCapturePerApproval,
        provider,
        ConnectionReservationRegistry::new(1).unwrap(),
    );
    client.start(request(&s)).unwrap();
    until(|| client.snapshot().unwrap().attempt.unwrap().collected);
    let failed = client.snapshot().unwrap();
    assert_eq!(
        failed.fault.unwrap().message,
        "injected external open failure"
    );
    assert!(client.start(request(&s)).is_err());

    let (host, client, s) = prepared(
        PhysicalCapturePolicy::SelectedChannelUntilRevoked,
        good_provider(),
        ConnectionReservationRegistry::new(1).unwrap(),
    );
    client.start(request(&s)).unwrap();
    until(|| {
        client.snapshot().unwrap().attempt.unwrap().source.phase
            == Some(RxSessionV3State::Capturing)
    });
    host.disable(s.scope).unwrap();
    let state = client.snapshot().unwrap();
    assert_eq!(state.grant, CaptureGrantState::Revoked);
    assert!(!state.attempt.unwrap().source.closed);
    assert!(client.stop(s.scope, s.next_attempt).is_err());
    host.shutdown(s.next_attempt).unwrap();
    until(|| client.snapshot().unwrap().attempt.unwrap().collected);
}

#[test]
fn production_capture_provider_rejects_unsupported_profile_before_source_open() {
    let provider = cansim_esp32_serial::C5CaptureSourceProvider;
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    // Wrong provider and channel are rejected before production code can open
    // this deliberately nonexistent endpoint. This is not a hardware test.
    for (key, channel) in [("unknown", 0), (C5_RECEIVE_SETUP_PROVIDER, 1)] {
        let target =
            CanChannelBinding::new_fd("FD", key, "never-open-real-port", channel, 500000, 2000000)
                .unwrap();
        assert!(
            provider
                .start(&target, &registry, Duration::from_secs(1))
                .is_err()
        );
    }
}

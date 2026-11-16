use cansim_application::*;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::time::Duration;

struct Provider(Arc<AtomicUsize>);
impl CanSetupProvider for Provider {
    fn provider_key(&self) -> &'static str {
        "test"
    }
    fn validate_intent(&self, _: &CanChannelBinding) -> Result<(), CanSetupError> {
        Ok(())
    }
}
impl CaptureSourceProvider for Provider {
    fn start(
        &self,
        _: &CanChannelBinding,
        _: &ConnectionReservationRegistry,
        _: Duration,
    ) -> Result<BackgroundRxSessionV3Owner, String> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Err("deliberate dispatch failure".into())
    }
}
fn definition(policy: PhysicalCapturePolicy) -> CaptureWorkspaceDefinition {
    CaptureWorkspaceDefinition::validate(
        "test".into(),
        "Test".into(),
        CanChannelBinding::new("CAN", "test", "never-open", 0, 500000).unwrap(),
        policy,
        &[&Provider(Arc::default())],
    )
    .unwrap()
}
fn make_host() -> (CaptureWorkspaceHost, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    (
        CaptureWorkspaceHost::new(
            ConnectionReservationRegistry::new(1).unwrap(),
            Arc::new(Provider(calls.clone())),
        )
        .unwrap(),
        calls,
    )
}
fn enable(host: &CaptureWorkspaceHost) -> CaptureWorkspaceSnapshot {
    let s = host.client().snapshot().unwrap();
    host.enable(s.scope, s.definition.as_ref().unwrap(), true)
        .unwrap()
}
fn request(s: &CaptureWorkspaceSnapshot) -> CaptureStartRequest {
    CaptureStartRequest {
        scope: s.scope,
        target: s.definition.as_ref().unwrap().target().clone(),
        attempt: s.next_attempt,
        lifetime: Duration::from_secs(1),
    }
}
#[test]
fn load_never_enables_and_failure_consumes_approval_across_reload() {
    let (host, calls) = make_host();
    let client = host.client();
    let def = definition(PhysicalCapturePolicy::OneCapturePerApproval);
    let s = host
        .install(client.snapshot().unwrap().scope, Some(def.clone()))
        .unwrap();
    assert_eq!(s.grant, CaptureGrantState::Disabled);
    assert!(client.start(request(&s)).is_err());
    assert!(host.enable(s.scope, &def, false).is_err());
    let enabled = enable(&host);
    assert!(client.start(request(&enabled)).is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(client.start(request(&enabled)).is_err());
    let failed = client.snapshot().unwrap();
    assert_eq!(failed.next_attempt, 2);
    assert_eq!(failed.grant, CaptureGrantState::Faulted);
    let fault = failed.fault.clone().unwrap();
    assert_eq!(fault.scope, enabled.scope);
    assert_eq!(fault.definition, def);
    let reloaded = host.install(failed.scope, Some(def.clone())).unwrap();
    assert_eq!(reloaded.fault, Some(fault.clone()));
    assert!(host.enable(reloaded.scope, &def, true).is_err());
    assert!(
        host.review_fault(reloaded.scope, fault.attempt + 1)
            .is_err()
    );
    let recovered = host.review_fault(reloaded.scope, fault.attempt).unwrap();
    assert_eq!(recovered.grant, CaptureGrantState::Disabled);
    assert!(client.start(request(&recovered)).is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}
#[test]
fn readonly_stale_review_wrong_target_and_bad_bounds_never_dispatch() {
    let (host, calls) = make_host();
    let client = host.client();
    let original = client.snapshot().unwrap();
    let readonly = definition(PhysicalCapturePolicy::ReadOnly);
    let s = host
        .install(original.scope, Some(readonly.clone()))
        .unwrap();
    assert!(host.enable(s.scope, &readonly, true).is_err());
    let def = definition(PhysicalCapturePolicy::SelectedChannelUntilRevoked);
    host.install(s.scope, Some(def.clone())).unwrap();
    assert!(host.enable(s.scope, &def, true).is_err());
    let enabled = enable(&host);
    let mut wrong = request(&enabled);
    wrong.target = CanChannelBinding::new("CAN", "test", "different", 0, 500000).unwrap();
    assert!(client.start(wrong).is_err());
    let mut invalid = request(&enabled);
    invalid.lifetime = Duration::ZERO;
    assert!(client.start(invalid).is_err());
    let disabled = host.disable(enabled.scope).unwrap();
    assert!(client.start(request(&enabled)).is_err());
    let again = enable(&host);
    assert_ne!(again.scope, enabled.scope);
    assert!(client.start(request(&disabled)).is_err());
    let (other, _) = make_host();
    assert!(other.install(again.scope, Some(def)).is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(client.snapshot().unwrap().next_attempt, 1);
}

#[test]
fn last_host_drop_revokes_even_when_a_client_retains_the_owner() {
    let (host, calls) = make_host();
    let client = host.client();
    host.install(
        client.snapshot().unwrap().scope,
        Some(definition(
            PhysicalCapturePolicy::SelectedChannelUntilRevoked,
        )),
    )
    .unwrap();
    let enabled = enable(&host);
    let other_host = host.clone();
    drop(host);
    assert_eq!(client.snapshot().unwrap().grant, CaptureGrantState::Enabled);
    drop(other_host);
    assert_eq!(client.snapshot().unwrap().grant, CaptureGrantState::Revoked);
    assert!(client.start(request(&enabled)).is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}
#[test]
fn concurrent_duplicate_and_revocation_have_at_most_one_admission() {
    for _ in 0..16 {
        let (host, calls) = make_host();
        let client = host.client();
        host.install(
            client.snapshot().unwrap().scope,
            Some(definition(
                PhysicalCapturePolicy::SelectedChannelUntilRevoked,
            )),
        )
        .unwrap();
        let s = enable(&host);
        let fence = Arc::new(std::sync::Barrier::new(4));
        let mut threads = Vec::new();
        for _ in 0..2 {
            let c = client.clone();
            let r = request(&s);
            let f = fence.clone();
            threads.push(std::thread::spawn(move || {
                f.wait();
                let _ = c.start(r);
            }));
        }
        let h = host.clone();
        let f = fence.clone();
        threads.push(std::thread::spawn(move || {
            f.wait();
            h.disable(s.scope).unwrap();
        }));
        fence.wait();
        for t in threads {
            t.join().unwrap();
        }
        assert!(calls.load(Ordering::SeqCst) <= 1);
        assert!(client.start(request(&s)).is_err());
    }
}

#[test]
fn connection_revocation_does_not_revoke_local_grant_or_allow_redelegation() {
    let (host, calls) = make_host();
    let local = host.client();
    host.install(
        local.snapshot().unwrap().scope,
        Some(definition(
            PhysicalCapturePolicy::SelectedChannelUntilRevoked,
        )),
    )
    .unwrap();
    let s = enable(&host);
    let connection = local.connection().unwrap();
    assert_eq!(connection.snapshot().unwrap().scope, s.scope);
    assert!(connection.connection().is_err());
    connection.revoke().unwrap();
    assert!(connection.snapshot().is_err());
    assert!(connection.start(request(&s)).is_err());
    assert_eq!(local.snapshot().unwrap().grant, CaptureGrantState::Enabled);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

fn recording_options() -> RxSessionV3RecordingOptions {
    RxSessionV3RecordingOptions {
        path: std::env::temp_dir().join("never-created-workspace-contract.csr3"),
        source: cansim_physical::session_v3_recording::RxSessionV3ArchiveSource {
            origin:
                cansim_physical::session_v3_recording::RxSessionV3ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
        max_bytes: 1024 * 1024,
        run_id: [1; 16],
    }
}

#[test]
fn recorded_admission_keeps_authority_and_bounds_and_consumes_failed_dispatch() {
    let (host, calls) = make_host();
    let client = host.client();
    let installed = host
        .install(
            client.snapshot().unwrap().scope,
            Some(definition(PhysicalCapturePolicy::OneCapturePerApproval)),
        )
        .unwrap();
    assert!(
        client
            .start_recorded(request(&installed), recording_options())
            .is_err()
    );
    let enabled = enable(&host);
    let mut invalid = recording_options();
    invalid.max_bytes = 0;
    assert!(client.start_recorded(request(&enabled), invalid).is_err());
    let mut too_long = request(&enabled);
    too_long.lifetime = Duration::from_secs(86401);
    assert!(
        client
            .start_recorded(too_long, recording_options())
            .is_err()
    );
    assert_eq!(client.snapshot().unwrap().next_attempt, 1);
    let remote = client.connection().unwrap();
    remote.revoke().unwrap();
    assert!(
        remote
            .start_recorded(request(&enabled), recording_options())
            .is_err()
    );
    let mut sustained = request(&enabled);
    sustained.lifetime = Duration::from_secs(30);
    let mut unsupported_duration = request(&enabled);
    unsupported_duration.lifetime = Duration::from_secs(31);
    assert!(
        client
            .start_recorded(unsupported_duration, recording_options())
            .unwrap_err()
            .contains("provider limit")
    );
    assert_eq!(client.snapshot().unwrap().next_attempt, 1);
    // A legacy provider must refuse, never fall back to finite mode.
    assert!(
        client
            .start_recorded(sustained, recording_options())
            .unwrap_err()
            .contains("recorded")
    );
    let failed = client.snapshot().unwrap();
    assert_eq!(failed.next_attempt, 2);
    assert_eq!(failed.grant, CaptureGrantState::Faulted);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(
        client
            .start_recorded(request(&enabled), recording_options())
            .is_err()
    );
}

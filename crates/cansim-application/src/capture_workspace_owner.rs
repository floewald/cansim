//! Shared physical capture authority. A host holds approval methods; clients do not.
use crate::{
    BackgroundRxSessionV3Owner, CanChannelBinding, CaptureWorkspaceDefinition,
    ConnectionReservationRegistry, PhysicalCapturePolicy, RxSessionV3CloseReason,
    RxSessionV3Closed, RxSessionV3ExportJob, RxSessionV3ExportStatus, RxSessionV3LiveCursor,
    RxSessionV3LivePage, RxSessionV3LiveSnapshot, RxSessionV3Receipt, RxSessionV3RecordingOptions,
};
use cansim_physical::session_v3_recording::RxSessionV3ArchiveSource;
use std::{
    path::Path,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};

static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(1);
fn s_limit(provider: &dyn CaptureSourceProvider) -> Duration {
    provider
        .recorded_lifetime_limit()
        .min(Duration::from_secs(86400))
}
/// Trusted host composition only. This method may validate/reserve/spawn, but
/// must perform no I/O or joins: its background factory owns all source I/O.
pub trait CaptureSourceProvider: Send + Sync {
    fn start(
        &self,
        target: &CanChannelBinding,
        registry: &ConnectionReservationRegistry,
        lifetime: Duration,
    ) -> Result<BackgroundRxSessionV3Owner, String>;
    /// Implemented firmware bound, not an operator grant or generic worker capacity.
    fn recorded_lifetime_limit(&self) -> Duration {
        Duration::from_secs(30)
    }
    /// Explicit opt-in; unsupported providers must not fall back to finite capture.
    fn start_recorded(
        &self,
        _target: &CanChannelBinding,
        _registry: &ConnectionReservationRegistry,
        _lifetime: Duration,
        _recording: RxSessionV3RecordingOptions,
    ) -> Result<BackgroundRxSessionV3Owner, String> {
        Err("provider does not support recorded capture".into())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaptureScope {
    pub instance: u64,
    pub revision: u64,
    pub grant_epoch: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureGrantState {
    Disabled,
    Enabled,
    Consumed,
    Revoked,
    Faulted,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptureFault {
    pub attempt: u64,
    pub scope: CaptureScope,
    pub definition: CaptureWorkspaceDefinition,
    pub message: String,
}
#[derive(Clone, Debug)]
pub struct CaptureAttemptSnapshot {
    pub attempt: u64,
    pub scope: CaptureScope,
    pub definition: CaptureWorkspaceDefinition,
    pub source: RxSessionV3LiveSnapshot,
    pub collected: bool,
    pub stop_confirmed: bool,
    pub export: Option<RxSessionV3ExportStatus>,
}
#[derive(Clone, Debug)]
pub struct CaptureWorkspaceSnapshot {
    pub recorded_lifetime_limit: Duration,
    pub scope: CaptureScope,
    pub definition: Option<CaptureWorkspaceDefinition>,
    pub grant: CaptureGrantState,
    pub next_attempt: u64,
    pub fault: Option<CaptureFault>,
    pub attempt: Option<CaptureAttemptSnapshot>,
}
#[derive(Clone, Debug)]
pub struct CaptureStartRequest {
    pub scope: CaptureScope,
    pub target: CanChannelBinding,
    pub attempt: u64,
    pub lifetime: Duration,
}
struct Attempt {
    ordinal: u64,
    scope: CaptureScope,
    definition: CaptureWorkspaceDefinition,
    worker: BackgroundRxSessionV3Owner,
    closed: Option<RxSessionV3Closed>,
    export: Option<RxSessionV3ExportJob>,
}
struct State {
    scope: CaptureScope,
    definition: Option<CaptureWorkspaceDefinition>,
    grant: CaptureGrantState,
    next_attempt: u64,
    fault: Option<CaptureFault>,
    attempt: Option<Attempt>,
    registry: ConnectionReservationRegistry,
    provider: Arc<dyn CaptureSourceProvider>,
}
impl State {
    fn exact(&self, scope: CaptureScope) -> Result<(), String> {
        if self.scope == scope {
            Ok(())
        } else {
            Err("stale capture workspace or grant scope".into())
        }
    }
    fn rotate(&mut self, grant: CaptureGrantState) -> Result<(), String> {
        self.scope.grant_epoch = self
            .scope
            .grant_epoch
            .checked_add(1)
            .ok_or("capture grant epoch exhausted")?;
        self.grant = if self.fault.is_some() {
            CaptureGrantState::Faulted
        } else {
            grant
        };
        Ok(())
    }
    fn latch(
        &mut self,
        attempt: u64,
        scope: CaptureScope,
        definition: CaptureWorkspaceDefinition,
        message: &str,
    ) {
        if self.fault.is_none() {
            // Bound external error text without splitting UTF-8.
            let mut end = message.len().min(256);
            while !message.is_char_boundary(end) {
                end -= 1;
            }
            self.fault = Some(CaptureFault {
                attempt,
                scope,
                definition,
                message: message[..end].into(),
            });
        }
        self.grant = CaptureGrantState::Faulted;
    }
    fn refresh(&mut self) -> Result<(), String> {
        let Some(a) = &mut self.attempt else {
            return Ok(());
        };
        let source = a.worker.handle().snapshot()?;
        a.closed = a.worker.collect()?;
        let fault = source.first_fault.or_else(|| {
            a.closed.as_ref().and_then(|c| {
                if c.error.is_none()
                    && (c.reason == RxSessionV3CloseReason::StopBeforeCapture
                        || c.summary
                            .as_ref()
                            .is_some_and(|r| r.stop_confirmed && r.first_fault.is_none())
                        || c.receipt
                            .as_ref()
                            .is_some_and(|r| r.stop_confirmed && r.first_fault.is_none()))
                {
                    None
                } else {
                    Some(c.error.clone().unwrap_or_else(|| {
                        "capture closed without confirmed Stop; explicit review required".into()
                    }))
                }
            })
        });
        let ordinal = a.ordinal;
        let scope = a.scope;
        let definition = a.definition.clone();
        if let Some(message) = fault {
            self.latch(ordinal, scope, definition, &message);
        }
        Ok(())
    }
    fn snapshot(&mut self) -> Result<CaptureWorkspaceSnapshot, String> {
        self.refresh()?;
        let attempt = self
            .attempt
            .as_ref()
            .map(|a| -> Result<_, String> {
                Ok(CaptureAttemptSnapshot {
                    attempt: a.ordinal,
                    scope: a.scope,
                    definition: a.definition.clone(),
                    source: a.worker.handle().snapshot()?,
                    collected: a.closed.is_some(),
                    stop_confirmed: a.closed.as_ref().is_some_and(|c| {
                        c.summary.as_ref().is_some_and(|r| r.stop_confirmed)
                            || c.receipt.as_ref().is_some_and(|r| r.stop_confirmed)
                    }),
                    export: a
                        .export
                        .as_ref()
                        .map(RxSessionV3ExportJob::status)
                        .transpose()?,
                })
            })
            .transpose()?;
        Ok(CaptureWorkspaceSnapshot {
            recorded_lifetime_limit: s_limit(self.provider.as_ref()),
            scope: self.scope,
            definition: self.definition.clone(),
            grant: self.grant,
            next_attempt: self.next_attempt,
            fault: self.fault.clone(),
            attempt,
        })
    }
    fn attempt_mut(&mut self, ordinal: u64) -> Result<&mut Attempt, String> {
        self.attempt
            .as_mut()
            .filter(|a| a.ordinal == ordinal)
            .ok_or_else(|| "unknown retained capture attempt".into())
    }
}
/// Only trusted native/operator composition receives this approval capability.
/// It is never derived from a saved document or a client-supplied boolean.
#[derive(Clone)]
pub struct CaptureWorkspaceHost(Arc<HostLifetime>);
struct HostLifetime {
    state: Arc<Mutex<State>>,
}
impl Drop for HostLifetime {
    fn drop(&mut self) {
        if let Ok(mut s) = self.state.lock() {
            // Remaining client handles cannot keep host approval alive at exit.
            s.grant = CaptureGrantState::Revoked;
            if let Some(a) = &s.attempt {
                a.worker.handle().request_shutdown();
            }
        }
    }
}
/// Structured operations shared by native and future public physical API tools.
/// No enable, replacement or fault-clear operation exists on this capability.
#[derive(Clone)]
pub struct CaptureWorkspaceClient {
    state: Arc<Mutex<State>>,
    lease: Option<Arc<AtomicBool>>,
}
fn lock(state: &Mutex<State>) -> Result<MutexGuard<'_, State>, String> {
    state
        .lock()
        .map_err(|_| "capture owner poisoned; no further admission".into())
}
impl CaptureWorkspaceHost {
    pub fn new(
        registry: ConnectionReservationRegistry,
        provider: Arc<dyn CaptureSourceProvider>,
    ) -> Result<Self, String> {
        let instance = NEXT_INSTANCE
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| "capture owner identity exhausted")?;
        Ok(Self(Arc::new(HostLifetime {
            state: Arc::new(Mutex::new(State {
                scope: CaptureScope {
                    instance,
                    revision: 0,
                    grant_epoch: 0,
                },
                definition: None,
                grant: CaptureGrantState::Disabled,
                next_attempt: 1,
                fault: None,
                attempt: None,
                registry,
                provider,
            })),
        })))
    }
    pub fn client(&self) -> CaptureWorkspaceClient {
        CaptureWorkspaceClient {
            state: self.0.state.clone(),
            lease: None,
        }
    }
    pub fn install(
        &self,
        scope: CaptureScope,
        definition: Option<CaptureWorkspaceDefinition>,
    ) -> Result<CaptureWorkspaceSnapshot, String> {
        let mut s = lock(&self.0.state)?;
        s.refresh()?;
        s.exact(scope)?;
        let revision = s
            .scope
            .revision
            .checked_add(1)
            .ok_or("capture workspace revision exhausted")?;
        s.rotate(CaptureGrantState::Disabled)?;
        if let Some(a) = &s.attempt {
            a.worker.handle().request_shutdown();
        }
        s.scope.revision = revision;
        s.definition = definition;
        s.snapshot()
    }
    pub fn enable(
        &self,
        scope: CaptureScope,
        reviewed: &CaptureWorkspaceDefinition,
        bench_confirmed: bool,
    ) -> Result<CaptureWorkspaceSnapshot, String> {
        let mut s = lock(&self.0.state)?;
        s.refresh()?;
        s.exact(scope)?;
        if !bench_confirmed || s.definition.as_ref() != Some(reviewed) {
            return Err("current operator bench and exact target review required".into());
        }
        if reviewed.policy() == PhysicalCapturePolicy::ReadOnly {
            return Err("read-only capture policy cannot enable access".into());
        }
        if s.fault.is_some() {
            return Err("review the retained capture fault before enabling".into());
        }
        if s.attempt.is_some() {
            return Err("release the collected capture before enabling another grant".into());
        }
        s.rotate(CaptureGrantState::Enabled)?;
        s.snapshot()
    }
    pub fn disable(&self, scope: CaptureScope) -> Result<CaptureWorkspaceSnapshot, String> {
        let mut s = lock(&self.0.state)?;
        s.exact(scope)?;
        s.rotate(CaptureGrantState::Revoked)?;
        // Revocation denies future operations, not work already dispatched.
        s.snapshot()
    }
    pub fn shutdown(&self, attempt: u64) -> Result<CaptureWorkspaceSnapshot, String> {
        let mut s = lock(&self.0.state)?;
        s.attempt_mut(attempt)?.worker.handle().request_shutdown();
        s.snapshot()
    }
    pub fn review_fault(
        &self,
        scope: CaptureScope,
        reviewed_attempt: u64,
    ) -> Result<CaptureWorkspaceSnapshot, String> {
        let mut s = lock(&self.0.state)?;
        s.refresh()?;
        s.exact(scope)?;
        if s.fault.as_ref().map(|f| f.attempt) != Some(reviewed_attempt) {
            return Err("exact retained fault review required".into());
        }
        // Release historical evidence first; refresh must not relatch it after review.
        if s.attempt.is_some() {
            return Err("collect and release failed capture evidence before review".into());
        }
        s.rotate(CaptureGrantState::Disabled)?;
        s.fault = None;
        s.grant = CaptureGrantState::Disabled;
        s.snapshot()
    }
}
impl CaptureWorkspaceClient {
    fn lock(&self) -> Result<MutexGuard<'_, State>, String> {
        let guard = lock(&self.state)?;
        if self
            .lease
            .as_ref()
            .is_some_and(|lease| !lease.load(Ordering::Acquire))
        {
            return Err("capture connection revoked".into());
        }
        Ok(guard)
    }
    /// Only an unleased host-local client can create a separately revocable
    /// connection. A remote connection cannot re-delegate around revocation.
    pub fn connection(&self) -> Result<Self, String> {
        let _guard = self.lock()?;
        if self.lease.is_some() {
            return Err("capture connection cannot delegate authority".into());
        }
        Ok(Self {
            state: self.state.clone(),
            lease: Some(Arc::new(AtomicBool::new(true))),
        })
    }
    pub fn revoke(&self) -> Result<(), String> {
        let lease = self
            .lease
            .as_ref()
            .ok_or("host-local capture client has no connection lease")?;
        let guard = lock(&self.state);
        // Even poison must fail closed. Normal revocation is serialized with
        // every admission; a waiter checks its lease after acquiring this lock.
        lease.store(false, Ordering::Release);
        guard.map(|_| ())
    }

    pub fn snapshot(&self) -> Result<CaptureWorkspaceSnapshot, String> {
        self.lock()?.snapshot()
    }
    pub fn start(&self, request: CaptureStartRequest) -> Result<CaptureWorkspaceSnapshot, String> {
        self.start_mode(request, None)
    }
    /// Paths/provenance are supplied by trusted host composition, never remote arguments.
    pub fn start_recorded(
        &self,
        request: CaptureStartRequest,
        recording: RxSessionV3RecordingOptions,
    ) -> Result<CaptureWorkspaceSnapshot, String> {
        recording.validate()?;
        self.start_mode(request, Some(recording))
    }
    fn start_mode(
        &self,
        request: CaptureStartRequest,
        recording: Option<RxSessionV3RecordingOptions>,
    ) -> Result<CaptureWorkspaceSnapshot, String> {
        let mut s = self.lock()?;
        s.refresh()?;
        s.exact(request.scope)?;
        let definition = s.definition.clone().ok_or("no capture workspace loaded")?;
        if s.grant != CaptureGrantState::Enabled || s.fault.is_some() {
            return Err("physical capture access is not enabled".into());
        }
        if definition.target() != &request.target {
            return Err("capture target differs from reviewed target".into());
        }
        if request.attempt != s.next_attempt {
            return Err("duplicate or stale capture attempt ordinal".into());
        }
        if s.attempt.is_some() {
            return Err("release the collected capture before starting another".into());
        }
        let maximum = if recording.is_some() {
            s_limit(s.provider.as_ref())
        } else {
            Duration::from_secs(30)
        };
        if request.lifetime < Duration::from_millis(1) || request.lifetime > maximum {
            return Err(format!(
                "capture lifetime exceeds provider limit: 1..{} ms",
                maximum.as_millis()
            ));
        }
        if recording
            .as_ref()
            .is_some_and(|r| r.source.channel != definition.target().channel())
        {
            return Err("recording channel differs from reviewed target".into());
        }
        let next = s
            .next_attempt
            .checked_add(1)
            .ok_or("capture attempt ordinal exhausted")?;
        s.next_attempt = next;
        if definition.policy() == PhysicalCapturePolicy::OneCapturePerApproval {
            s.grant = CaptureGrantState::Consumed;
        }
        // Admission, dispatch and handle installation are one serialized step.
        // The trusted provider only schedules; actual open/read/write occurs in
        // its worker. Replacement cannot miss a not-yet-installed worker handle.
        let started = match recording {
            Some(recording) => s.provider.start_recorded(
                definition.target(),
                &s.registry,
                request.lifetime,
                recording,
            ),
            None => s
                .provider
                .start(definition.target(), &s.registry, request.lifetime),
        };
        match started {
            Ok(worker) => {
                s.attempt = Some(Attempt {
                    ordinal: request.attempt,
                    scope: request.scope,
                    definition,
                    worker,
                    closed: None,
                    export: None,
                })
            }
            Err(error) => {
                s.latch(request.attempt, request.scope, definition, &error);
                return Err(error);
            }
        }
        s.snapshot()
    }
    pub fn stop(
        &self,
        scope: CaptureScope,
        attempt: u64,
    ) -> Result<CaptureWorkspaceSnapshot, String> {
        let mut s = self.lock()?;
        s.refresh()?;
        s.exact(scope)?;
        if !matches!(
            s.grant,
            CaptureGrantState::Enabled | CaptureGrantState::Consumed
        ) || s.fault.is_some()
        {
            return Err("capture Stop requires the admitted live grant".into());
        }
        let a = s.attempt_mut(attempt)?;
        if a.scope != scope {
            return Err("capture belongs to a different grant".into());
        }
        a.worker.handle().request_stop();
        s.snapshot()
    }
    pub fn page(
        &self,
        attempt: u64,
        cursor: Option<RxSessionV3LiveCursor>,
        limit: usize,
    ) -> Result<RxSessionV3LivePage, String> {
        self.lock()?
            .attempt_mut(attempt)?
            .worker
            .handle()
            .page(cursor, limit)
    }
    pub fn receipt(&self, attempt: u64) -> Result<Option<Arc<RxSessionV3Receipt>>, String> {
        let mut s = self.lock()?;
        s.refresh()?;
        Ok(s.attempt_mut(attempt)?
            .closed
            .as_ref()
            .and_then(|c| c.receipt.clone()))
    }
    pub fn export(
        &self,
        attempt: u64,
        path: impl AsRef<Path>,
        source: RxSessionV3ArchiveSource,
    ) -> Result<CaptureWorkspaceSnapshot, String> {
        let mut s = self.lock()?;
        s.refresh()?;
        let a = s.attempt_mut(attempt)?;
        a.export = Some(a.worker.export(path, source)?);
        s.snapshot()
    }
    pub fn export_with(
        &self,
        attempt: u64,
        writer: impl FnOnce(Arc<RxSessionV3Receipt>) -> Result<(), String> + Send + 'static,
    ) -> Result<CaptureWorkspaceSnapshot, String> {
        let mut s = self.lock()?;
        s.refresh()?;
        let a = s.attempt_mut(attempt)?;
        a.export = Some(a.worker.export_with(writer)?);
        s.snapshot()
    }
    /// Explicit removal of this owner's in-memory evidence only. Saved files
    /// are untouched; faults and monotonic ordinals survive release.
    pub fn release(&self, attempt: u64) -> Result<CaptureWorkspaceSnapshot, String> {
        let mut s = self.lock()?;
        s.refresh()?;
        let a = s.attempt_mut(attempt)?;
        if a.closed.is_none() {
            return Err("capture is not collected; release refused".into());
        }
        if a.worker
            .handle()
            .snapshot()?
            .recording
            .as_ref()
            .is_some_and(|r| !r.closed)
        {
            return Err("capture recording finalization pending; release refused".into());
        }
        if a.export
            .as_ref()
            .map(RxSessionV3ExportJob::status)
            .transpose()?
            == Some(RxSessionV3ExportStatus::Writing)
        {
            return Err("capture export pending; release refused".into());
        }
        s.attempt = None;
        s.snapshot()
    }
}

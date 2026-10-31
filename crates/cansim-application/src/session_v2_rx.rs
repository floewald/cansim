//! Finite, single-owner receive CLI coordinator. Not the guarded background
//! worker, a recorder, or an implicit v1→v2 protocol migration.
use crate::{ConnectionReservation, ConnectionReservationRegistry, ConnectionReservationTarget};
use cansim_physical::gateway_capture_admission_v2::{CaptureAdmissionKindV2, CaptureAdmissionV2};
use cansim_physical::gateway_evidence_payload_v2::EvidenceBodyV2;
use cansim_physical::gateway_packet_v2::{
    GatewayPacketV2, GatewayPacketV2Codec, GatewayPacketV2StreamDecoder,
};
use cansim_physical::gateway_session_payload_v2::{
    CaptureProposalV2, CaptureStateV2, DiscoveryReportV2, SessionPayloadV2,
};
pub use cansim_physical::session_v2_recording::{
    RxSessionV2Receipt, RxSessionV2Record, RxSessionV2State, RxSessionV2WriteOutcome,
};
use cansim_physical::{GatewayRequestId, HostReceiptTimeUs};
use std::sync::Arc;

#[path = "session_v2_guarded.rs"]
mod guarded;
pub use guarded::{
    GuardedMotorSessionV2Owner, GuardedMotorSessionV2Snapshot, GuardedMotorTargetPolicyV2,
};

/// Complete gateway envelopes; RX-only owners expose only capture control.
/// The explicitly attached guarded owner alone adds the fixed motor controls.
/// Zero read means bounded idle, not EOF; adapters must distinguish real close.
/// Any write/flush error means uncertain dispatch, never permission to retry.
pub trait RxSessionV2Port {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String>;
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, String>;
    /// Explicit optional historical inspection for a selected adapter profile.
    /// Caller must use the retained-source close seam and bound this operation.
    /// Normal close/Drop/background cleanup NEVER invokes it automatically.
    /// Results belong to a separate diagnostic attachment, not this receipt.
    fn inspect_first_fault(&mut self, _original: &RxSessionV2Receipt) {}
}
#[derive(Debug, Clone, Copy)]
pub struct RxSessionV2Limits {
    records: usize,
    bytes: usize,
}
impl Default for RxSessionV2Limits {
    fn default() -> Self {
        Self {
            records: 8192,
            bytes: 262144,
        }
    }
}
impl RxSessionV2Limits {
    pub fn new(records: usize, bytes: usize) -> Result<Self, String> {
        if !(1..=8192).contains(&records) || !(1..=262144).contains(&bytes) {
            return Err("retention outside 1..8192 records / 1..262144 bytes".into());
        }
        Ok(Self { records, bytes })
    }
}
pub struct RxSessionV2Owner<P: RxSessionV2Port, C: FnMut() -> u64> {
    port: Option<P>,
    _lease: Arc<ConnectionReservation>,
    clock: C,
    last_clock: Option<u64>,
    state: RxSessionV2State,
    nonce: [u8; 16],
    bitrate: u32,
    limits: RxSessionV2Limits,
    records: Vec<RxSessionV2Record>,
    bytes: usize,
    omitted_records: usize,
    omitted_bytes: usize,
    first_fault: Option<String>,
    frames: u64,
    report: Option<DiscoveryReportV2>,
    decoder: GatewayPacketV2StreamDecoder,
    pre_start_tail: bool,
    at_packet_boundary: bool,
    last_read_idle: bool,
    admission: Option<CaptureAdmissionV2>,
    waiting: Option<GatewayPacketV2>,
    first_dispatch: Option<u64>,
    attempts: u8,
    max_attempts: u8,
    observe_guarded_results: bool,
}
fn detail(text: impl Into<String>) -> String {
    let mut text = text.into();
    if text.len() > 256 {
        let mut n = 256;
        while !text.is_char_boundary(n) {
            n -= 1
        }
        text.truncate(n);
    }
    text
}
impl<P: RxSessionV2Port, C: FnMut() -> u64> RxSessionV2Owner<P, C> {
    /// Validate and reserve before invoking the opener. Callers share the app's
    /// registry; this is not an OS lock and does not establish endpoint identity.
    pub fn open(
        registry: &ConnectionReservationRegistry,
        nonce: [u8; 16],
        bitrate: u32,
        limits: RxSessionV2Limits,
        open: impl FnOnce() -> Result<P, String>,
        clock: C,
    ) -> Result<Self, String> {
        Self::open_mode(registry, nonce, bitrate, limits, open, clock, false)
    }
    /// Explicit result observation only, not a guarded command owner. This
    /// accepts the C runtime's scoped TX evidence but writes only capture
    /// control. An observed grant is never permission to originate a command;
    /// future dispatch also needs owned intent/correlation and required audit.
    pub fn open_guarded_observer(
        registry: &ConnectionReservationRegistry,
        nonce: [u8; 16],
        bitrate: u32,
        limits: RxSessionV2Limits,
        open: impl FnOnce() -> Result<P, String>,
        clock: C,
    ) -> Result<Self, String> {
        Self::open_mode(registry, nonce, bitrate, limits, open, clock, true)
    }
    fn open_mode(
        registry: &ConnectionReservationRegistry,
        nonce: [u8; 16],
        bitrate: u32,
        limits: RxSessionV2Limits,
        open: impl FnOnce() -> Result<P, String>,
        clock: C,
        observe_guarded_results: bool,
    ) -> Result<Self, String> {
        if nonce == [0; 16] || bitrate == 0 {
            return Err("nonzero fresh nonce and bitrate required".into());
        }
        let lease = registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                if observe_guarded_results {
                    "session-v2 guarded-evidence observer"
                } else {
                    "session-v2 receive CLI"
                },
            )
            .map_err(|e| e.to_string())?;
        Self::open_reserved_mode(
            Arc::new(lease),
            nonce,
            bitrate,
            limits,
            open,
            clock,
            observe_guarded_results,
        )
    }
    /// The background outer owner retains the same reservation through join.
    /// This is private lifetime sharing, not a clonable public lease/release API.
    pub(crate) fn open_reserved(
        lease: Arc<ConnectionReservation>,
        nonce: [u8; 16],
        bitrate: u32,
        limits: RxSessionV2Limits,
        open: impl FnOnce() -> Result<P, String>,
        clock: C,
    ) -> Result<Self, String> {
        // Existing background/CLI users remain RX-only, including recorded
        // sources. Result observation is never inferred from incoming bytes.
        Self::open_reserved_mode(lease, nonce, bitrate, limits, open, clock, false)
    }
    fn open_reserved_mode(
        lease: Arc<ConnectionReservation>,
        nonce: [u8; 16],
        bitrate: u32,
        limits: RxSessionV2Limits,
        open: impl FnOnce() -> Result<P, String>,
        clock: C,
        observe_guarded_results: bool,
    ) -> Result<Self, String> {
        if nonce == [0; 16] || bitrate == 0 {
            return Err("nonzero fresh nonce and bitrate required".into());
        }
        let port = open().map_err(detail)?;
        Ok(Self {
            port: Some(port),
            _lease: lease,
            clock,
            last_clock: None,
            state: RxSessionV2State::Discovering,
            nonce,
            bitrate,
            limits,
            records: Vec::new(),
            bytes: 0,
            omitted_records: 0,
            omitted_bytes: 0,
            first_fault: None,
            frames: 0,
            report: None,
            decoder: GatewayPacketV2StreamDecoder::new(),
            pre_start_tail: false,
            at_packet_boundary: true,
            last_read_idle: false,
            admission: None,
            waiting: None,
            first_dispatch: None,
            attempts: 0,
            max_attempts: 3,
            observe_guarded_results,
        })
    }
    pub const fn state(&self) -> RxSessionV2State {
        self.state
    }
    /// Opt-in diagnostic procedure: suppress identical discovery/Start retries
    /// without fabricating a write receipt or shortening the reply deadline.
    /// This can only reduce traffic; the normal owner retains its three tries.
    #[must_use]
    pub fn single_attempt(mut self) -> Self {
        self.max_attempts = 1;
        self
    }
    pub const fn frames(&self) -> u64 {
        self.frames
    }
    pub fn records(&self) -> &[RxSessionV2Record] {
        &self.records
    }
    /// Rolling attachment only, after a complete owner operation. Writes have
    /// settled by now; clearing this batch cannot reset admission/session state.
    pub(crate) fn drain_settled(&mut self) -> Vec<RxSessionV2Record> {
        self.bytes = 0;
        std::mem::take(&mut self.records)
    }
    pub fn first_fault(&self) -> Option<&str> {
        self.first_fault.as_deref()
    }
    fn fail(&mut self, why: impl Into<String>) {
        if self.first_fault.is_none() {
            self.first_fault = Some(detail(why));
        }
        self.state = RxSessionV2State::Failed;
    }
    fn now(&mut self) -> Option<u64> {
        let now = (self.clock)();
        self.observe_time(now).then_some(now)
    }
    fn observe_time(&mut self, now: u64) -> bool {
        if self.last_clock.is_some_and(|old| now < old) {
            self.fail("host clock regressed");
            return false;
        }
        self.last_clock = Some(now);
        true
    }
    fn retain(&mut self, record: RxSessionV2Record, bytes: usize) -> bool {
        if self.records.len() == self.limits.records || bytes > self.limits.bytes - self.bytes {
            self.omitted_records += 1;
            self.omitted_bytes += bytes;
            self.fail("required evidence retention exhausted");
            return false;
        }
        self.bytes += bytes;
        self.records.push(record);
        true
    }
    fn send(&mut self, packet: GatewayPacketV2, now: u64) -> bool {
        let bytes = GatewayPacketV2Codec::encode(&packet);
        let n = bytes.len();
        let index = self.records.len();
        if !self.retain(
            RxSessionV2Record::Write {
                at: HostReceiptTimeUs::new(now),
                finished_at: None,
                bytes: bytes.clone(),
                outcome: RxSessionV2WriteOutcome::Pending,
            },
            n,
        ) {
            return false;
        }
        // The attempt is retained before I/O. A failed/partial write or flush
        // is uncertain and permanently inhibits all automatic retry.
        let result = self.port.as_mut().expect("owned port").write_frame(&bytes);
        let outcome = match &result {
            Ok(()) => RxSessionV2WriteOutcome::LocallyAccepted,
            Err(e) => RxSessionV2WriteOutcome::Uncertain(detail(e.clone())),
        };
        if let RxSessionV2Record::Write {
            outcome: stored, ..
        } = &mut self.records[index]
        {
            *stored = outcome;
        }
        let finished = self.now();
        if let RxSessionV2Record::Write { finished_at, .. } = &mut self.records[index] {
            *finished_at = finished.map(HostReceiptTimeUs::new);
        }
        if let Err(e) = result {
            self.fail(format!("uncertain control write: {e}"));
            return false;
        }
        if finished.is_none() {
            return false;
        }
        if self.attempts == 0 {
            self.first_dispatch = Some(now);
            self.waiting = Some(packet);
        }
        self.attempts += 1;
        true
    }
    fn timed_out(&mut self, now: u64) -> bool {
        let Some(first) = self.first_dispatch else {
            return false;
        };
        let wait = if self.state == RxSessionV2State::Stopping {
            2_000_000
        } else {
            1_500_000
        };
        if matches!(
            self.state,
            RxSessionV2State::Discovering
                | RxSessionV2State::AwaitingReady
                | RxSessionV2State::Stopping
        ) && now - first >= wait
        {
            self.fail("capture-control reply deadline expired; device boundary unconfirmed");
            return true;
        }
        false
    }
    fn packet(&mut self, packet: GatewayPacketV2, now: u64, pre_start: bool) {
        let at = HostReceiptTimeUs::new(now);
        // Reserve a decoded record before it may establish scope or advance a
        // horizon. Original read bytes have already been retained separately.
        if self.records.len() == self.limits.records {
            self.omitted_records += 1;
            self.fail("required evidence retention exhausted");
            return;
        }
        if !pre_start
            && self.admission.is_some()
            && (self.state != RxSessionV2State::Failed
                || self.admission.as_ref().unwrap().first_fault().is_some())
        {
            let record = self.admission.as_mut().unwrap().ingest(packet, at);
            match &record.classification {
                CaptureAdmissionKindV2::Ready { .. }
                    if self.state == RxSessionV2State::AwaitingReady =>
                {
                    self.state = RxSessionV2State::Capturing;
                    self.waiting = None;
                    self.first_dispatch = None;
                }
                CaptureAdmissionKindV2::Evidence {
                    value,
                    concern: None,
                } if matches!(value.body, EvidenceBodyV2::Frame { .. }) => self.frames += 1,
                CaptureAdmissionKindV2::Stopped { clean: true, .. } => {
                    self.state = RxSessionV2State::Stopped;
                    self.waiting = None;
                    self.first_dispatch = None;
                }
                CaptureAdmissionKindV2::Fault(f)
                | CaptureAdmissionKindV2::TxEvidence {
                    concern: Some(f), ..
                }
                | CaptureAdmissionKindV2::Evidence {
                    concern: Some(f), ..
                } => self.fail(format!("current admission fault: {f:?}")),
                _ => (),
            }
            self.records.push(RxSessionV2Record::Admission(record));
            return;
        }
        if self.state == RxSessionV2State::Discovering
            && packet.request_id() == GatewayRequestId::new(1)
        {
            match SessionPayloadV2::decode(&packet) {
                Ok(SessionPayloadV2::DiscoveryReport(report)) => {
                    if report.state == CaptureStateV2::Failed {
                        // Passive fault visibility is not recovery/readiness.
                        // Retain the original packet below; no Start follows.
                        self.fail("gateway reports Failed; capture/control unavailable; cause not reported");
                    } else if report.nominal_bitrate_bps != self.bitrate
                        || matches!(
                            report.state,
                            CaptureStateV2::Starting | CaptureStateV2::Stopping
                        )
                        || report.capture_epoch == u64::MAX
                        || self.report.is_some_and(|old| old != report)
                    {
                        self.fail("ineligible or contradictory discovery report");
                    } else {
                        self.report = Some(report);
                    }
                }
                Ok(SessionPayloadV2::Refused { .. }) => self.fail("discovery refused"),
                _ => (),
            }
        }
        self.records
            .push(RxSessionV2Record::Unadmitted { at, packet });
    }
    /// One bounded read per call. Caller drives this independent of UI queries.
    pub fn poll(&mut self) {
        if matches!(
            self.state,
            RxSessionV2State::Stopped | RxSessionV2State::Failed
        ) {
            return;
        }
        let Some(now) = self.now() else { return };
        if self.timed_out(now) {
            return;
        }
        if self.attempts == 0 {
            let packet = SessionPayloadV2::Discover
                .to_packet(GatewayRequestId::new(1))
                .unwrap();
            if !self.send(packet, now) {
                return;
            }
        } else if matches!(
            self.state,
            RxSessionV2State::Discovering | RxSessionV2State::AwaitingReady
        ) && self.attempts < self.max_attempts
            && now - self.first_dispatch.unwrap() >= u64::from(self.attempts) * 500_000
            && !self.send(self.waiting.clone().unwrap(), now)
        {
            return;
        }
        let mut bytes = [0; 256];
        let read = self.port.as_mut().expect("owned port").read(&mut bytes);
        let now = (self.clock)();
        let time_valid = self.observe_time(now);
        let n = match read {
            Ok(n) if n <= bytes.len() => n,
            Ok(_) => {
                self.fail("invalid source read length");
                return;
            }
            Err(e) => {
                self.fail(format!("source read failed: {e}"));
                return;
            }
        };
        self.last_read_idle = n == 0;
        if n > 0 {
            self.at_packet_boundary = bytes[n - 1] == 0;
        }
        if n > 0
            && !self.retain(
                RxSessionV2Record::Read {
                    at: HostReceiptTimeUs::new(now),
                    bytes: bytes[..n].to_vec(),
                },
                n,
            )
        {
            return;
        }
        // A bad post-read clock must inhibit admission, not erase bytes the
        // transport already consumed. Retain their observed time and fault.
        if !time_valid {
            return;
        }
        self.timed_out(now);
        // A packet already begun before dispatch stays bootstrap through its
        // delimiter, even when completed by a later read. Do not reset away
        // the original prefix or admit a guessed Ready as a response.
        let prefix = if self.pre_start_tail {
            let delimiter = bytes[..n].iter().position(|b| *b == 0);
            if delimiter.is_some() {
                self.pre_start_tail = false;
            }
            delimiter.map_or(n, |i| i + 1)
        } else {
            0
        };
        let mut items: Vec<_> = self
            .decoder
            .push(&bytes[..prefix])
            .into_iter()
            .map(|item| (item, true))
            .collect();
        items.extend(
            self.decoder
                .push(&bytes[prefix..n])
                .into_iter()
                .map(|item| (item, false)),
        );
        let item_count = items.len();
        for (index, (item, pre_start)) in items.into_iter().enumerate() {
            if self.records.len() == self.limits.records {
                self.omitted_records += item_count - index;
                self.fail("required evidence retention exhausted");
                break;
            }
            match item {
                Ok(p) => self.packet(p, now, pre_start),
                Err(error) => {
                    let bootstrap = pre_start
                        || self
                            .admission
                            .as_ref()
                            .is_none_or(|a| a.next_sequence().is_none());
                    if !pre_start && let Some(a) = &mut self.admission {
                        let _ = a.ingest_decoded(Err(error), HostReceiptTimeUs::new(now));
                    }
                    if !bootstrap {
                        self.fail("current framing fault");
                    }
                    if !self.retain(
                        RxSessionV2Record::Framing {
                            at: HostReceiptTimeUs::new(now),
                            error,
                            bootstrap,
                        },
                        0,
                    ) {
                        break;
                    }
                }
            }
        }
        if self.state == RxSessionV2State::Discovering
            && let Some(report) = self.report
        {
            // Only AFTER all packets from this read have been retained can we
            // dispatch Start. An already-consumed Ready is never its reply.
            let proposal = CaptureProposalV2 {
                boot: report.boot,
                predecessor_epoch: report.capture_epoch,
                nonce: self.nonce,
            };
            let packet = SessionPayloadV2::Start(proposal)
                .to_packet(GatewayRequestId::new(99))
                .unwrap();
            self.attempts = 0;
            self.first_dispatch = None;
            self.waiting = None;
            if self.send(packet, now) {
                self.pre_start_tail = bytes[..n].last().is_some_and(|b| *b != 0);
                self.admission = Some(
                    if self.observe_guarded_results {
                        CaptureAdmissionV2::new_guarded(
                            GatewayRequestId::new(99),
                            proposal,
                            self.bitrate,
                        )
                    } else {
                        CaptureAdmissionV2::new(GatewayRequestId::new(99), proposal, self.bitrate)
                    }
                    .unwrap(),
                );
                self.state = RxSessionV2State::AwaitingReady;
            }
        }
    }
    /// Explicit capture Stop only. Failure causes no retry, implicit Disarm or
    /// claim about actuator output. Failed attempts cannot resume by Stop.
    pub fn request_stop(&mut self) {
        if self.state != RxSessionV2State::Capturing {
            return;
        }
        let Some(now) = self.now() else { return };
        let packet = self
            .admission
            .as_mut()
            .unwrap()
            .begin_stop(GatewayRequestId::new(100))
            .unwrap();
        self.attempts = 0;
        self.first_dispatch = None;
        self.waiting = None;
        self.state = RxSessionV2State::Stopping;
        self.send(packet, now);
    }
    pub fn close(mut self) -> RxSessionV2Receipt {
        self.take_receipt()
    }
    /// Explicit profile-specific diagnostic work on the SAME source before
    /// destruction. The historical receipt is immutable; inspection cannot
    /// resume this consumed session. Caller must bound inspection I/O and keep
    /// diagnostic failure separate. Port drop precedes lease release even on
    /// unwind, so no competing application opener can enter during inspection.
    /// Default close/background/native paths never invoke a diagnostic query.
    pub fn close_with_diagnostics<T>(
        mut self,
        inspect: impl FnOnce(&mut P, &RxSessionV2Receipt) -> T,
    ) -> (RxSessionV2Receipt, T) {
        let receipt = self.take_receipt();
        let diagnostic = inspect(self.port.as_mut().expect("owned port"), &receipt);
        (receipt, diagnostic)
    }
    fn take_receipt(&mut self) -> RxSessionV2Receipt {
        RxSessionV2Receipt {
            state: self.state,
            stop_confirmed: self.state == RxSessionV2State::Stopped && self.first_fault.is_none(),
            frames: self.frames,
            records: std::mem::take(&mut self.records),
            first_fault: self.first_fault.take(),
            omitted_records: self.omitted_records,
            omitted_bytes: self.omitted_bytes,
        }
    }
}
impl<P: RxSessionV2Port, C: FnMut() -> u64> Drop for RxSessionV2Owner<P, C> {
    fn drop(&mut self) {
        drop(self.port.take());
    } // Source closes before lease.
}

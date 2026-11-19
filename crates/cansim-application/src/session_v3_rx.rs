//! One finite wire3 receive owner. No retry, fallback, TX, recorder or OS opener.
//! See docs/plans/c5-fd-recorded-receive.md for retention/dispatch boundaries.
use crate::{ConnectionReservation, ConnectionReservationRegistry, ConnectionReservationTarget};
use cansim_physical::gateway_capabilities_v3::GatewayCapabilitiesV3;
use cansim_physical::gateway_capture_admission_v3::{CaptureAdmissionKindV3, CaptureAdmissionV3};
use cansim_physical::gateway_evidence_payload_v3::EvidenceBodyV3;
use cansim_physical::gateway_packet_v3::{
    GatewayPacketV3, GatewayPacketV3Codec, GatewayPacketV3StreamDecoder, GatewayPacketV3Type,
};
use cansim_physical::gateway_session_payload_v2::{CaptureProposalV2, CaptureStateV2};
use cansim_physical::gateway_session_payload_v3::{DiscoveryReportV3, SessionPayloadV3};
pub use cansim_physical::session_v3_recording::*;
use cansim_physical::{GatewayRequestId, HostReceiptTimeUs};
use std::sync::Arc;

const DISCOVER: u32 = 2;
const START: u32 = 1;
const STOP: u32 = 3;
/// Supplied adapters bound reads/writes. Zero read is idle, actual EOF is error.
/// Any write/flush error is uncertain and forbids further automatic output.
pub trait RxSessionV3Port {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String>;
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, String>;
}
#[derive(Debug, Clone, Copy)]
pub struct RxSessionV3Config {
    nonce: [u8; 16],
    profile: GatewayCapabilitiesV3,
    settle_us: u64,
    reply_us: u64,
    records: usize,
    raw_bytes: usize,
}
impl RxSessionV3Config {
    /// Raw I/O budget is separate from decoded metadata: every packet payload
    /// is additionally bounded by wire3 and the total record count. No eviction.
    pub fn new(
        nonce: [u8; 16],
        profile: GatewayCapabilitiesV3,
        settle_us: u64,
        reply_us: u64,
        records: usize,
        raw_bytes: usize,
    ) -> Result<Self, String> {
        if nonce == [0; 16]
            || profile.validate().is_err()
            || settle_us > 5_000_000
            || !(1..=10_000_000).contains(&reply_us)
            || !(4..=8192).contains(&records)
            || !(259..=262144).contains(&raw_bytes)
        {
            return Err("invalid wire3 nonce/profile/timing/retention configuration".into());
        }
        Ok(Self {
            nonce,
            profile,
            settle_us,
            reply_us,
            records,
            raw_bytes,
        })
    }
}
fn detail(value: impl Into<String>) -> String {
    let mut value = value.into();
    let mut n = value.len().min(256);
    while !value.is_char_boundary(n) {
        n -= 1;
    }
    value.truncate(n);
    value
}
pub struct RxSessionV3Owner<P: RxSessionV3Port, C: FnMut() -> u64> {
    port: Option<P>,
    _lease: Arc<ConnectionReservation>,
    clock: C,
    config: RxSessionV3Config,
    state: RxSessionV3State,
    records: Vec<RxSessionV3Record>,
    raw_bytes: usize,
    first_fault: Option<String>,
    last_clock: Option<u64>,
    settle_started: Option<u64>,
    dispatched: Option<u64>,
    report: Option<DiscoveryReportV3>,
    admission: Option<CaptureAdmissionV3>,
    decoder: GatewayPacketV3StreamDecoder,
    at_boundary: bool,
    pre_dispatch_tail: bool,
    frames: u64,
}
impl<P: RxSessionV3Port, C: FnMut() -> u64> RxSessionV3Owner<P, C> {
    pub fn open(
        registry: &ConnectionReservationRegistry,
        config: RxSessionV3Config,
        open: impl FnOnce() -> Result<P, String>,
        clock: C,
    ) -> Result<Self, String> {
        let lease = registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "wire3 receive owner",
            )
            .map_err(|e| e.to_string())?;
        Self::open_reserved(Arc::new(lease), config, open, clock)
    }
    // Shared background wrapper claims before spawning. Never re-claim a lease
    // already held by that same wrapper; retain it through opener/port teardown.
    pub(crate) fn open_reserved(
        lease: Arc<ConnectionReservation>,
        config: RxSessionV3Config,
        open: impl FnOnce() -> Result<P, String>,
        clock: C,
    ) -> Result<Self, String> {
        let port = open().map_err(detail)?;
        Ok(Self {
            port: Some(port),
            _lease: lease,
            clock,
            config,
            state: RxSessionV3State::Settling,
            records: vec![],
            raw_bytes: 0,
            first_fault: None,
            last_clock: None,
            settle_started: None,
            dispatched: None,
            report: None,
            admission: None,
            decoder: GatewayPacketV3StreamDecoder::new(),
            at_boundary: true,
            pre_dispatch_tail: false,
            frames: 0,
        })
    }
    pub const fn state(&self) -> RxSessionV3State {
        self.state
    }
    pub const fn frames(&self) -> u64 {
        self.frames
    }
    pub fn records(&self) -> &[RxSessionV3Record] {
        &self.records
    }
    // Called only between completed I/O operations, when Write outcomes are settled.
    pub(crate) fn drain_completed_batch(&mut self) -> Vec<RxSessionV3Record> {
        self.raw_bytes = 0;
        std::mem::take(&mut self.records)
    }
    pub(crate) fn summary(&self) -> RxSessionV3Summary {
        RxSessionV3Summary {
            state: self.state,
            selected_profile: self.config.profile,
            stop_confirmed: self.state == RxSessionV3State::Stopped && self.first_fault.is_none(),
            frames: self.frames,
            first_fault: self.first_fault.clone(),
        }
    }
    pub fn first_fault(&self) -> Option<&str> {
        self.first_fault.as_deref()
    }
    fn fail(&mut self, reason: impl Into<String>) {
        self.first_fault.get_or_insert_with(|| detail(reason));
        self.state = RxSessionV3State::Failed;
    }
    fn observe_time(&mut self, now: u64) -> bool {
        if self.last_clock.is_some_and(|old| now < old) {
            self.fail("host clock regressed");
            return false;
        }
        self.last_clock = Some(now);
        true
    }
    fn now(&mut self) -> Option<u64> {
        let now = (self.clock)();
        self.observe_time(now).then_some(now)
    }
    fn deadline(&mut self, now: u64) -> bool {
        if self
            .dispatched
            .is_some_and(|start| now.saturating_sub(start) >= self.config.reply_us)
        {
            let exchange = match self.state {
                RxSessionV3State::Discovering => "Discover / DiscoveryReport",
                RxSessionV3State::AwaitingReady => "Start / Ready",
                RxSessionV3State::Stopping => "Stop / Stopped",
                _ => "Capture control",
            };
            self.fail(format!(
                "{exchange}: reply deadline expired; device boundary unconfirmed"
            ));
            true
        } else {
            false
        }
    }
    fn reserve(&mut self, records: usize, bytes: usize) -> bool {
        if records > self.config.records - self.records.len()
            || bytes > self.config.raw_bytes - self.raw_bytes
        {
            self.fail("required evidence retention exhausted before I/O");
            false
        } else {
            true
        }
    }
    fn send(&mut self, message: SessionPayloadV3, request: u32, next: RxSessionV3State) -> bool {
        let Some(now) = self.now() else { return false };
        if self.state == RxSessionV3State::Failed || self.deadline(now) {
            return false;
        }
        let bytes = GatewayPacketV3Codec::encode(
            &message
                .to_packet(GatewayRequestId::new(request))
                .expect("validated owner control"),
        );
        if !self.reserve(1, bytes.len()) {
            return false;
        }
        self.raw_bytes += bytes.len();
        let index = self.records.len();
        self.records.push(RxSessionV3Record::Write {
            at: HostReceiptTimeUs::new(now),
            finished_at: None,
            bytes: bytes.clone(),
            outcome: RxSessionV3WriteOutcome::Pending,
        });
        self.state = next;
        self.dispatched = Some(now);
        self.pre_dispatch_tail = !self.at_boundary;
        let result = self
            .port
            .as_mut()
            .expect("owned source")
            .write_frame(&bytes);
        let finished = (self.clock)();
        if let RxSessionV3Record::Write {
            finished_at,
            outcome,
            ..
        } = &mut self.records[index]
        {
            *finished_at = Some(HostReceiptTimeUs::new(finished));
            *outcome = match &result {
                Ok(()) => RxSessionV3WriteOutcome::LocallyAccepted,
                Err(e) => RxSessionV3WriteOutcome::Uncertain(detail(e.clone())),
            };
        }
        if let Err(e) = result {
            self.fail(format!("uncertain control write: {e}"));
        }
        if !self.observe_time(finished) || self.state == RxSessionV3State::Failed {
            return false;
        }
        !self.deadline(finished)
    }
    fn packet(&mut self, packet: GatewayPacketV3, now: u64, prefix: bool) {
        let at = HostReceiptTimeUs::new(now);
        // Stop fences its reply, not already-current receive evidence. A frame
        // begun before Stop must still drain on the same admitted horizon.
        let prefix = prefix
            && (self.state != RxSessionV3State::Stopping
                || matches!(
                    packet.packet_type(),
                    GatewayPacketV3Type::Stopped | GatewayPacketV3Type::Refused
                ));
        if !prefix && self.state != RxSessionV3State::Failed && self.admission.is_some() {
            // A selected discovery configuration cannot change silently in Ready.
            if let Ok(SessionPayloadV3::Ready(ready)) = SessionPayloadV3::decode(&packet)
                && packet.request_id() == GatewayRequestId::new(START)
                && ready.configuration
                    != self.report.expect("report before admission").configuration
            {
                self.fail("Ready configuration differs from selected discovery");
            } else {
                let record = self.admission.as_mut().unwrap().ingest(packet, at);
                match &record.classification {
                    CaptureAdmissionKindV3::Ready { .. }
                        if self.state == RxSessionV3State::AwaitingReady =>
                    {
                        self.state = RxSessionV3State::Capturing;
                        self.dispatched = None;
                    }
                    CaptureAdmissionKindV3::Evidence {
                        value,
                        concern: None,
                    } if matches!(value.body, EvidenceBodyV3::Frame { .. }) => self.frames += 1,
                    CaptureAdmissionKindV3::Stopped { clean: true, .. } => {
                        self.state = RxSessionV3State::Stopped;
                        self.dispatched = None;
                    }
                    CaptureAdmissionKindV3::Fault(f)
                    | CaptureAdmissionKindV3::Evidence {
                        concern: Some(f), ..
                    } => self.fail(format!("current admission fault: {f:?}")),
                    _ => (),
                }
                self.records.push(RxSessionV3Record::Admission(record));
                return;
            }
        }
        if !prefix
            && self.state == RxSessionV3State::Discovering
            && packet.request_id() == GatewayRequestId::new(DISCOVER)
        {
            match SessionPayloadV3::decode(&packet) {
                Ok(SessionPayloadV3::DiscoveryReport(r)) => {
                    if r.capabilities != self.config.profile
                        || !matches!(r.state, CaptureStateV2::Idle | CaptureStateV2::Stopped)
                        || r.capture_epoch == u64::MAX
                        || self.report.is_some_and(|old| old != r)
                    {
                        self.fail("ineligible or contradictory discovery report");
                    } else {
                        self.report = Some(r);
                    }
                }
                Ok(SessionPayloadV3::Refused {
                    operation: GatewayPacketV3Type::Discover,
                    ..
                }) => self.fail("discovery refused"),
                _ => (),
            }
        }
        self.records
            .push(RxSessionV3Record::Unadmitted { at, packet });
    }
    /// One bounded read per call. Passive views must never drive this method.
    /// No retry occurs, even after a successful local write without a reply.
    pub fn poll(&mut self) {
        if matches!(
            self.state,
            RxSessionV3State::Failed | RxSessionV3State::Stopped
        ) {
            return;
        }
        let Some(now) = self.now() else { return };
        if self.deadline(now) {
            return;
        }
        self.settle_started.get_or_insert(now);
        // One raw record plus at most one decoder result per consumed byte.
        // Reserve worst-case classification slots BEFORE consuming the source.
        let remaining = self.config.records - self.records.len();
        let n = remaining
            .saturating_sub(1)
            .min(256)
            .min(self.config.raw_bytes - self.raw_bytes);
        if n == 0 || !self.reserve(n + 1, n) {
            self.fail("required evidence retention exhausted before I/O");
            return;
        }
        let mut bytes = [0; 256];
        let result = self
            .port
            .as_mut()
            .expect("owned source")
            .read(&mut bytes[..n]);
        let finished = (self.clock)();
        let n = match result {
            Ok(count) if count <= n => count,
            Ok(_) => {
                self.records.push(RxSessionV3Record::ReadError {
                    at: HostReceiptTimeUs::new(finished),
                    detail: "invalid source read length".into(),
                });
                self.fail("invalid source read length");
                return;
            }
            Err(e) => {
                self.records.push(RxSessionV3Record::ReadError {
                    at: HostReceiptTimeUs::new(finished),
                    detail: detail(e.clone()),
                });
                self.fail(format!("source read failed: {e}"));
                return;
            }
        };
        if n > 0 {
            self.raw_bytes += n;
            self.records.push(RxSessionV3Record::Read {
                at: HostReceiptTimeUs::new(finished),
                bytes: bytes[..n].to_vec(),
            });
        }
        // Keep consumed original bytes even if the read completed too late or
        // the clock regressed. They cannot establish readiness/current facts.
        if !self.observe_time(finished) || self.deadline(finished) {
            return;
        }
        if n > 0 {
            self.at_boundary = bytes[n - 1] == 0;
        }
        let prefix = if self.pre_dispatch_tail {
            match bytes[..n].iter().position(|b| *b == 0) {
                Some(i) => {
                    self.pre_dispatch_tail = false;
                    i + 1
                }
                None => n,
            }
        } else {
            0
        };
        for (part, pre) in [(&bytes[..prefix], true), (&bytes[prefix..n], false)] {
            for item in self.decoder.push(part) {
                match item {
                    Ok(packet) => self.packet(packet, finished, pre),
                    Err(error) => {
                        let bootstrap = (pre && self.state != RxSessionV3State::Stopping)
                            || self
                                .admission
                                .as_ref()
                                .is_none_or(|a| a.next_sequence().is_none());
                        if !bootstrap && self.state != RxSessionV3State::Failed {
                            let _ = self
                                .admission
                                .as_mut()
                                .unwrap()
                                .ingest_decoded(Err(error), HostReceiptTimeUs::new(finished));
                            self.fail("current framing fault");
                        }
                        self.records.push(RxSessionV3Record::Framing {
                            at: HostReceiptTimeUs::new(finished),
                            error,
                            bootstrap,
                        });
                    }
                }
            }
        }
        if self.state == RxSessionV3State::Settling
            && finished - self.settle_started.unwrap() >= self.config.settle_us
        {
            self.send(
                SessionPayloadV3::Discover,
                DISCOVER,
                RxSessionV3State::Discovering,
            );
        } else if self.state == RxSessionV3State::Discovering
            && let Some(report) = self.report
        {
            // Consume the entire read before dispatch; even a guessed complete
            // Ready in the report's batch remains bootstrap, never its reply.
            let proposal = CaptureProposalV2 {
                boot: report.boot,
                predecessor_epoch: report.capture_epoch,
                nonce: self.config.nonce,
            };
            if self.send(
                SessionPayloadV3::Start(proposal),
                START,
                RxSessionV3State::AwaitingReady,
            ) {
                self.admission = Some(
                    CaptureAdmissionV3::new(
                        GatewayRequestId::new(START),
                        proposal,
                        self.config.profile,
                    )
                    .unwrap(),
                );
            }
        }
    }
    pub fn request_stop(&mut self) {
        if self.state != RxSessionV3State::Capturing {
            return;
        }
        let packet = self
            .admission
            .as_mut()
            .unwrap()
            .begin_stop(GatewayRequestId::new(STOP))
            .expect("first Stop");
        self.send(
            SessionPayloadV3::decode(&packet).unwrap(),
            STOP,
            RxSessionV3State::Stopping,
        );
    }
    /// Consuming close releases the transport first. It sends nothing, does not
    /// reset the peer and never fabricates a Stop or recording finalization.
    pub fn close(mut self) -> RxSessionV3Receipt {
        RxSessionV3Receipt {
            state: self.state,
            selected_profile: self.config.profile,
            stop_confirmed: self.state == RxSessionV3State::Stopped && self.first_fault.is_none(),
            frames: self.frames,
            records: std::mem::take(&mut self.records),
            first_fault: self.first_fault.take(),
        }
    }
}
impl<P: RxSessionV3Port, C: FnMut() -> u64> Drop for RxSessionV3Owner<P, C> {
    fn drop(&mut self) {
        drop(self.port.take());
    }
}

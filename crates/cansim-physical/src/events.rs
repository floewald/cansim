//! Typed facts reported by a future physical CAN gateway.
//!
//! These values deliberately preserve gateway and host timing separately. They
//! carry evidence reported by an adapter; they neither access an adapter nor
//! claim that a remote ECU processed an observed or transmitted CAN frame.

use std::error::Error;
use std::fmt;

use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanTxId};

use crate::bench_lease::{GatewayBootId, PhysicalChannelId, PhysicalConfigEpoch, PhysicalTimeUs};

/// One selected gateway/channel configuration that scopes a physical fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PhysicalEventScope {
    adapter: AdapterId,
    channel: PhysicalChannelId,
    boot: GatewayBootId,
    configuration: PhysicalConfigEpoch,
}

impl PhysicalEventScope {
    /// Creates the source scope reported with a physical gateway event.
    #[must_use]
    pub const fn new(
        adapter: AdapterId,
        channel: PhysicalChannelId,
        boot: GatewayBootId,
        configuration: PhysicalConfigEpoch,
    ) -> Self {
        Self {
            adapter,
            channel,
            boot,
            configuration,
        }
    }

    /// Returns the adapter identity in the owning session namespace.
    #[must_use]
    pub const fn adapter(self) -> AdapterId {
        self.adapter
    }

    /// Returns the physical channel identity inside this adapter.
    #[must_use]
    pub const fn channel(self) -> PhysicalChannelId {
        self.channel
    }

    /// Returns the gateway boot identity that produced the fact.
    #[must_use]
    pub const fn boot(self) -> GatewayBootId {
        self.boot
    }

    /// Returns the gateway configuration epoch that produced the fact.
    #[must_use]
    pub const fn configuration(self) -> PhysicalConfigEpoch {
        self.configuration
    }
}

/// Per-boot ordering number emitted by a gateway event stream.
///
/// The value does not claim a CAN-wire order. Future adapter integration will
/// surface gaps explicitly as [`PhysicalDataLoss`], rather than fabricating
/// missing events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GatewayStreamSequence(u64);

impl GatewayStreamSequence {
    /// Creates one gateway-provided stream sequence value.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the gateway-provided sequence value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Host-local monotonic time assigned when the adapter receives or creates a
/// physical-adapter fact.
///
/// The value is in the host adapter's local monotonic clock domain. It is
/// intentionally not interchangeable with gateway device time: no
/// synchronization, wall-clock, or clock-accuracy claim is implied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HostReceiptTimeUs(u64);

impl HostReceiptTimeUs {
    /// Creates one host-local monotonic timestamp in microseconds.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the host-supplied timestamp value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// What the gateway clock timestamp on an event describes.
///
/// The two forms are deliberately distinct: a software receive timestamp may
/// include controller/driver scheduling delay, while a hardware capture
/// timestamp may be closer to the controller's observation point. Neither
/// form is a CAN-wire timestamp guarantee.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeviceTimestampProvenance {
    /// The gateway software received the event or frame from its controller.
    SoftwareReceive,
    /// The gateway/controller captured the event or frame in hardware.
    HardwareCapture,
}

/// A gateway monotonic timestamp paired with its acquisition provenance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DeviceTimestamp {
    time: PhysicalTimeUs,
    provenance: DeviceTimestampProvenance,
}

impl DeviceTimestamp {
    /// Creates one explicitly-provenanced gateway timestamp.
    #[must_use]
    pub const fn new(time: PhysicalTimeUs, provenance: DeviceTimestampProvenance) -> Self {
        Self { time, provenance }
    }

    /// Returns the gateway monotonic microsecond value.
    #[must_use]
    pub const fn time(self) -> PhysicalTimeUs {
        self.time
    }

    /// Returns how the gateway obtained this timestamp.
    #[must_use]
    pub const fn provenance(self) -> DeviceTimestampProvenance {
        self.provenance
    }
}

/// Metadata retained on every fact from one physical gateway.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PhysicalEventMetadata {
    scope: PhysicalEventScope,
    stream_sequence: GatewayStreamSequence,
    device_timestamp: DeviceTimestamp,
    host_received_at: HostReceiptTimeUs,
}

impl PhysicalEventMetadata {
    /// Creates source-aware event metadata.
    ///
    /// `device_timestamp` retains both the gateway monotonic clock and the
    /// acquisition point. `host_received_at` is supplied by the host's local
    /// monotonic clock and is intentionally separate: it must not be treated
    /// as a synchronized replacement for device time.
    #[must_use]
    pub const fn new(
        adapter: AdapterId,
        channel: PhysicalChannelId,
        boot: GatewayBootId,
        configuration: PhysicalConfigEpoch,
        stream_sequence: GatewayStreamSequence,
        device_timestamp: DeviceTimestamp,
        host_received_at: HostReceiptTimeUs,
    ) -> Self {
        Self {
            scope: PhysicalEventScope::new(adapter, channel, boot, configuration),
            stream_sequence,
            device_timestamp,
            host_received_at,
        }
    }

    /// Returns the selected gateway/channel source scope.
    #[must_use]
    pub const fn scope(self) -> PhysicalEventScope {
        self.scope
    }

    /// Returns the event's per-boot gateway ordering value.
    #[must_use]
    pub const fn stream_sequence(self) -> GatewayStreamSequence {
        self.stream_sequence
    }

    /// Returns the gateway timestamp and how it was acquired.
    #[must_use]
    pub const fn device_timestamp(self) -> DeviceTimestamp {
        self.device_timestamp
    }

    /// Returns the host receipt timestamp supplied by the adapter.
    #[must_use]
    pub const fn host_received_at(self) -> HostReceiptTimeUs {
        self.host_received_at
    }
}

/// Metadata for evidence created by the host adapter itself.
///
/// Host-generated facts have no gateway stream sequence or gateway device
/// timestamp. They may retain a last-known selected scope after a handshake,
/// but an absent scope remains explicit before one is established.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HostEventMetadata {
    last_known_scope: Option<PhysicalEventScope>,
    host_observed_at: HostReceiptTimeUs,
}

impl HostEventMetadata {
    /// Creates metadata for a host-originated fact.
    #[must_use]
    pub const fn new(
        last_known_scope: Option<PhysicalEventScope>,
        host_observed_at: HostReceiptTimeUs,
    ) -> Self {
        Self {
            last_known_scope,
            host_observed_at,
        }
    }

    /// Returns the last selected gateway scope if the host had established one.
    #[must_use]
    pub const fn last_known_scope(self) -> Option<PhysicalEventScope> {
        self.last_known_scope
    }

    /// Returns when the host adapter itself observed or created this fact.
    #[must_use]
    pub const fn host_observed_at(self) -> HostReceiptTimeUs {
        self.host_observed_at
    }
}

/// A physical gateway's declared CAN capability for one scoped configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalAdapterCapabilities {
    metadata: PhysicalEventMetadata,
    nominal_bitrate: u32,
    supports_classic_can: bool,
    supports_can_fd: bool,
}

impl PhysicalAdapterCapabilities {
    /// Creates a validated physical CAN capability report.
    pub fn new(
        metadata: PhysicalEventMetadata,
        nominal_bitrate: u32,
        supports_classic_can: bool,
        supports_can_fd: bool,
    ) -> Result<Self, PhysicalAdapterCapabilitiesError> {
        if nominal_bitrate == 0 {
            return Err(PhysicalAdapterCapabilitiesError::ZeroNominalBitrate);
        }
        if supports_can_fd && !supports_classic_can {
            return Err(PhysicalAdapterCapabilitiesError::CanFdRequiresClassicCan);
        }
        Ok(Self {
            metadata,
            nominal_bitrate,
            supports_classic_can,
            supports_can_fd,
        })
    }

    /// Returns source and timing metadata for this report.
    #[must_use]
    pub const fn metadata(self) -> PhysicalEventMetadata {
        self.metadata
    }

    /// Returns the configured nominal bitrate in bits per second.
    #[must_use]
    pub const fn nominal_bitrate(self) -> u32 {
        self.nominal_bitrate
    }

    /// Returns whether this scoped gateway configuration supports Classic CAN.
    #[must_use]
    pub const fn supports_classic_can(self) -> bool {
        self.supports_classic_can
    }

    /// Returns whether this scoped gateway configuration supports CAN FD.
    #[must_use]
    pub const fn supports_can_fd(self) -> bool {
        self.supports_can_fd
    }
}

/// Invalid physical CAN capability description.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalAdapterCapabilitiesError {
    /// A configured physical CAN channel needs a positive nominal bitrate.
    ZeroNominalBitrate,
    /// CAN FD capability includes support for Classic CAN frames.
    CanFdRequiresClassicCan,
}

impl fmt::Display for PhysicalAdapterCapabilitiesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroNominalBitrate => write!(formatter, "nominal bitrate must be positive"),
            Self::CanFdRequiresClassicCan => {
                write!(formatter, "CAN FD support requires Classic CAN support")
            }
        }
    }
}

impl Error for PhysicalAdapterCapabilitiesError {}

/// A raw CAN frame observed at an adapter capture point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalCanFrameObserved {
    metadata: PhysicalEventMetadata,
    capture_point: CanCapturePoint,
    frame: CanFrame,
}

impl PhysicalCanFrameObserved {
    /// Creates one physical raw-frame observation.
    pub fn new(
        metadata: PhysicalEventMetadata,
        capture_point: CanCapturePoint,
        frame: CanFrame,
    ) -> Result<Self, PhysicalObservationError> {
        if matches!(capture_point, CanCapturePoint::VirtualBusMonitor) {
            return Err(PhysicalObservationError::VirtualCapturePoint);
        }
        Ok(Self {
            metadata,
            capture_point,
            frame,
        })
    }

    /// Returns source and timing metadata for this observation.
    #[must_use]
    pub const fn metadata(&self) -> PhysicalEventMetadata {
        self.metadata
    }

    /// Returns where the adapter observed the frame.
    #[must_use]
    pub const fn capture_point(&self) -> CanCapturePoint {
        self.capture_point
    }

    /// Returns the immutable raw frame observed by the adapter.
    #[must_use]
    pub const fn frame(&self) -> &CanFrame {
        &self.frame
    }
}

/// Invalid construction of a physical observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalObservationError {
    /// A virtual monitor observation must remain in the virtual session journal.
    VirtualCapturePoint,
}

impl fmt::Display for PhysicalObservationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VirtualCapturePoint => {
                write!(
                    formatter,
                    "physical observation cannot use virtual capture point"
                )
            }
        }
    }
}

impl Error for PhysicalObservationError {}

/// Gateway evidence that a named request entered controller processing.
///
/// This is deliberately distinct from a terminal controller result and does
/// not mean a remote ECU has processed the command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalTxAccepted {
    metadata: PhysicalEventMetadata,
    tx_id: CanTxId,
}

impl PhysicalTxAccepted {
    /// Creates controller-admission evidence for one application TX identity.
    #[must_use]
    pub const fn new(metadata: PhysicalEventMetadata, tx_id: CanTxId) -> Self {
        Self { metadata, tx_id }
    }

    /// Returns source and timing metadata for this evidence.
    #[must_use]
    pub const fn metadata(self) -> PhysicalEventMetadata {
        self.metadata
    }

    /// Returns the application TX correlation identity.
    #[must_use]
    pub const fn tx_id(self) -> CanTxId {
        self.tx_id
    }
}

/// Controller-reported reason a requested transmission did not complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalTxControllerFailure {
    /// The controller lost arbitration before transmission completed.
    ArbitrationLost,
    /// The controller did not receive a CAN acknowledgement.
    NoAcknowledgement,
    /// The controller entered bus-off state.
    BusOff,
    /// The controller reported an implementation-specific failure.
    ControllerError,
}

/// Terminal evidence available for a transmission accepted by the gateway.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalTxTerminalOutcome {
    /// The controller reported a successful transmission.
    ///
    /// This still does not prove a remote ECU decoded the frame or that a plant
    /// changed state.
    ControllerReportedSuccess,
    /// The controller reported a specific failed transmission.
    ControllerReportedFailure(PhysicalTxControllerFailure),
    /// The gateway cannot determine the terminal controller outcome, for
    /// example after a disconnect or reset.
    Unknown,
}

/// Terminal controller evidence for one application transmission identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalTxTerminalResult {
    metadata: PhysicalEventMetadata,
    tx_id: CanTxId,
    outcome: PhysicalTxTerminalOutcome,
}

impl PhysicalTxTerminalResult {
    /// Creates terminal controller evidence for one accepted request.
    #[must_use]
    pub const fn new(
        metadata: PhysicalEventMetadata,
        tx_id: CanTxId,
        outcome: PhysicalTxTerminalOutcome,
    ) -> Self {
        Self {
            metadata,
            tx_id,
            outcome,
        }
    }

    /// Returns source and timing metadata for this terminal result.
    #[must_use]
    pub const fn metadata(self) -> PhysicalEventMetadata {
        self.metadata
    }

    /// Returns the correlated application TX identity.
    #[must_use]
    pub const fn tx_id(self) -> CanTxId {
        self.tx_id
    }

    /// Returns the terminal controller outcome.
    #[must_use]
    pub const fn outcome(self) -> PhysicalTxTerminalOutcome {
        self.outcome
    }
}

/// Host-originated terminal evidence after gateway connectivity was lost.
///
/// The host can honestly say that an accepted request's terminal controller
/// outcome is unknown; it must not invent the missing gateway event's stream
/// sequence or device timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostTxTerminalResultUnknown {
    metadata: HostEventMetadata,
    tx_id: CanTxId,
}

impl HostTxTerminalResultUnknown {
    /// Creates host evidence for an unknown terminal outcome after disconnect.
    #[must_use]
    pub const fn new(metadata: HostEventMetadata, tx_id: CanTxId) -> Self {
        Self { metadata, tx_id }
    }

    /// Returns the host-originated metadata for this outcome.
    #[must_use]
    pub const fn metadata(self) -> HostEventMetadata {
        self.metadata
    }

    /// Returns the still-correlated application TX identity.
    #[must_use]
    pub const fn tx_id(self) -> CanTxId {
        self.tx_id
    }

    /// Returns the only terminal outcome the host can establish here.
    #[must_use]
    pub const fn outcome(self) -> PhysicalTxTerminalOutcome {
        PhysicalTxTerminalOutcome::Unknown
    }
}

/// Host-originated lifecycle evidence that an established gateway connection
/// was lost. It is emitted even when no transmission was pending, so analysis
/// does not need to infer a disconnect from an absent gateway fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostGatewayDisconnected {
    metadata: HostEventMetadata,
}

impl HostGatewayDisconnected {
    /// Creates host evidence for one observed disconnect boundary.
    #[must_use]
    pub const fn new(metadata: HostEventMetadata) -> Self {
        Self { metadata }
    }

    /// Returns host-originated metadata without fabricated gateway time/sequence.
    #[must_use]
    pub const fn metadata(self) -> HostEventMetadata {
        self.metadata
    }
}

/// Controller state reported by the physical CAN gateway.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanControllerState {
    /// The controller is stopped or unavailable for CAN operation.
    Stopped,
    /// The controller is operating normally.
    Running,
    /// The controller is error-passive.
    ErrorPassive,
    /// The controller is bus-off and must not silently retry transmission.
    BusOff,
}

/// A controller-state report. State reports are kept independently from frame
/// facts and terminal TX results.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalControllerStateChanged {
    metadata: PhysicalEventMetadata,
    state: CanControllerState,
}

impl PhysicalControllerStateChanged {
    /// Creates one controller state report.
    #[must_use]
    pub const fn new(metadata: PhysicalEventMetadata, state: CanControllerState) -> Self {
        Self { metadata, state }
    }

    /// Returns source and timing metadata for this report.
    #[must_use]
    pub const fn metadata(self) -> PhysicalEventMetadata {
        self.metadata
    }

    /// Returns the controller's reported state.
    #[must_use]
    pub const fn state(self) -> CanControllerState {
        self.state
    }
}

/// Why a gateway explicitly reports one or more missing facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalDataLossReason {
    /// The gateway's receive/event buffer overflowed.
    ReceiveOverflow,
}

/// The known quantity of unavailable facts.
///
/// An exact value counts event-stream facts reported by the originating layer;
/// it never counts CAN frames unless a future fact type explicitly says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalDataLossQuantity {
    /// The originating layer knows exactly how many of its facts were lost.
    Exact(u32),
    /// The originating layer detected loss but cannot honestly quantify it.
    Unknown,
}

/// Explicit gateway loss evidence; absence of a fact is never silently treated
/// as loss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalDataLoss {
    metadata: PhysicalEventMetadata,
    quantity: PhysicalDataLossQuantity,
    reason: PhysicalDataLossReason,
}

impl PhysicalDataLoss {
    /// Creates gateway evidence for an exact positive or unknown quantity of
    /// unavailable gateway event-stream facts.
    pub fn new(
        metadata: PhysicalEventMetadata,
        quantity: PhysicalDataLossQuantity,
        reason: PhysicalDataLossReason,
    ) -> Result<Self, PhysicalDataLossError> {
        if matches!(quantity, PhysicalDataLossQuantity::Exact(0)) {
            return Err(PhysicalDataLossError::ZeroDroppedEventCount);
        }
        Ok(Self {
            metadata,
            quantity,
            reason,
        })
    }

    /// Returns source and timing metadata for this loss evidence.
    #[must_use]
    pub const fn metadata(self) -> PhysicalEventMetadata {
        self.metadata
    }

    /// Returns the known exact count or an explicit unknown quantity.
    #[must_use]
    pub const fn quantity(self) -> PhysicalDataLossQuantity {
        self.quantity
    }

    /// Returns the reported loss reason.
    #[must_use]
    pub const fn reason(self) -> PhysicalDataLossReason {
        self.reason
    }

    /// Returns the unit counted by an exact quantity.
    ///
    /// A sequence gap identifies unavailable stream positions, not a count of
    /// CAN frames: a stream can contain health, lifecycle, and TX facts too.
    #[must_use]
    pub const fn counted_unit(self) -> &'static str {
        "unavailable gateway event-stream facts, not CAN frames"
    }
}

/// Invalid construction of explicit loss evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalDataLossError {
    /// A loss fact must identify at least one unavailable event.
    ZeroDroppedEventCount,
}

impl fmt::Display for PhysicalDataLossError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDroppedEventCount => write!(formatter, "loss count must be positive"),
        }
    }
}

impl Error for PhysicalDataLossError {}

/// Why the host adapter itself discarded one or more gateway facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostDataLossReason {
    /// The host adapter could not retain received gateway facts.
    HostBackpressure,
    /// The host observed a gap in the gateway event-stream sequence.
    ///
    /// This identifies missing stream positions, which are not necessarily
    /// CAN-frame observations.
    GatewaySequenceGap,
}

/// Host-originated evidence that the adapter lost gateway facts.
///
/// This deliberately carries host metadata rather than fabricated gateway
/// sequence/device time. An exact quantity counts facts dropped by the host
/// adapter, not CAN frames and not a gateway-reported loss count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostDataLoss {
    metadata: HostEventMetadata,
    quantity: PhysicalDataLossQuantity,
    reason: HostDataLossReason,
}

impl HostDataLoss {
    /// Creates host evidence for an exact positive or unknown dropped-fact
    /// quantity.
    pub fn new(
        metadata: HostEventMetadata,
        quantity: PhysicalDataLossQuantity,
        reason: HostDataLossReason,
    ) -> Result<Self, PhysicalDataLossError> {
        if matches!(quantity, PhysicalDataLossQuantity::Exact(0)) {
            return Err(PhysicalDataLossError::ZeroDroppedEventCount);
        }
        Ok(Self {
            metadata,
            quantity,
            reason,
        })
    }

    /// Returns the host-originated metadata for this loss fact.
    #[must_use]
    pub const fn metadata(self) -> HostEventMetadata {
        self.metadata
    }

    /// Returns the known exact count or an explicit unknown quantity.
    #[must_use]
    pub const fn quantity(self) -> PhysicalDataLossQuantity {
        self.quantity
    }

    /// Returns the host-side loss reason.
    #[must_use]
    pub const fn reason(self) -> HostDataLossReason {
        self.reason
    }

    /// Returns the unit counted by an exact quantity.
    #[must_use]
    pub const fn counted_unit(self) -> &'static str {
        match self.reason {
            HostDataLossReason::HostBackpressure => {
                "gateway facts dropped by the host adapter, not CAN frames"
            }
            HostDataLossReason::GatewaySequenceGap => {
                "unavailable gateway event-stream facts, not CAN frames"
            }
        }
    }
}

/// A packet/protocol error reported by the gateway boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatewayProtocolFaultKind {
    /// The packet integrity check failed.
    CrcMismatch,
    /// The packet's protocol version is unsupported.
    UnsupportedVersion,
    /// The decoded packet exceeded the bounded protocol limit.
    OversizePacket,
    /// The packet structure was not valid for its declared type.
    MalformedPacket,
}

/// Typed gateway-protocol fault evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GatewayProtocolFault {
    metadata: PhysicalEventMetadata,
    kind: GatewayProtocolFaultKind,
}

/// A packet fault observed by the host adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostProtocolFaultKind {
    /// Legacy coarse rejection. Older recordings used this for both damaged
    /// envelopes and valid packets rejected by session guards. Its cause is
    /// unknown; do not retroactively interpret it as a CRC or CAN wire error.
    CorruptPacket,
    /// COBS framing or delimiter validation failed at the serial boundary.
    PacketFramingInvalid,
    /// The serial envelope's CRC-32C did not match (not a CAN controller CRC).
    PacketCrcMismatch,
    /// A serial packet exceeded the bounded encoder/decoder size.
    PacketTooLarge,
    /// A serial packet was too short or its declared length did not match.
    PacketLengthInvalid,
    /// Unsupported serial version, packet type or reserved envelope flags.
    UnsupportedPacketEnvelope,
    /// A payload-valid observation arrived before a correlated capability.
    /// It cannot establish scope, advance sequence or become a CAN fact.
    EventBeforeCapabilities,
    /// A packet type has no meaning in this receive-side session.
    UnexpectedPacketType,
    /// Capability report arrived with no outstanding capability request.
    UnexpectedCapabilities,
    /// Capability reply did not match the outstanding request ID.
    CapabilityRequestMismatch,
    /// Capability payload failed its strict grammar or semantic validation.
    InvalidCapabilityPayload,
    /// Gateway observation payload failed its strict grammar/identity checks.
    InvalidEventPayload,
    /// Payload-valid packet did not match the established boot/config scope.
    ScopeMismatch,
    /// Payload-valid packet duplicated or went behind the accepted horizon.
    NonAdvancingSequence,
}

/// Typed host-originated protocol fault evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostProtocolFault {
    metadata: HostEventMetadata,
    kind: HostProtocolFaultKind,
}

impl HostProtocolFault {
    /// Creates a host-side protocol fault without fabricated gateway metadata.
    #[must_use]
    pub const fn new(metadata: HostEventMetadata, kind: HostProtocolFaultKind) -> Self {
        Self { metadata, kind }
    }

    /// Returns the host-originated metadata for this fault.
    #[must_use]
    pub const fn metadata(self) -> HostEventMetadata {
        self.metadata
    }

    /// Returns the typed host protocol-fault kind.
    #[must_use]
    pub const fn kind(self) -> HostProtocolFaultKind {
        self.kind
    }
}

impl GatewayProtocolFault {
    /// Creates one gateway protocol fault fact.
    #[must_use]
    pub const fn new(metadata: PhysicalEventMetadata, kind: GatewayProtocolFaultKind) -> Self {
        Self { metadata, kind }
    }

    /// Returns source and timing metadata for this protocol fault.
    #[must_use]
    pub const fn metadata(self) -> PhysicalEventMetadata {
        self.metadata
    }

    /// Returns the typed protocol-fault kind.
    #[must_use]
    pub const fn kind(self) -> GatewayProtocolFaultKind {
        self.kind
    }
}

/// Gateway health state, intentionally distinct from a CAN controller state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatewayHealthState {
    /// The gateway reports normal operation.
    Ready,
    /// The gateway is available but reports a recoverable concern.
    Degraded,
    /// The gateway cannot provide normal service.
    Faulted,
}

/// Typed health fact for one physical gateway.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalGatewayHealth {
    metadata: PhysicalEventMetadata,
    state: GatewayHealthState,
}

impl PhysicalGatewayHealth {
    /// Creates one gateway health fact.
    #[must_use]
    pub const fn new(metadata: PhysicalEventMetadata, state: GatewayHealthState) -> Self {
        Self { metadata, state }
    }

    /// Returns source and timing metadata for this health fact.
    #[must_use]
    pub const fn metadata(self) -> PhysicalEventMetadata {
        self.metadata
    }

    /// Returns the gateway-reported health state.
    #[must_use]
    pub const fn state(self) -> GatewayHealthState {
        self.state
    }
}

/// One fact emitted by a future physical gateway adapter boundary.
///
/// Most facts are gateway-originated and retain [`PhysicalEventMetadata`]. A
/// small set is created by the host adapter itself when no corresponding
/// gateway event exists. Those variants retain [`HostEventMetadata`] rather
/// than inventing a gateway sequence or device timestamp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhysicalGatewayEvent {
    /// A scoped gateway configuration reported its physical CAN capabilities.
    Capabilities(PhysicalAdapterCapabilities),
    /// An adapter capture point observed one immutable raw CAN frame.
    CanFrameObserved(PhysicalCanFrameObserved),
    /// The gateway accepted one correlated request for controller processing.
    TxAccepted(PhysicalTxAccepted),
    /// The gateway later reported a terminal controller outcome.
    TxTerminalResult(PhysicalTxTerminalResult),
    /// The CAN controller reported a state.
    ControllerStateChanged(PhysicalControllerStateChanged),
    /// The gateway or adapter explicitly reported unavailable facts.
    DataLoss(PhysicalDataLoss),
    /// The gateway reported a packet/protocol boundary fault.
    ProtocolFault(GatewayProtocolFault),
    /// The gateway reported its service health.
    Health(PhysicalGatewayHealth),
    /// The host adapter observed or caused unavailable gateway facts.
    HostDataLoss(HostDataLoss),
    /// The host observed a corrupt packet before a valid handshake.
    HostProtocolFault(HostProtocolFault),
    /// The host lost connectivity before it learned a correlated TX outcome.
    HostTxTerminalResultUnknown(HostTxTerminalResultUnknown),
    /// The host observed one established gateway connection close.
    HostGatewayDisconnected(HostGatewayDisconnected),
}

impl PhysicalGatewayEvent {
    /// Returns gateway metadata only for gateway-originated facts.
    #[must_use]
    pub const fn gateway_metadata(&self) -> Option<PhysicalEventMetadata> {
        match self {
            Self::Capabilities(event) => Some(event.metadata()),
            Self::CanFrameObserved(event) => Some(event.metadata()),
            Self::TxAccepted(event) => Some(event.metadata()),
            Self::TxTerminalResult(event) => Some(event.metadata()),
            Self::ControllerStateChanged(event) => Some(event.metadata()),
            Self::DataLoss(event) => Some(event.metadata()),
            Self::ProtocolFault(event) => Some(event.metadata()),
            Self::Health(event) => Some(event.metadata()),
            Self::HostDataLoss(_)
            | Self::HostProtocolFault(_)
            | Self::HostTxTerminalResultUnknown(_)
            | Self::HostGatewayDisconnected(_) => None,
        }
    }

    /// Returns host metadata only for host-originated facts.
    #[must_use]
    pub const fn host_metadata(&self) -> Option<HostEventMetadata> {
        match self {
            Self::HostDataLoss(event) => Some(event.metadata()),
            Self::HostProtocolFault(event) => Some(event.metadata()),
            Self::HostTxTerminalResultUnknown(event) => Some(event.metadata()),
            Self::HostGatewayDisconnected(event) => Some(event.metadata()),
            Self::Capabilities(_)
            | Self::CanFrameObserved(_)
            | Self::TxAccepted(_)
            | Self::TxTerminalResult(_)
            | Self::ControllerStateChanged(_)
            | Self::DataLoss(_)
            | Self::ProtocolFault(_)
            | Self::Health(_) => None,
        }
    }
}

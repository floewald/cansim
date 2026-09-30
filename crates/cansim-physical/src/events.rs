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

/// Timestamp assigned by the host when it received a gateway fact.
///
/// This is intentionally not interchangeable with gateway device time: no
/// synchronization or clock-accuracy claim is implied by the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HostReceiptTimeUs(u64);

impl HostReceiptTimeUs {
    /// Creates one host-supplied receipt timestamp in microseconds.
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

/// Metadata retained on every fact from one physical gateway.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PhysicalEventMetadata {
    scope: PhysicalEventScope,
    stream_sequence: GatewayStreamSequence,
    device_time: PhysicalTimeUs,
    host_received_at: HostReceiptTimeUs,
}

impl PhysicalEventMetadata {
    /// Creates source-aware event metadata.
    ///
    /// `device_time` is a gateway monotonic clock. `host_received_at` is
    /// supplied by the host and is intentionally separate: it must not be
    /// treated as a synchronized replacement for device time.
    #[must_use]
    pub const fn new(
        adapter: AdapterId,
        channel: PhysicalChannelId,
        boot: GatewayBootId,
        configuration: PhysicalConfigEpoch,
        stream_sequence: GatewayStreamSequence,
        device_time: PhysicalTimeUs,
        host_received_at: HostReceiptTimeUs,
    ) -> Self {
        Self {
            scope: PhysicalEventScope::new(adapter, channel, boot, configuration),
            stream_sequence,
            device_time,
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

    /// Returns the gateway's monotonic microsecond timestamp.
    #[must_use]
    pub const fn device_time(self) -> PhysicalTimeUs {
        self.device_time
    }

    /// Returns the host receipt timestamp supplied by the adapter.
    #[must_use]
    pub const fn host_received_at(self) -> HostReceiptTimeUs {
        self.host_received_at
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
    /// The host adapter could not retain received gateway facts.
    HostBackpressure,
    /// The gateway detected that source sequence continuity was lost.
    GatewaySequenceGap,
}

/// Explicit loss evidence; absence of a fact is never silently treated as loss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalDataLoss {
    metadata: PhysicalEventMetadata,
    dropped_event_count: u32,
    reason: PhysicalDataLossReason,
}

impl PhysicalDataLoss {
    /// Creates explicit evidence for a positive number of lost facts.
    pub fn new(
        metadata: PhysicalEventMetadata,
        dropped_event_count: u32,
        reason: PhysicalDataLossReason,
    ) -> Result<Self, PhysicalDataLossError> {
        if dropped_event_count == 0 {
            return Err(PhysicalDataLossError::ZeroDroppedEventCount);
        }
        Ok(Self {
            metadata,
            dropped_event_count,
            reason,
        })
    }

    /// Returns source and timing metadata for this loss evidence.
    #[must_use]
    pub const fn metadata(self) -> PhysicalEventMetadata {
        self.metadata
    }

    /// Returns the reported number of unavailable facts.
    #[must_use]
    pub const fn dropped_event_count(self) -> u32 {
        self.dropped_event_count
    }

    /// Returns the reported loss reason.
    #[must_use]
    pub const fn reason(self) -> PhysicalDataLossReason {
        self.reason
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

/// One fact emitted by a future physical gateway adapter.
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
}

impl PhysicalGatewayEvent {
    /// Returns source and timing metadata regardless of the event kind.
    #[must_use]
    pub const fn metadata(&self) -> PhysicalEventMetadata {
        match self {
            Self::Capabilities(event) => event.metadata(),
            Self::CanFrameObserved(event) => event.metadata(),
            Self::TxAccepted(event) => event.metadata(),
            Self::TxTerminalResult(event) => event.metadata(),
            Self::ControllerStateChanged(event) => event.metadata(),
            Self::DataLoss(event) => event.metadata(),
            Self::ProtocolFault(event) => event.metadata(),
            Self::Health(event) => event.metadata(),
        }
    }
}

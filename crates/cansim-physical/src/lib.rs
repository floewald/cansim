#![forbid(unsafe_code)]

//! Physical-adapter contracts with no serial, driver, or hardware dependency.

pub mod bench_lease;
/// Typed physical-gateway lifecycle, observation, TX, loss, and health facts.
pub mod events;
/// Deterministic in-memory gateway stream for physical-adapter contract tests.
pub mod fake_gateway;
pub mod gateway_capabilities_v3;
/// Pure v2 evidence admission; explicit guarded-evidence mode grants no TX authority.
pub mod gateway_capture_admission_v2;
pub mod gateway_capture_admission_v3;
/// Strict H1.4a receive-side device payloads; no serial or transmit capability.
pub mod gateway_device_payload;
/// Pure v2 session-tagged receive grammar; no current-session admission.
pub mod gateway_evidence_payload_v2;
pub mod gateway_evidence_payload_v3;
/// Optional, read-only first-fault snapshots; no recovery or session authority.
pub mod gateway_fault_payload_v2;
/// Bounded COBS/CRC-32C envelope codec for a future ESP32 gateway stream.
pub mod gateway_packet;
/// Explicit v2 envelope codec only; no session, serial or transmit authority.
pub mod gateway_packet_v2;
pub mod gateway_packet_v3;
/// Explicit schema2 reset/previous-boot diagnostics, never live health evidence.
pub mod gateway_restart_payload_v2;
/// Pure v2 session-control grammar; no lifecycle, transport or authority.
pub mod gateway_session_payload_v2;
pub mod gateway_session_payload_v3;
pub mod gateway_tx_control;
/// Pure scoped v2 H2 request/result grammar; no grant or controller action.
pub mod gateway_tx_payload_v2;
/// Historical guarded-audit values; no persistence ACK or live authority.
pub mod guarded_audit_v1;
/// Source-aware immutable physical-history values, with no live adapter capability.
pub mod history;
/// Bounded recording lifecycle and writer port; no filesystem or live I/O.
pub mod recording;
/// Pure byte-limit decisions for future long-running recording; no file or live I/O.
pub mod recording_size;
/// Finite historical RX-v2 evidence, distinct from live authority and v1 facts.
pub mod session_v2_recording;
pub mod session_v3_recording;

pub use bench_lease::{
    BenchGrant, BenchGrantId, BenchGrantScope, BenchLease, BenchLeaseAdmission, BenchLeaseError,
    BenchLeaseInvalidation, BenchRateLimit, CanFrameRule, GatewayBootId, PhysicalChannelId,
    PhysicalConfigEpoch, PhysicalTimeUs, PhysicalTxRequest,
};
pub use events::{
    CanControllerState, DeviceTimestamp, DeviceTimestampProvenance, GatewayHealthState,
    GatewayProtocolFault, GatewayProtocolFaultKind, GatewayStreamSequence, HostDataLoss,
    HostDataLossReason, HostEventMetadata, HostGatewayDisconnected, HostProtocolFault,
    HostProtocolFaultKind, HostReceiptTimeUs, HostTxTerminalResultUnknown,
    PhysicalAdapterCapabilities, PhysicalAdapterCapabilitiesError, PhysicalCanFrameObserved,
    PhysicalControllerStateChanged, PhysicalDataLoss, PhysicalDataLossError,
    PhysicalDataLossQuantity, PhysicalDataLossReason, PhysicalEventMetadata, PhysicalEventScope,
    PhysicalGatewayEvent, PhysicalGatewayHealth, PhysicalObservationError, PhysicalTxAccepted,
    PhysicalTxControllerFailure, PhysicalTxTerminalOutcome, PhysicalTxTerminalResult,
};
pub use fake_gateway::{FakeGateway, FakeGatewayBuildError, FakeGatewayHost};
pub use gateway_device_payload::{
    GatewayDevicePayloadError, GatewayReceiveByteStream, GatewayReceiveSession, capability_request,
    decode_capability_report, decode_gateway_event, decode_observed_classic_event,
};
pub use gateway_packet::{
    GatewayPacket, GatewayPacketCodec, GatewayPacketDecodeError, GatewayPacketStreamDecoder,
    GatewayPacketType, GatewayPacketValidationError, GatewayProtocolVersion, GatewayRequestId,
};
pub use gateway_tx_control::{
    GatewayArmGrant, GatewayDisarmed, GatewayTxControlError, GatewayTxRejected,
    GatewayTxRejectionReason, GatewayTxResponse, GatewayTxSession, arm_request, decode_arm_grant,
    decode_disarmed, decode_tx_accepted, decode_tx_rejected, decode_tx_terminal, disarm_request,
    move_to_request,
};
pub use history::{
    PhysicalHistoryFact, PhysicalHistorySequence, PhysicalHistorySnapshot, PhysicalHistorySource,
};
pub mod gateway_raw_restart_v3;

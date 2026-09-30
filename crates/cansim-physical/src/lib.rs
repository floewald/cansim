#![forbid(unsafe_code)]

//! Physical-adapter contracts with no serial, driver, or hardware dependency.

pub mod bench_lease;
/// Typed physical-gateway lifecycle, observation, TX, loss, and health facts.
pub mod events;

pub use bench_lease::{
    BenchGrant, BenchGrantId, BenchGrantScope, BenchLease, BenchLeaseAdmission, BenchLeaseError,
    BenchLeaseInvalidation, BenchRateLimit, CanFrameRule, GatewayBootId, PhysicalChannelId,
    PhysicalConfigEpoch, PhysicalTimeUs, PhysicalTxRequest,
};
pub use events::{
    CanControllerState, GatewayHealthState, GatewayProtocolFault, GatewayProtocolFaultKind,
    GatewayStreamSequence, HostReceiptTimeUs, PhysicalAdapterCapabilities,
    PhysicalAdapterCapabilitiesError, PhysicalCanFrameObserved, PhysicalControllerStateChanged,
    PhysicalDataLoss, PhysicalDataLossError, PhysicalDataLossReason, PhysicalEventMetadata,
    PhysicalEventScope, PhysicalGatewayEvent, PhysicalGatewayHealth, PhysicalObservationError,
    PhysicalTxAccepted, PhysicalTxControllerFailure, PhysicalTxTerminalOutcome,
    PhysicalTxTerminalResult,
};

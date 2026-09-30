#![forbid(unsafe_code)]

//! Physical-adapter contracts with no serial, driver, or hardware dependency.

pub mod bench_lease;

pub use bench_lease::{
    BenchGrant, BenchGrantId, BenchGrantScope, BenchLease, BenchLeaseAdmission, BenchLeaseError,
    BenchLeaseInvalidation, BenchRateLimit, CanFrameRule, GatewayBootId, PhysicalChannelId,
    PhysicalConfigEpoch, PhysicalTimeUs, PhysicalTxRequest,
};

//! Read-side comparison of desired CAN settings with explicit capability evidence.
//! No device handle, configuration operation, selection token or TX grant lives here.

use cansim_core::AdapterId;
use cansim_physical::{PhysicalChannelId, PhysicalEventScope, PhysicalHistorySequence};

use crate::{DEVELOPMENT_BENCH_BITRATE, PhysicalCapabilityEvidence};

/// User intent is not discovered hardware state. This first receive-only profile
/// deliberately does not offer FD data-rate or generic physical configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalCanReceiveIntent {
    adapter: AdapterId,
    channel: PhysicalChannelId,
    nominal_bitrate_bps: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidReceiveBitrate;
impl std::fmt::Display for InvalidReceiveBitrate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "desired nominal bitrate must be nonzero")
    }
}
impl std::error::Error for InvalidReceiveBitrate {}

/// An observation assessment, never an arm token or live-readiness assertion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalCanReceiveAssessment {
    NoContinuousCapabilityEvidence,
    WrongAdapter {
        expected: AdapterId,
        observed: AdapterId,
    },
    WrongChannel {
        expected: PhysicalChannelId,
        observed: PhysicalChannelId,
    },
    ClassicCanNotReported,
    NominalBitrateMismatch {
        expected: u32,
        observed: u32,
    },
    ObservedMatch {
        scope: PhysicalEventScope,
        raw_fact: PhysicalHistorySequence,
    },
}

impl PhysicalCanReceiveIntent {
    pub fn new(
        adapter: AdapterId,
        channel: PhysicalChannelId,
        nominal_bitrate_bps: u32,
    ) -> Result<Self, InvalidReceiveBitrate> {
        if nominal_bitrate_bps == 0 {
            return Err(InvalidReceiveBitrate);
        }
        Ok(Self {
            adapter,
            channel,
            nominal_bitrate_bps,
        })
    }

    /// Shares the existing physical fixture bitrate, not the virtual FD fixture.
    #[must_use]
    pub const fn motor_target_v1(adapter: AdapterId, channel: PhysicalChannelId) -> Self {
        Self {
            adapter,
            channel,
            nominal_bitrate_bps: DEVELOPMENT_BENCH_BITRATE,
        }
    }
    #[must_use]
    pub const fn adapter(self) -> AdapterId {
        self.adapter
    }
    #[must_use]
    pub const fn channel(self) -> PhysicalChannelId {
        self.channel
    }
    #[must_use]
    pub const fn nominal_bitrate_bps(self) -> u32 {
        self.nominal_bitrate_bps
    }
    #[must_use]
    pub const fn frame_family_label(self) -> &'static str {
        "Classic CAN receive only"
    }

    /// Extra FD capability does not invalidate a Classic-only request, but this
    /// match verifies neither FD configuration nor the H2 command/lease profile.
    #[must_use]
    pub fn assess(
        self,
        evidence: Option<PhysicalCapabilityEvidence>,
    ) -> PhysicalCanReceiveAssessment {
        let Some(evidence) = evidence else {
            return PhysicalCanReceiveAssessment::NoContinuousCapabilityEvidence;
        };
        let scope = evidence.report.metadata().scope();
        if scope.adapter() != self.adapter {
            return PhysicalCanReceiveAssessment::WrongAdapter {
                expected: self.adapter,
                observed: scope.adapter(),
            };
        }
        if scope.channel() != self.channel {
            return PhysicalCanReceiveAssessment::WrongChannel {
                expected: self.channel,
                observed: scope.channel(),
            };
        }
        if !evidence.report.supports_classic_can() {
            return PhysicalCanReceiveAssessment::ClassicCanNotReported;
        }
        if evidence.report.nominal_bitrate() != self.nominal_bitrate_bps {
            return PhysicalCanReceiveAssessment::NominalBitrateMismatch {
                expected: self.nominal_bitrate_bps,
                observed: evidence.report.nominal_bitrate(),
            };
        }
        PhysicalCanReceiveAssessment::ObservedMatch {
            scope,
            raw_fact: evidence.raw_fact,
        }
    }
}

//! Start-bound recording size policy, separate from source health and authority.
//! These are pure capacity decisions, not storage admission/persistence receipts.
//! The segmented prefix writer supplies encoded costs and enforces the decision;
//! native guarded recording binds it from Settings; legacy finite tools keep
//! their own explicit bounds.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraceLimitBehavior {
    StopRecording,
    ContinueLinkedTrace,
}

/// Explicit logical artifact-byte limits. No guessed production default or
/// filesystem free-space/allocated-block guarantee belongs in this value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordingSizePolicy {
    max_trace_bytes: u64,
    max_run_bytes: u64,
    behavior: TraceLimitBehavior,
}

/// Opening includes headers/link metadata; closure reserves footer/index bytes.
/// The caller owns the format and must include all affected artifact bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceByteOverhead {
    pub opening_bytes: u64,
    pub closing_reserve_bytes: u64,
}

/// Bytes already charged before this candidate append. Run bytes include all
/// earlier traces/closures and the current trace, never just the current file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordingByteUsage {
    pub trace_bytes: u64,
    pub run_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingSizeStopReason {
    TraceSizeLimit,
    TotalRunBudget,
}

/// A Stop here means stop optional recording admission, not stop CAN capture,
/// confirm source Stop, finalize a file or change required command audit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingAppendDecision {
    AppendHere,
    ContinueLinkedTrace,
    Stop(RecordingSizeStopReason),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingSizePolicyError {
    ZeroLimit,
    InvalidOverhead,
    LimitTooSmall,
    InvalidUsage,
    EmptyEntry,
    EntryTooLarge,
}

impl fmt::Display for RecordingSizePolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ZeroLimit => "recording size limits must be positive",
            Self::InvalidOverhead => "recording opening and closure reservations must be positive",
            Self::LimitTooSmall => "recording structure and closure reserve exceed a size limit",
            Self::InvalidUsage => "recording byte accounting violates its bound or closure reserve",
            Self::EmptyEntry => "encoded recording append must not be empty",
            Self::EntryTooLarge => "encoded append cannot fit an empty trace with closure reserved",
        })
    }
}
impl std::error::Error for RecordingSizePolicyError {}

impl RecordingSizePolicy {
    pub fn new(
        max_trace_bytes: u64,
        max_run_bytes: u64,
        behavior: TraceLimitBehavior,
    ) -> Result<Self, RecordingSizePolicyError> {
        if max_trace_bytes == 0 || max_run_bytes == 0 {
            return Err(RecordingSizePolicyError::ZeroLimit);
        }
        Ok(Self {
            max_trace_bytes,
            max_run_bytes,
            behavior,
        })
    }

    #[must_use]
    pub const fn max_trace_bytes(self) -> u64 {
        self.max_trace_bytes
    }
    #[must_use]
    pub const fn max_run_bytes(self) -> u64 {
        self.max_run_bytes
    }
    #[must_use]
    pub const fn trace_limit_behavior(self) -> TraceLimitBehavior {
        self.behavior
    }

    /// Validate minimum structure before a caller creates files. The actual
    /// writer must additionally preflight its admissible entry/format bounds.
    pub fn start_usage(
        self,
        overhead: TraceByteOverhead,
    ) -> Result<RecordingByteUsage, RecordingSizePolicyError> {
        if overhead.opening_bytes == 0 || overhead.closing_reserve_bytes == 0 {
            return Err(RecordingSizePolicyError::InvalidOverhead);
        }
        // Widen before adding: caller-supplied u64 limits/costs near MAX must
        // not wrap into an apparent fit. These fixed-size sums fit in u128.
        let minimum =
            u128::from(overhead.opening_bytes) + u128::from(overhead.closing_reserve_bytes);
        if minimum > u128::from(self.max_trace_bytes) || minimum > u128::from(self.max_run_bytes) {
            return Err(RecordingSizePolicyError::LimitTooSmall);
        }
        Ok(RecordingByteUsage {
            trace_bytes: overhead.opening_bytes,
            run_bytes: overhead.opening_bytes,
        })
    }

    /// Assess a settled accounting snapshot without changing it or doing I/O.
    /// `encoded_append_bytes` includes chunk/index rollover bytes, not merely
    /// a CAN payload. Reassess if usage/candidate costs change before writing.
    /// A linked-trace decision reserves both old and new closures plus opening
    /// metadata; the writer must charge actual completed bytes cumulatively.
    pub fn assess_append(
        self,
        usage: RecordingByteUsage,
        encoded_append_bytes: u64,
        overhead: TraceByteOverhead,
    ) -> Result<RecordingAppendDecision, RecordingSizePolicyError> {
        self.start_usage(overhead)?;
        let trace = u128::from(usage.trace_bytes);
        let run = u128::from(usage.run_bytes);
        let opening = u128::from(overhead.opening_bytes);
        let closing = u128::from(overhead.closing_reserve_bytes);
        let entry = u128::from(encoded_append_bytes);
        let trace_limit = u128::from(self.max_trace_bytes);
        let run_limit = u128::from(self.max_run_bytes);
        if trace < opening
            || run < trace
            || trace + closing > trace_limit
            || run + closing > run_limit
        {
            return Err(RecordingSizePolicyError::InvalidUsage);
        }
        if entry == 0 {
            return Err(RecordingSizePolicyError::EmptyEntry);
        }
        // No amount of next-file creation can fit this append: distinguish
        // invalid sizing from an ordinary limit reached in a nonempty trace.
        if opening + entry + closing > trace_limit {
            return Err(RecordingSizePolicyError::EntryTooLarge);
        }
        if trace + entry + closing <= trace_limit {
            return Ok(if run + entry + closing <= run_limit {
                RecordingAppendDecision::AppendHere
            } else {
                RecordingAppendDecision::Stop(RecordingSizeStopReason::TotalRunBudget)
            });
        }
        if self.behavior == TraceLimitBehavior::StopRecording {
            return Ok(RecordingAppendDecision::Stop(
                RecordingSizeStopReason::TraceSizeLimit,
            ));
        }
        Ok(if run + closing + opening + entry + closing <= run_limit {
            RecordingAppendDecision::ContinueLinkedTrace
        } else {
            RecordingAppendDecision::Stop(RecordingSizeStopReason::TotalRunBudget)
        })
    }
}

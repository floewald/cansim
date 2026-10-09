//! Pure `BenchLeaseV1` admission policy for one physical CAN command class.
//!
//! This is neither an identity system nor an adapter. It is a deterministic
//! host-testable model of the gateway grant rules that future serial firmware
//! and host integration must both honor.

use std::collections::VecDeque;
use std::error::Error;
use std::fmt;

use cansim_core::{AdapterId, CanFrame, CanFrameForm, CanIdentifier};

/// Opaque channel identity in one physical adapter's namespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PhysicalChannelId(u16);

impl PhysicalChannelId {
    #[must_use]
    pub const fn new(value: u16) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn value(self) -> u16 {
        self.0
    }
}

/// Gateway boot identity. A new boot cannot inherit an old transmit grant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GatewayBootId(u64);

impl GatewayBootId {
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Monotonically increasing gateway configuration identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PhysicalConfigEpoch(u64);

impl PhysicalConfigEpoch {
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Adapter/channel/boot/configuration identities bound into one grant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BenchGrantScope {
    adapter: AdapterId,
    channel: PhysicalChannelId,
    boot: GatewayBootId,
    configuration: PhysicalConfigEpoch,
}

impl BenchGrantScope {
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
}

/// Opaque gateway-issued grant identity. It is not a user or authentication
/// token and is never synthesized from a request ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BenchGrantId([u8; 16]);

impl BenchGrantId {
    #[must_use]
    pub const fn from_bytes(value: [u8; 16]) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn bytes(self) -> [u8; 16] {
        self.0
    }
}

/// Monotonic physical-adapter time in microseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PhysicalTimeUs(u64);

impl PhysicalTimeUs {
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Exact raw CAN identity permitted by this narrow lease.
#[derive(Debug, Clone, Copy)]
pub struct CanFrameRule {
    identifier: CanIdentifier,
    form: CanFrameForm,
    payload_length: u8,
    payload_is_valid: fn(&[u8]) -> bool,
}

impl CanFrameRule {
    /// Creates an exact Classic CAN data-frame rule.
    #[must_use]
    pub const fn classic_data(
        identifier: CanIdentifier,
        payload_length: u8,
        payload_is_valid: fn(&[u8]) -> bool,
    ) -> Self {
        Self {
            identifier,
            form: CanFrameForm::ClassicData,
            payload_length,
            payload_is_valid,
        }
    }

    #[must_use]
    pub const fn identifier(self) -> CanIdentifier {
        self.identifier
    }

    #[must_use]
    pub const fn form(self) -> CanFrameForm {
        self.form
    }

    #[must_use]
    pub const fn payload_length(self) -> u8 {
        self.payload_length
    }

    fn permits(self, frame: &CanFrame) -> bool {
        frame.identifier() == self.identifier
            && frame.form() == self.form
            && frame.payload().is_some_and(|payload| {
                payload.len() == usize::from(self.payload_length)
                    && (self.payload_is_valid)(payload)
            })
    }
}

/// Bounded rolling transmit allowance for one grant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BenchRateLimit {
    max_transmits: u16,
    window_us: u64,
}

impl BenchRateLimit {
    /// Creates a positive count/window rate limit.
    pub fn new(max_transmits: u16, window_us: u64) -> Result<Self, BenchRateLimitError> {
        if max_transmits == 0 {
            return Err(BenchRateLimitError::ZeroTransmitAllowance);
        }
        if window_us == 0 {
            return Err(BenchRateLimitError::ZeroWindow);
        }
        Ok(Self {
            max_transmits,
            window_us,
        })
    }

    #[must_use]
    pub const fn max_transmits(self) -> u16 {
        self.max_transmits
    }

    #[must_use]
    pub const fn window_us(self) -> u64 {
        self.window_us
    }
}

/// Invalid rate-limit construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BenchRateLimitError {
    ZeroTransmitAllowance,
    ZeroWindow,
}

impl fmt::Display for BenchRateLimitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroTransmitAllowance => write!(
                formatter,
                "bench rate limit must allow at least one transmit"
            ),
            Self::ZeroWindow => write!(formatter, "bench rate limit window must be positive"),
        }
    }
}

impl Error for BenchRateLimitError {}

/// One grant returned by the gateway after an explicit arm request.
#[derive(Debug, Clone, Copy)]
pub struct BenchGrant {
    id: BenchGrantId,
    scope: BenchGrantScope,
    expires_at: PhysicalTimeUs,
    allowed_frame: CanFrameRule,
    rate_limit: BenchRateLimit,
}

impl BenchGrant {
    #[must_use]
    pub const fn new(
        id: BenchGrantId,
        scope: BenchGrantScope,
        expires_at: PhysicalTimeUs,
        allowed_frame: CanFrameRule,
        rate_limit: BenchRateLimit,
    ) -> Self {
        Self {
            id,
            scope,
            expires_at,
            allowed_frame,
            rate_limit,
        }
    }

    #[must_use]
    pub const fn id(self) -> BenchGrantId {
        self.id
    }
    #[must_use]
    pub const fn expires_at(self) -> PhysicalTimeUs {
        self.expires_at
    }
}

/// A request that must be admitted by the gateway immediately before CAN queue
/// insertion. It contains no general raw-send authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalTxRequest {
    grant_id: BenchGrantId,
    scope: BenchGrantScope,
    frame: CanFrame,
}

impl PhysicalTxRequest {
    #[must_use]
    pub fn new(grant_id: BenchGrantId, scope: BenchGrantScope, frame: CanFrame) -> Self {
        Self {
            grant_id,
            scope,
            frame,
        }
    }
}

/// Explicit reason an active bench lease is invalidated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BenchLeaseInvalidation {
    ExplicitDisarm,
    GatewayReboot,
    ConfigurationChanged,
    Disconnect,
    ControllerFault,
}

/// Successful admission, distinct from controller acceptance or TX outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BenchLeaseAdmission {
    Accepted,
}

/// A non-admitting physical-send policy result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BenchLeaseError {
    Inactive {
        reason: BenchLeaseInvalidation,
    },
    Expired,
    GrantMismatch,
    AdapterMismatch,
    ChannelMismatch,
    BootMismatch,
    ConfigurationMismatch,
    FrameNotPermitted {
        actual_form: CanFrameForm,
        actual_identifier: CanIdentifier,
        actual_payload_length: usize,
    },
    RateLimited,
    NonMonotonicTime,
}

impl fmt::Display for BenchLeaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inactive { reason } => write!(formatter, "bench lease is inactive: {reason:?}"),
            Self::Expired => write!(formatter, "bench lease expired"),
            Self::GrantMismatch => write!(formatter, "bench grant ID does not match active grant"),
            Self::AdapterMismatch => write!(
                formatter,
                "bench request adapter does not match active grant"
            ),
            Self::ChannelMismatch => write!(
                formatter,
                "bench request channel does not match active grant"
            ),
            Self::BootMismatch => write!(
                formatter,
                "bench request boot identity does not match active grant"
            ),
            Self::ConfigurationMismatch => write!(
                formatter,
                "bench request configuration does not match active grant"
            ),
            Self::FrameNotPermitted { .. } => {
                write!(formatter, "CAN frame is outside the narrow bench grant")
            }
            Self::RateLimited => write!(formatter, "bench grant rate limit reached"),
            Self::NonMonotonicTime => write!(formatter, "physical policy clock moved backwards"),
        }
    }
}

impl Error for BenchLeaseError {}

/// Mutable admission state for exactly one active gateway-issued grant.
#[derive(Debug, Clone)]
pub struct BenchLease {
    grant: BenchGrant,
    invalidated: Option<BenchLeaseInvalidation>,
    accepted_at: VecDeque<PhysicalTimeUs>,
    last_evaluated_at: Option<PhysicalTimeUs>,
}

impl BenchLease {
    #[must_use]
    pub fn new(grant: BenchGrant) -> Self {
        Self {
            grant,
            invalidated: None,
            accepted_at: VecDeque::new(),
            last_evaluated_at: None,
        }
    }

    /// Invalidates this grant permanently. The concrete gateway must also
    /// clear pending controller-queue entries before it reports this state.
    pub fn invalidate(&mut self, reason: BenchLeaseInvalidation) {
        self.invalidated = Some(reason);
        self.accepted_at.clear();
    }

    /// Returns the permanent invalidation reason, if this lease is inactive.
    ///
    /// This exposes policy state for adapter lifecycle reporting; it does not
    /// authorize a transmit or reveal a grant identity.
    #[must_use]
    pub const fn invalidation_reason(&self) -> Option<BenchLeaseInvalidation> {
        self.invalidated
    }

    /// Evaluates a request at the gateway's monotonic time immediately before
    /// it enters the CAN-controller queue.
    pub fn admit(
        &mut self,
        now: PhysicalTimeUs,
        request: PhysicalTxRequest,
    ) -> Result<BenchLeaseAdmission, BenchLeaseError> {
        if let Some(reason) = self.invalidated {
            return Err(BenchLeaseError::Inactive { reason });
        }
        if self.last_evaluated_at.is_some_and(|last| now < last) {
            return Err(BenchLeaseError::NonMonotonicTime);
        }
        self.last_evaluated_at = Some(now);
        if now >= self.grant.expires_at {
            return Err(BenchLeaseError::Expired);
        }
        if request.grant_id != self.grant.id {
            return Err(BenchLeaseError::GrantMismatch);
        }
        if request.scope.adapter != self.grant.scope.adapter {
            return Err(BenchLeaseError::AdapterMismatch);
        }
        if request.scope.channel != self.grant.scope.channel {
            return Err(BenchLeaseError::ChannelMismatch);
        }
        if request.scope.boot != self.grant.scope.boot {
            return Err(BenchLeaseError::BootMismatch);
        }
        if request.scope.configuration != self.grant.scope.configuration {
            return Err(BenchLeaseError::ConfigurationMismatch);
        }
        if !self.grant.allowed_frame.permits(&request.frame) {
            return Err(BenchLeaseError::FrameNotPermitted {
                actual_form: request.frame.form(),
                actual_identifier: request.frame.identifier(),
                actual_payload_length: request.frame.payload().map_or(0, <[u8]>::len),
            });
        }
        self.discard_outside_rate_window(now);
        if self.accepted_at.len() >= usize::from(self.grant.rate_limit.max_transmits) {
            return Err(BenchLeaseError::RateLimited);
        }
        self.accepted_at.push_back(now);
        Ok(BenchLeaseAdmission::Accepted)
    }

    fn discard_outside_rate_window(&mut self, now: PhysicalTimeUs) {
        while self.accepted_at.front().is_some_and(|accepted| {
            now.value().saturating_sub(accepted.value()) >= self.grant.rate_limit.window_us
        }) {
            self.accepted_at.pop_front();
        }
    }
}

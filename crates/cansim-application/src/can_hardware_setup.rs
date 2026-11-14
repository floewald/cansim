//! Desired CAN bindings only: no discovery, device handles, configuration I/O,
//! observed capability or authority. Each provider validates its own profile.
use std::fmt;

pub const MAX_CAN_SETUP_BINDINGS: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanChannelBinding {
    network: String,
    provider: String,
    endpoint: String,
    channel: u8,
    nominal_bitrate_bps: u32,
    data_bitrate_bps: Option<u32>,
}
impl CanChannelBinding {
    pub fn new(
        network: impl Into<String>,
        provider: impl Into<String>,
        endpoint: impl Into<String>,
        channel: u8,
        nominal_bitrate_bps: u32,
    ) -> Result<Self, CanSetupError> {
        let (network, provider, endpoint) = (network.into(), provider.into(), endpoint.into());
        for (field, value, limit) in [
            ("network", &network, 64),
            ("provider", &provider, 64),
            ("endpoint", &endpoint, 256),
        ] {
            if value.is_empty()
                || value.len() > limit
                || value.trim() != value
                || value.chars().any(char::is_control)
            {
                return Err(CanSetupError::InvalidField(field));
            }
        }
        if !provider
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_.".contains(&b))
        {
            return Err(CanSetupError::InvalidField("provider"));
        }
        if nominal_bitrate_bps == 0 {
            return Err(CanSetupError::InvalidField("nominal bitrate"));
        }
        Ok(Self {
            network,
            provider,
            endpoint,
            channel,
            nominal_bitrate_bps,
            data_bitrate_bps: None,
        })
    }
    /// Explicit FD intent. This does not negotiate or configure a controller.
    /// Each installed provider must still validate both desired bitrates.
    pub fn new_fd(
        network: impl Into<String>,
        provider: impl Into<String>,
        endpoint: impl Into<String>,
        channel: u8,
        nominal_bitrate_bps: u32,
        data_bitrate_bps: u32,
    ) -> Result<Self, CanSetupError> {
        if data_bitrate_bps == 0 {
            return Err(CanSetupError::InvalidField("data bitrate"));
        }
        let mut binding = Self::new(network, provider, endpoint, channel, nominal_bitrate_bps)?;
        binding.data_bitrate_bps = Some(data_bitrate_bps);
        Ok(binding)
    }
    /// None is Classic-only intent; Some retains the selected FD data rate.
    #[must_use]
    pub const fn data_bitrate_bps(&self) -> Option<u32> {
        self.data_bitrate_bps
    }
    #[must_use]
    pub fn network(&self) -> &str {
        &self.network
    }
    #[must_use]
    pub fn provider_key(&self) -> &str {
        &self.provider
    }
    /// Opaque within the provider namespace, not an ECU role or stable device ID.
    #[must_use]
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }
    #[must_use]
    pub const fn channel(&self) -> u8 {
        self.channel
    }
    #[must_use]
    pub const fn nominal_bitrate_bps(&self) -> u32 {
        self.nominal_bitrate_bps
    }
}

/// Pure validation of installed backend limits, NOT a device capability probe.
/// Provider-specific settings belong to that adapter, not a generic JSON blob.
pub trait CanSetupProvider {
    fn provider_key(&self) -> &'static str;
    fn validate_intent(&self, binding: &CanChannelBinding) -> Result<(), CanSetupError>;
}
fn validate_provider(
    binding: &CanChannelBinding,
    providers: &[&dyn CanSetupProvider],
) -> Result<(), CanSetupError> {
    let mut matching = providers
        .iter()
        .filter(|p| p.provider_key() == binding.provider_key());
    let provider = matching.next().ok_or(CanSetupError::ProviderUnavailable)?;
    if matching.next().is_some() {
        return Err(CanSetupError::AmbiguousProvider);
    }
    provider.validate_intent(binding)
}

/// Process-local setup. Revisions reject stale intent, but are not capabilities
/// or cross-process reconnect identities. Running attempts own separate copies.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CanHardwareSetup {
    revision: u64,
    bindings: Vec<CanChannelBinding>,
}
impl CanHardwareSetup {
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }
    #[must_use]
    pub fn bindings(&self) -> &[CanChannelBinding] {
        &self.bindings
    }
    fn next_revision(&self, expected: u64) -> Result<u64, CanSetupError> {
        if expected != self.revision {
            return Err(CanSetupError::StaleRevision);
        }
        self.revision
            .checked_add(1)
            .ok_or(CanSetupError::RevisionExhausted)
    }
    pub fn set(
        &mut self,
        expected: u64,
        binding: CanChannelBinding,
        providers: &[&dyn CanSetupProvider],
    ) -> Result<(), CanSetupError> {
        let next = self.next_revision(expected)?;
        validate_provider(&binding, providers)?;
        let index = self
            .bindings
            .iter()
            .position(|b| b.network == binding.network);
        if index.is_none() && self.bindings.len() == MAX_CAN_SETUP_BINDINGS {
            return Err(CanSetupError::CapacityExceeded);
        }
        if self.bindings.iter().any(|b| {
            b.network != binding.network
                && b.provider == binding.provider
                && b.endpoint == binding.endpoint
                && b.channel == binding.channel
        }) {
            return Err(CanSetupError::ChannelAlreadyBound);
        }
        // All refusal paths precede mutation; no partial update on stale data.
        if let Some(index) = index {
            self.bindings[index] = binding;
        } else {
            self.bindings.push(binding);
        }
        self.bindings.sort_by(|a, b| a.network.cmp(&b.network));
        self.revision = next;
        Ok(())
    }
    pub fn remove(&mut self, expected: u64, network: &str) -> Result<(), CanSetupError> {
        let next = self.next_revision(expected)?;
        let index = self
            .bindings
            .iter()
            .position(|b| b.network == network)
            .ok_or(CanSetupError::UnknownNetwork)?;
        self.bindings.remove(index);
        self.revision = next;
        Ok(())
    }
    /// Validate a complete loaded setup before replacing any current binding.
    /// The saved revision is deliberately not restored: current stale selections
    /// must remain stale even when a file contains an older identical setup.
    pub fn replace_all(
        &mut self,
        expected: u64,
        bindings: Vec<CanChannelBinding>,
        providers: &[&dyn CanSetupProvider],
    ) -> Result<(), CanSetupError> {
        let next = self.next_revision(expected)?;
        if bindings.len() > MAX_CAN_SETUP_BINDINGS {
            return Err(CanSetupError::CapacityExceeded);
        }
        let mut candidate = Self::default();
        for binding in bindings {
            if candidate
                .bindings
                .iter()
                .any(|b| b.network == binding.network)
            {
                return Err(CanSetupError::InvalidField("duplicate network"));
            }
            candidate.set(candidate.revision(), binding, providers)?;
        }
        self.bindings = candidate.bindings;
        self.revision = next;
        Ok(())
    }
    pub fn resolve(
        &self,
        expected: u64,
        network: &str,
        providers: &[&dyn CanSetupProvider],
    ) -> Result<CanChannelBinding, CanSetupError> {
        if expected != self.revision {
            return Err(CanSetupError::StaleRevision);
        }
        let binding = self
            .bindings
            .iter()
            .find(|b| b.network == network)
            .ok_or(CanSetupError::UnknownNetwork)?;
        validate_provider(binding, providers)?;
        Ok(binding.clone())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanSetupError {
    InvalidField(&'static str),
    StaleRevision,
    RevisionExhausted,
    UnknownNetwork,
    ProviderUnavailable,
    AmbiguousProvider,
    UnsupportedProfile,
    ChannelAlreadyBound,
    CapacityExceeded,
}
impl fmt::Display for CanSetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidField(field) => write!(f, "invalid or oversized CAN setup {field}"),
            Self::StaleRevision => {
                f.write_str("CAN setup changed; refresh and review before using it")
            }
            Self::RevisionExhausted => f.write_str("CAN setup revision exhausted"),
            Self::UnknownNetwork => f.write_str("unknown configured CAN network"),
            Self::ProviderUnavailable => f.write_str("CAN provider is not installed"),
            Self::AmbiguousProvider => f.write_str("ambiguous CAN provider registration"),
            Self::UnsupportedProfile => {
                f.write_str("CAN channel or nominal bitrate is unsupported by this backend profile")
            }
            Self::ChannelAlreadyBound => {
                f.write_str("this provider/endpoint/channel already belongs to another network")
            }
            Self::CapacityExceeded => {
                write!(f, "CAN setup exceeds {MAX_CAN_SETUP_BINDINGS} bindings")
            }
        }
    }
}
impl std::error::Error for CanSetupError {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exhausted_revision_cannot_remove_or_wrap() {
        let mut setup = CanHardwareSetup {
            revision: u64::MAX,
            bindings: vec![],
        };
        assert_eq!(
            setup.remove(u64::MAX, "CAN"),
            Err(CanSetupError::RevisionExhausted)
        );
        assert_eq!(setup.revision(), u64::MAX);
        assert_eq!(
            setup.replace_all(u64::MAX, vec![], &[]),
            Err(CanSetupError::RevisionExhausted)
        );
    }
}

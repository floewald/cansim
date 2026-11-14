//! Saved capture intent only. There is deliberately no opener, live grant or enable method.
use crate::{CanChannelBinding, CanHardwareSetup, CanSetupProvider};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PhysicalCapturePolicy {
    #[default]
    ReadOnly,
    OneCapturePerApproval,
    SelectedChannelUntilRevoked,
}
impl PhysicalCapturePolicy {
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::ReadOnly => "read_only",
            Self::OneCapturePerApproval => "one_capture_per_approval",
            Self::SelectedChannelUntilRevoked => "selected_channel_until_revoked",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptureWorkspaceDefinition {
    id: String,
    name: String,
    target: CanChannelBinding,
    policy: PhysicalCapturePolicy,
}
impl CaptureWorkspaceDefinition {
    pub fn validate(
        id: String,
        name: String,
        target: CanChannelBinding,
        policy: PhysicalCapturePolicy,
        providers: &[&dyn CanSetupProvider],
    ) -> Result<Self, String> {
        if id.is_empty()
            || id.len() > 64
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
        {
            return Err(
                "workspace ID must be 1..64 ASCII letters, digits, hyphen or underscore".into(),
            );
        }
        if name.is_empty()
            || name.len() > 128
            || name.trim() != name
            || name.chars().any(char::is_control)
        {
            return Err(
                "workspace name must be 1..128 bytes without controls or surrounding spaces".into(),
            );
        }
        // Reuse provider-specific validation without moving adapter rules into this layer.
        let mut setup = CanHardwareSetup::default();
        setup
            .set(0, target.clone(), providers)
            .map_err(|e| e.to_string())?;
        Ok(Self {
            id,
            name,
            target,
            policy,
        })
    }
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
    #[must_use]
    pub const fn target(&self) -> &CanChannelBinding {
        &self.target
    }
    #[must_use]
    pub const fn policy(&self) -> PhysicalCapturePolicy {
        self.policy
    }
}

//! Strict, bounded saved intent. Parsing a policy never constructs runtime authority.
use cansim_application::{
    CanChannelBinding, CanSetupProvider, CaptureWorkspaceDefinition, PhysicalCapturePolicy,
};
use serde::{Deserialize, Serialize};
pub const MAX_CAPTURE_WORKSPACE_BYTES: usize = 8192;
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    kind: String,
    id: String,
    name: String,
    target: Target,
    #[serde(default)]
    automation: Automation,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Target {
    network: String,
    provider: String,
    endpoint: String,
    channel: u8,
    nominal_bitrate_bps: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    data_bitrate_bps: Option<u32>,
}
#[derive(Deserialize, Serialize, Default)]
#[serde(deny_unknown_fields)]
struct Automation {
    #[serde(default)]
    physical_capture: Policy,
}
#[derive(Deserialize, Serialize, Default)]
#[serde(rename_all = "snake_case")]
enum Policy {
    #[default]
    ReadOnly,
    OneCapturePerApproval,
    SelectedChannelUntilRevoked,
}
impl From<Policy> for PhysicalCapturePolicy {
    fn from(value: Policy) -> Self {
        match value {
            Policy::ReadOnly => Self::ReadOnly,
            Policy::OneCapturePerApproval => Self::OneCapturePerApproval,
            Policy::SelectedChannelUntilRevoked => Self::SelectedChannelUntilRevoked,
        }
    }
}
impl From<PhysicalCapturePolicy> for Policy {
    fn from(value: PhysicalCapturePolicy) -> Self {
        match value {
            PhysicalCapturePolicy::ReadOnly => Self::ReadOnly,
            PhysicalCapturePolicy::OneCapturePerApproval => Self::OneCapturePerApproval,
            PhysicalCapturePolicy::SelectedChannelUntilRevoked => Self::SelectedChannelUntilRevoked,
        }
    }
}
pub fn parse_capture_workspace_json(
    bytes: &[u8],
    providers: &[&dyn CanSetupProvider],
) -> Result<CaptureWorkspaceDefinition, String> {
    if bytes.len() > MAX_CAPTURE_WORKSPACE_BYTES {
        return Err("capture workspace exceeds 8192 bytes".into());
    }
    // Typed decoding directly from original bytes preserves duplicate-key rejection.
    let doc: Document =
        serde_json::from_slice(bytes).map_err(|e| format!("capture workspace JSON: {e}"))?;
    if doc.version != 1 || doc.kind != "physical-capture-workspace" {
        return Err("expected version 1 physical-capture-workspace".into());
    }
    let t = doc.target;
    let binding = match t.data_bitrate_bps {
        Some(data) => CanChannelBinding::new_fd(
            t.network,
            t.provider,
            t.endpoint,
            t.channel,
            t.nominal_bitrate_bps,
            data,
        ),
        None => CanChannelBinding::new(
            t.network,
            t.provider,
            t.endpoint,
            t.channel,
            t.nominal_bitrate_bps,
        ),
    }
    .map_err(|e| e.to_string())?;
    CaptureWorkspaceDefinition::validate(
        doc.id,
        doc.name,
        binding,
        doc.automation.physical_capture.into(),
        providers,
    )
}
pub fn serialize_capture_workspace_json(
    definition: &CaptureWorkspaceDefinition,
) -> Result<Vec<u8>, String> {
    let t = definition.target();
    let doc = Document {
        version: 1,
        kind: "physical-capture-workspace".into(),
        id: definition.id().into(),
        name: definition.name().into(),
        target: Target {
            network: t.network().into(),
            provider: t.provider_key().into(),
            endpoint: t.endpoint().into(),
            channel: t.channel(),
            nominal_bitrate_bps: t.nominal_bitrate_bps(),
            data_bitrate_bps: t.data_bitrate_bps(),
        },
        automation: Automation {
            physical_capture: definition.policy().into(),
        },
    };
    let bytes = serde_json::to_vec_pretty(&doc).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_CAPTURE_WORKSPACE_BYTES {
        return Err("capture workspace exceeds 8192 bytes".into());
    }
    Ok(bytes)
}

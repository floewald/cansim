use cansim_application::{
    CanChannelBinding, CanSetupError, CanSetupProvider, PhysicalCapturePolicy,
};
use cansim_workspace_local::{parse_capture_workspace_json, serialize_capture_workspace_json};
struct Provider;
impl CanSetupProvider for Provider {
    fn provider_key(&self) -> &'static str {
        "esp32-c5-wire3-rx"
    }
    fn validate_intent(&self, _: &CanChannelBinding) -> Result<(), CanSetupError> {
        Ok(())
    }
}
const SOURCE: &str = include_str!("../../../examples/capture-workspace/c5-receive.json");
#[test]
fn all_policies_roundtrip_as_inert_data_and_missing_policy_defaults_read_only() {
    for (key, policy) in [
        ("read_only", PhysicalCapturePolicy::ReadOnly),
        (
            "one_capture_per_approval",
            PhysicalCapturePolicy::OneCapturePerApproval,
        ),
        (
            "selected_channel_until_revoked",
            PhysicalCapturePolicy::SelectedChannelUntilRevoked,
        ),
    ] {
        let source = SOURCE.replace("read_only", key);
        let definition = parse_capture_workspace_json(source.as_bytes(), &[&Provider]).unwrap();
        assert_eq!(definition.policy(), policy);
        let encoded = serialize_capture_workspace_json(&definition).unwrap();
        assert_eq!(
            parse_capture_workspace_json(&encoded, &[&Provider]).unwrap(),
            definition
        );
        let object: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(object["automation"].as_object().unwrap().len(), 1);
        assert_eq!(object.as_object().unwrap().len(), 6);
    }
    let mut old: serde_json::Value = serde_json::from_str(SOURCE).unwrap();
    old.as_object_mut().unwrap().remove("automation");
    assert_eq!(
        parse_capture_workspace_json(&serde_json::to_vec(&old).unwrap(), &[&Provider])
            .unwrap()
            .policy(),
        PhysicalCapturePolicy::ReadOnly
    );
    assert!(parse_capture_workspace_json(SOURCE.as_bytes(), &[]).is_err());
}
#[test]
fn malformed_duplicates_and_smuggled_runtime_authority_refuse_before_a_definition() {
    for source in [
        SOURCE.replace("read_only", "enabled"),
        SOURCE.replace("\"read_only\"", "null"),
        SOURCE.replace("\"version\": 1", "\"version\": 1, \"version\": 1"),
        SOURCE.replace(
            "\"physical_capture\": \"read_only\"",
            "\"physical_capture\": \"read_only\", \"physical_capture\": \"read_only\"",
        ),
        SOURCE.replace("\"channel\": 0", "\"channel\": 0, \"channel\": 0"),
        SOURCE.replace("\"version\": 1", "\"version\": 1, \"enabled\": true"),
        SOURCE.replace(
            "\"physical_capture\": \"read_only\"",
            "\"physical_capture\": \"read_only\", \"grant\": \"yes\"",
        ),
        SOURCE.replace("\"channel\": 0", "\"channel\": 0, \"remaining_uses\": 1"),
        SOURCE.replace("c5-receive-example", "bad id"),
        SOURCE.replace("/dev/REPLACE-ME", " leading-space"),
        SOURCE.replace("physical-capture-workspace", "virtual-motor-project"),
        SOURCE.replace("\"version\": 1", "\"version\": 2"),
        format!("{SOURCE}{}", " ".repeat(8192)),
    ] {
        assert!(
            parse_capture_workspace_json(source.as_bytes(), &[&Provider]).is_err(),
            "{source}"
        );
    }
}

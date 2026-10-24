//! Strict wire DTO for declarations; application owns their semantic checks.
use cansim_application::{ServoDemoPreflight, ServoDemoPreflightSpec};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct NativeServoPreflight {
    pub pwm_gpio: u8,
    pub ecu_image_sha256: String,
    pub external_power_verified: bool,
    pub connector_pinout_verified: bool,
    pub common_ground_verified: bool,
    pub independent_power_off_verified: bool,
    pub mechanical_clearance_verified: bool,
    pub ecu_servo_config_verified: bool,
}
impl NativeServoPreflight {
    pub fn validate(&self) -> Result<ServoDemoPreflight, String> {
        ServoDemoPreflight::validate(ServoDemoPreflightSpec {
            pwm_gpio: self.pwm_gpio,
            ecu_image_sha256: self.ecu_image_sha256.clone(),
            external_power_verified: self.external_power_verified,
            connector_pinout_verified: self.connector_pinout_verified,
            common_ground_verified: self.common_ground_verified,
            independent_power_off_verified: self.independent_power_off_verified,
            mechanical_clearance_verified: self.mechanical_clearance_verified,
            ecu_servo_config_verified: self.ecu_servo_config_verified,
        })
    }
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct NativeServoDemoSnapshot {
    pub preflight: NativeServoPreflight,
    pub neutral_required: bool,
}

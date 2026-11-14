//! Operator declarations for the isolated optional servo demo, not discovery.
use crate::GuardedWorkspaceActions;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServoDemoPreflightSpec {
    pub pwm_gpio: u8,
    pub ecu_image_sha256: String,
    pub external_power_verified: bool,
    pub connector_pinout_verified: bool,
    pub common_ground_verified: bool,
    pub independent_power_off_verified: bool,
    pub mechanical_clearance_verified: bool,
    pub ecu_servo_config_verified: bool,
}

/// Validation proves complete declarations, not that the hardware matches them.
/// A caller must still perform fresh physical preflight before actual HIL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServoDemoPreflight(ServoDemoPreflightSpec);
impl ServoDemoPreflight {
    pub fn validate(spec: ServoDemoPreflightSpec) -> Result<Self, String> {
        if !matches!(spec.pwm_gpio, 18 | 19 | 23 | 25 | 26 | 27 | 32 | 33) {
            return Err(
                "servo PWM GPIO must be a verified free ECU pin: 18,19,23,25,26,27,32,33".into(),
            );
        }
        if spec.ecu_image_sha256.len() != 64
            || !spec
                .ecu_image_sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err("ECU image SHA256 requires exactly64 lowercase hex characters".into());
        }
        for (present, name) in [
            (
                spec.external_power_verified,
                "external regulated5V supply with at least2A available",
            ),
            (
                spec.connector_pinout_verified,
                "actual servo connector pinout",
            ),
            (
                spec.common_ground_verified,
                "external-supply/ECU shared ground",
            ),
            (
                spec.independent_power_off_verified,
                "independent physical servo power-off",
            ),
            (
                spec.mechanical_clearance_verified,
                "clear servo horn/mechanism",
            ),
            (
                spec.ecu_servo_config_verified,
                "selected servo-enabled ECU image/GPIO and no boot pulse",
            ),
        ] {
            if !present {
                return Err(format!("servo preflight missing confirmation: {name}"));
            }
        }
        Ok(Self(spec))
    }
    #[must_use]
    pub const fn spec(&self) -> &ServoDemoPreflightSpec {
        &self.0
    }

    pub fn validate_actions(&self, actions: &GuardedWorkspaceActions) -> Result<(), String> {
        if let Some(action) = actions
            .actions()
            .iter()
            .find(|a| !(400..=600).contains(&a.target_ticks))
        {
            return Err(format!(
                "servo workspace action {:?}: target must be400..600 ticks; neutral500 uses its separate explicit action",
                action.id
            ));
        }
        if actions.panel().is_some_and(|panel| panel.widgets.iter().any(|widget| matches!(widget,
            crate::MotorWorkspaceWidget::TargetInput { minimum, maximum, .. } if *minimum<400 || *maximum>600))) {
            return Err("powered servo input range must remain within 400..600 ticks".into());
        }
        Ok(())
    }
}

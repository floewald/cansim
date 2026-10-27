use cansim_application::*;

fn spec() -> ServoDemoPreflightSpec {
    ServoDemoPreflightSpec {
        pwm_gpio: 25,
        ecu_image_sha256: "ab".repeat(32),
        external_power_verified: true,
        connector_pinout_verified: true,
        common_ground_verified: true,
        independent_power_off_verified: true,
        mechanical_clearance_verified: true,
        ecu_servo_config_verified: true,
    }
}

#[test]
fn servo_preflight_requires_each_assertion_exact_image_and_supported_gpio() {
    let valid = ServoDemoPreflight::validate(spec()).unwrap();
    assert_eq!(valid.spec(), &spec());
    for gpio in [18, 19, 23, 25, 26, 27, 32, 33] {
        let mut candidate = spec();
        candidate.pwm_gpio = gpio;
        assert!(ServoDemoPreflight::validate(candidate).is_ok());
    }
    for gpio in [0, 1, 3, 6, 12, 21, 22, 34, 255] {
        let mut candidate = spec();
        candidate.pwm_gpio = gpio;
        assert!(ServoDemoPreflight::validate(candidate).is_err());
    }
    for missing in 0..6 {
        let mut candidate = spec();
        match missing {
            0 => candidate.external_power_verified = false,
            1 => candidate.connector_pinout_verified = false,
            2 => candidate.common_ground_verified = false,
            3 => candidate.independent_power_off_verified = false,
            4 => candidate.mechanical_clearance_verified = false,
            _ => candidate.ecu_servo_config_verified = false,
        }
        assert!(ServoDemoPreflight::validate(candidate).is_err());
    }
    for hash in [
        "".into(),
        "a".repeat(63),
        "g".repeat(64),
        "A".repeat(64),
        format!("{}\n", "a".repeat(64)),
    ] {
        let mut candidate = spec();
        candidate.ecu_image_sha256 = hash;
        assert!(ServoDemoPreflight::validate(candidate).is_err());
    }
}

#[test]
fn servo_workspace_range_is_independent_of_virtual_validity_and_does_not_add_neutral() {
    let preflight = ServoDemoPreflight::validate(spec()).unwrap();
    let definition = |low, high| {
        MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
            panel: None,
            cyclic_command: None,
            version: 1,
            profile: "motor-target-v1".into(),
            mode: "virtual".into(),
            name: "Servo presets".into(),
            status_period_ms: 100,
            actions: vec![
                MotorWorkspaceAction {
                    id: "left".into(),
                    target_ticks: low,
                },
                MotorWorkspaceAction {
                    id: "right".into(),
                    target_ticks: high,
                },
            ],
        })
        .unwrap()
    };
    let safe = GuardedWorkspaceActions::from_definition(&definition(400, 600)).unwrap();
    preflight.validate_actions(&safe).unwrap();
    assert_eq!(
        safe.actions().len(),
        2,
        "neutral is not an injected workspace target"
    );
    for (low, high) in [(399, 600), (400, 601), (250, 750)] {
        let virtual_definition = definition(low, high);
        assert_eq!(virtual_definition.spec().mode, "virtual");
        assert!(
            preflight
                .validate_actions(
                    &GuardedWorkspaceActions::from_definition(&virtual_definition).unwrap()
                )
                .is_err()
        );
    }
}

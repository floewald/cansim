use cansim_application::{
    MotorWorkspaceIndicatorSource, MotorWorkspaceSession, MotorWorkspaceValueSource,
    MotorWorkspaceWidget, ServoPanelDraft, build_servo_panel,
};

fn draft() -> ServoPanelDraft {
    ServoPanelDraft {
        panel_title: "Demo panel".into(),
        low_label: "Close".into(),
        low_target_ticks: 0,
        high_label: "Open".into(),
        high_target_ticks: 1000,
    }
}

#[test]
fn template_builds_a_valid_virtual_panel_and_its_buttons_drive_the_real_session() {
    let definition = build_servo_panel(&draft()).unwrap();
    let spec = definition.spec();
    assert_eq!(
        (
            spec.version,
            spec.mode.as_str(),
            spec.profile.as_str(),
            spec.name.as_str(),
            spec.status_period_ms
        ),
        (2, "virtual", "motor-target-v1", "Custom servo panel", 100)
    );
    assert!(spec.cyclic_command.is_none());
    let mut session = MotorWorkspaceSession::new(definition);
    let ready = session.snapshot().unwrap();
    let panel = ready.panel.unwrap();
    assert_eq!(panel.title, "Demo panel");
    assert_eq!(
        panel.widgets,
        vec![
            MotorWorkspaceWidget::Button {
                label: "Close".into(),
                action_id: "low".into()
            },
            MotorWorkspaceWidget::Button {
                label: "Open".into(),
                action_id: "high".into()
            },
            MotorWorkspaceWidget::Value {
                label: "Requested target".into(),
                source: MotorWorkspaceValueSource::RequestedTargetTicks
            },
            MotorWorkspaceWidget::Value {
                label: "Reported target".into(),
                source: MotorWorkspaceValueSource::ReportedTargetTicks
            },
            MotorWorkspaceWidget::Value {
                label: "ECU-reported model position".into(),
                source: MotorWorkspaceValueSource::ReportedActualTicks
            },
            MotorWorkspaceWidget::Indicator {
                label: "Status received".into(),
                source: MotorWorkspaceIndicatorSource::StatusAvailable
            },
        ]
    );
    session.start().unwrap();
    session.apply_action("high").unwrap();
    assert_eq!(
        session.snapshot().unwrap().requested_target_ticks,
        Some(1000)
    );
    session.advance_by_ms(100).unwrap();
    let high = session.snapshot().unwrap();
    let status = high.latest_status.unwrap();
    assert_eq!((status.target_ticks, status.actual_ticks), (1000, 10));
    assert!(
        high.observations
            .iter()
            .any(|raw| raw.sequence == status.raw_sequence)
    );
    session.apply_action("low").unwrap();
    session.advance_by_ms(100).unwrap();
    let low = session.snapshot().unwrap().latest_status.unwrap();
    assert_eq!((low.target_ticks, low.actual_ticks), (0, 0));
}

#[test]
fn all_user_text_uses_the_existing_utf8_byte_and_plain_text_contract() {
    for text in [
        "".to_owned(),
        "  ".to_owned(),
        "bad\ntext".to_owned(),
        "x".repeat(121),
        "ä".repeat(61),
    ] {
        for field in 0..3 {
            let mut value = draft();
            match field {
                0 => value.panel_title = text.clone(),
                1 => value.low_label = text.clone(),
                _ => value.high_label = text.clone(),
            }
            assert!(
                build_servo_panel(&value).is_err(),
                "invalid text accepted for field {field}"
            );
        }
    }
    let mut boundary = draft();
    boundary.panel_title = "ä".repeat(60);
    boundary.low_label = "x".repeat(120);
    boundary.high_label = "好".repeat(40);
    assert!(build_servo_panel(&boundary).is_ok());
}

#[test]
fn invalid_target_refuses_without_producing_a_definition() {
    let mut value = draft();
    value.low_target_ticks = 1001;
    assert!(build_servo_panel(&value).is_err());
    value = draft();
    value.high_target_ticks = 1001;
    assert!(build_servo_panel(&value).is_err());
}

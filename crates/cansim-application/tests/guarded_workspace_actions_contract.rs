use cansim_application::{
    GuardedWorkspaceActions, MotorWorkspaceAction, MotorWorkspaceDefinition, MotorWorkspaceSpec,
};

#[test]
fn copied_workspace_actions_resolve_exact_names_without_granting_or_running() {
    let definition = MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
        panel: None,
        cyclic_command: None,
        version: 1,
        profile: "motor-target-v1".into(),
        mode: "virtual".into(),
        name: "Named bench".into(),
        status_period_ms: 20,
        actions: vec![
            MotorWorkspaceAction {
                id: "up".into(),
                target_ticks: 725,
            },
            MotorWorkspaceAction {
                id: "down".into(),
                target_ticks: 250,
            },
        ],
    })
    .unwrap();
    let copied = GuardedWorkspaceActions::from_definition(&definition).unwrap();
    assert_eq!(copied.name(), "Named bench");
    assert_eq!(copied.actions(), definition.spec().actions);
    assert_eq!(copied.target_for("up").unwrap(), 725);
    assert_eq!(copied.target_for("down").unwrap(), 250);
    for invalid in ["", "UP", "up ", "unknown"] {
        assert!(copied.target_for(invalid).is_err());
    }
    assert!(copied.panel().is_none());
    // Preparing a map neither changes the inert definition nor constructs a
    // scenario/physical permission. The selected owner admits dispatch later.
    assert_eq!(definition.spec().mode, "virtual");
    assert_eq!(definition.spec().status_period_ms, 20);
}

#[test]
fn validated_panel_is_copied_with_its_action_map_not_a_virtual_session() {
    use cansim_application::{MotorWorkspacePanel, MotorWorkspaceWidget};
    let original = MotorWorkspacePanel {
        title: "Physical presentation".into(),
        widgets: vec![MotorWorkspaceWidget::Button {
            label: "Low".into(),
            action_id: "low".into(),
        }],
    };
    let definition = MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
        version: 2,
        profile: "motor-target-v1".into(),
        mode: "virtual".into(),
        name: "Copied panel".into(),
        status_period_ms: 20,
        actions: vec![
            MotorWorkspaceAction {
                id: "low".into(),
                target_ticks: 400,
            },
            MotorWorkspaceAction {
                id: "high".into(),
                target_ticks: 600,
            },
        ],
        panel: Some(original.clone()),
        cyclic_command: None,
    })
    .unwrap();
    let copied = GuardedWorkspaceActions::from_definition(&definition).unwrap();
    assert_eq!(copied.panel(), Some(&original));
    assert_eq!(copied.target_for("low").unwrap(), 400);
    assert_eq!(definition.spec().mode, "virtual");
}

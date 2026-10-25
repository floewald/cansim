use cansim_application::{
    GuardedWorkspaceActions, MotorWorkspaceAction, MotorWorkspaceDefinition, MotorWorkspaceSpec,
};

#[test]
fn copied_workspace_actions_resolve_exact_names_without_granting_or_running() {
    let definition = MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
        panel: None,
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
    let copied = GuardedWorkspaceActions::from_definition(&definition);
    assert_eq!(copied.name(), "Named bench");
    assert_eq!(copied.actions(), definition.spec().actions);
    assert_eq!(copied.target_for("up").unwrap(), 725);
    assert_eq!(copied.target_for("down").unwrap(), 250);
    for invalid in ["", "UP", "up ", "unknown"] {
        assert!(copied.target_for(invalid).is_err());
    }
    // Preparing a map neither changes the inert definition nor constructs a
    // scenario/physical permission. The selected owner admits dispatch later.
    assert_eq!(definition.spec().mode, "virtual");
    assert_eq!(definition.spec().status_period_ms, 20);
}

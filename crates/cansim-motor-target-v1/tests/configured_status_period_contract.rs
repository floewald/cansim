use cansim_core::{CanJournalPayload, VirtualInstant};
use cansim_motor_target_v1::{
    MOTOR_STATUS_CLASSIC_ID, MotorTargetScenario, TargetCommand, decode_motor_status,
};

#[test]
fn configured_publication_uses_existing_sampled_model_and_has_no_drift() {
    let mut scenario = MotorTargetScenario::with_status_period_ms(20).unwrap();
    scenario
        .send_controller_command(TargetCommand::move_to(750).unwrap())
        .unwrap();
    scenario
        .advance_to(VirtualInstant::from_nanos(100_000_000))
        .unwrap();
    let statuses: Vec<_> = scenario
        .journal()
        .entries()
        .iter()
        .filter_map(|entry| match entry.payload() {
            CanJournalPayload::FrameObserved(observation)
                if observation.frame().identifier().raw() == MOTOR_STATUS_CLASSIC_ID =>
            {
                Some((
                    entry.at().as_nanos(),
                    decode_motor_status(observation.frame()).unwrap(),
                ))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        statuses.iter().map(|(at, _)| *at).collect::<Vec<_>>(),
        [20_000_000, 40_000_000, 60_000_000, 80_000_000, 100_000_000]
    );
    assert_eq!(statuses[0].1.actual_position_ticks(), 2);
    assert_eq!(statuses[0].1.target_position_ticks(), 750);
    assert_eq!(statuses[4].1.actual_position_ticks(), 10);
}

#[test]
fn invalid_status_periods_are_rejected_before_scheduling() {
    for period in [0, 1, 9, 11, 1_001, u64::MAX] {
        assert!(
            MotorTargetScenario::with_status_period_ms(period).is_err(),
            "{period}"
        );
    }
    for period in [10, 100, 1_000] {
        assert!(MotorTargetScenario::with_status_period_ms(period).is_ok());
    }
}

#[test]
fn explicit_default_configuration_preserves_existing_journal() {
    let mut original = MotorTargetScenario::new();
    let mut configured = MotorTargetScenario::with_status_period_ms(100).unwrap();
    for scenario in [&mut original, &mut configured] {
        scenario
            .send_controller_command(TargetCommand::move_to(30).unwrap())
            .unwrap();
        scenario
            .advance_to(VirtualInstant::from_nanos(500_000_000))
            .unwrap();
    }
    assert_eq!(original.journal().entries(), configured.journal().entries());
}

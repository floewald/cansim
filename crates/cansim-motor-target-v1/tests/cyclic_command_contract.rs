use cansim_core::{CanJournalPayload, VirtualInstant};
use cansim_motor_target_v1::{MotorTargetScenario, TargetCommand};

fn commands(scenario: &MotorTargetScenario) -> Vec<(u64, Vec<u8>)> {
    scenario
        .journal()
        .entries()
        .iter()
        .filter_map(|entry| {
            let CanJournalPayload::FrameObserved(raw) = entry.payload() else {
                return None;
            };
            (raw.frame().identifier().raw() == 0x100).then(|| {
                (
                    entry.at().as_nanos(),
                    raw.frame().payload().unwrap().to_vec(),
                )
            })
        })
        .collect()
}

#[test]
fn cyclic_deadlines_use_latest_staged_input_and_next_future_plant_tick() {
    let mut scenario = MotorTargetScenario::with_cyclic_command_ms(20, 20).unwrap();
    // Empty deadlines have no input to send; reading never emits one either.
    scenario
        .advance_to(VirtualInstant::from_nanos(20_000_000))
        .unwrap();
    assert!(commands(&scenario).is_empty());
    scenario
        .stage_cyclic_command(TargetCommand::move_to(400).unwrap())
        .unwrap();
    scenario
        .stage_cyclic_command(TargetCommand::move_to(600).unwrap())
        .unwrap();
    assert!(commands(&scenario).is_empty());
    scenario
        .advance_to(VirtualInstant::from_nanos(40_000_000))
        .unwrap();
    assert_eq!(commands(&scenario), vec![(40_000_000, vec![0x58, 0x02, 1])]);
    assert_eq!(scenario.motor_state().position_ticks(), 0);
    scenario
        .advance_to(VirtualInstant::from_nanos(50_000_000))
        .unwrap();
    assert_eq!(scenario.motor_state().position_ticks(), 1);
    // The 40ms boundary has completed. A later action cannot rewrite it.
    scenario
        .stage_cyclic_command(TargetCommand::move_to(400).unwrap())
        .unwrap();
    scenario
        .advance_to(VirtualInstant::from_nanos(60_000_000))
        .unwrap();
    assert_eq!(commands(&scenario)[1], (60_000_000, vec![0x90, 0x01, 1]));
    assert_eq!(scenario.motor_state().position_ticks(), 2);
}

#[test]
fn cyclic_big_and_chunked_advances_have_identical_journals_without_drift() {
    let create = || {
        let mut scenario = MotorTargetScenario::with_cyclic_command_ms(100, 30).unwrap();
        scenario
            .stage_cyclic_command(TargetCommand::move_to(600).unwrap())
            .unwrap();
        scenario
    };
    let mut one = create();
    one.advance_to(VirtualInstant::from_nanos(100_000_000))
        .unwrap();
    let mut chunked = create();
    for nanos in [17_000_000, 30_000_000, 61_000_000, 100_000_000] {
        chunked
            .advance_to(VirtualInstant::from_nanos(nanos))
            .unwrap();
    }
    assert_eq!(one.journal().entries(), chunked.journal().entries());
    assert_eq!(
        commands(&one).iter().map(|(at, _)| *at).collect::<Vec<_>>(),
        [30_000_000, 60_000_000, 90_000_000]
    );
    assert_eq!(one.motor_state().position_ticks(), 7);
}

#[test]
fn invalid_period_and_cyclic_staging_on_legacy_scenario_are_refused() {
    for period in [0, 1, 11, 1001, u64::MAX] {
        assert!(MotorTargetScenario::with_cyclic_command_ms(100, period).is_err());
    }
    let mut legacy = MotorTargetScenario::new();
    assert!(
        legacy
            .stage_cyclic_command(TargetCommand::move_to(600).unwrap())
            .is_err()
    );
    assert!(commands(&legacy).is_empty());
    legacy
        .send_controller_command(TargetCommand::move_to(600).unwrap())
        .unwrap();
    assert_eq!(commands(&legacy)[0].0, 0);
    legacy
        .advance_to(VirtualInstant::from_nanos(10_000_000))
        .unwrap();
    assert_eq!(legacy.motor_state().position_ticks(), 1);
}

#[test]
fn coincident_cyclic_tx_cannot_enter_an_older_eligible_input_batch() {
    use cansim_motor_target_v1::decode_motor_status;
    let mut scenario = MotorTargetScenario::with_cyclic_command_ms(10, 10).unwrap();
    scenario
        .stage_cyclic_command(TargetCommand::move_to(600).unwrap())
        .unwrap();
    scenario
        .advance_to(VirtualInstant::from_nanos(10_000_000))
        .unwrap();
    scenario
        .stage_cyclic_command(TargetCommand::move_to(400).unwrap())
        .unwrap();
    scenario
        .advance_to(VirtualInstant::from_nanos(20_000_000))
        .unwrap();
    let last = |scenario: &MotorTargetScenario| {
        scenario
            .journal()
            .entries()
            .iter()
            .rev()
            .find_map(|entry| match entry.payload() {
                CanJournalPayload::FrameObserved(raw) => decode_motor_status(raw.frame()).ok(),
                _ => None,
            })
            .unwrap()
    };
    assert_eq!(commands(&scenario)[1], (20_000_000, vec![0x90, 0x01, 1]));
    assert_eq!(last(&scenario).target_position_ticks(), 600);
    assert_eq!(last(&scenario).actual_position_ticks(), 1);
    scenario
        .advance_to(VirtualInstant::from_nanos(30_000_000))
        .unwrap();
    assert_eq!(last(&scenario).target_position_ticks(), 400);
}

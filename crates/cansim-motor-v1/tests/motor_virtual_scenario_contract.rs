use cansim_core::{CanFrame, CanIdentifier, CanJournalPayload, VirtualInstant};
use cansim_motor_v1::{
    MOTOR_COMMAND_ID, MOTOR_STATUS_FD_ID, MotorCommand, MotorDirection, MotorScenario,
    decode_motor_status,
};

const ONE_TICK: u64 = 10_000_000;
const TWO_TICKS: u64 = 20_000_000;
const FIRST_STATUS_PUBLISH: u64 = 100_000_000;
const ONE_SECOND: u64 = 1_000_000_000;
const TEN_SECONDS: u64 = 10_000_000_000;
const TWENTY_SECONDS: u64 = 20_000_000_000;

#[test]
fn controller_command_drives_the_plant_and_publishes_fd_status_on_virtual_time() {
    let mut scenario = MotorScenario::new();
    scenario.send_controller_command(forward(100)).unwrap();

    scenario
        .advance_to(VirtualInstant::from_nanos(ONE_SECOND))
        .unwrap();

    assert_eq!(scenario.now(), VirtualInstant::from_nanos(ONE_SECOND));
    assert_eq!(scenario.motor_state().position_ticks(), 100);
    assert!(scenario.motor_state().moving());
    assert_eq!(scenario.motor_state().direction(), MotorDirection::Forward);

    let status_frames = scenario.drain_controller_received_frames().unwrap();
    assert_eq!(status_frames.len(), 10);
    let status = decode_motor_status(status_frames.last().unwrap()).unwrap();
    assert_eq!(status.position_ticks(), 100);
    assert!(status.moving());
    assert_eq!(status.direction(), MotorDirection::Forward);
    assert_eq!(status.speed_percent(), 100);
    assert_eq!(status.rolling_counter(), 9);

    let observations: Vec<_> = scenario.journal().frame_observations().collect();
    assert_eq!(observations.len(), 11, "one command and ten status frames");
    assert_eq!(observations[0].frame().identifier().raw(), MOTOR_COMMAND_ID);
    assert!(
        observations[1..]
            .iter()
            .all(|observation| observation.frame().identifier().raw() == MOTOR_STATUS_FD_ID)
    );
    assert_eq!(observations[1].frame(), &status_frames[0]);
}

#[test]
fn no_canonical_status_observation_exists_before_the_first_publish_boundary() {
    let mut scenario = MotorScenario::new();

    scenario
        .advance_to(VirtualInstant::from_nanos(FIRST_STATUS_PUBLISH - 1))
        .unwrap();

    assert!(scenario.controller_received_frames().unwrap().is_empty());
    assert!(scenario.journal().entries().iter().all(|entry| {
        !matches!(entry.payload(), CanJournalPayload::FrameObserved(observation)
            if decode_motor_status(observation.frame()).is_ok())
    }));

    scenario
        .advance_to(VirtualInstant::from_nanos(FIRST_STATUS_PUBLISH))
        .unwrap();

    let status_entry = scenario
        .journal()
        .entries()
        .iter()
        .find(|entry| {
            matches!(entry.payload(), CanJournalPayload::FrameObserved(observation)
                if decode_motor_status(observation.frame()).is_ok())
        })
        .expect("the first scheduled status publication is observed at 100 ms");
    assert_eq!(
        status_entry.at(),
        VirtualInstant::from_nanos(FIRST_STATUS_PUBLISH)
    );
}

#[test]
fn command_is_applied_at_the_next_future_plant_tick_before_the_same_time_plant_update() {
    let mut scenario = MotorScenario::new();
    scenario.send_controller_command(forward(100)).unwrap();

    scenario
        .advance_to(VirtualInstant::from_nanos(ONE_TICK - 1))
        .unwrap();
    assert_eq!(scenario.motor_state().position_centi_ticks(), 0);

    scenario
        .advance_to(VirtualInstant::from_nanos(ONE_TICK))
        .unwrap();
    assert_eq!(scenario.motor_state().position_centi_ticks(), 100);
    assert!(scenario.motor_state().moving());
}

#[test]
fn command_just_after_a_plant_tick_waits_until_the_following_tick() {
    let mut scenario = MotorScenario::new();
    scenario
        .advance_to(VirtualInstant::from_nanos(ONE_TICK + 1))
        .unwrap();
    scenario.send_controller_command(forward(100)).unwrap();

    scenario
        .advance_to(VirtualInstant::from_nanos(TWO_TICKS - 1))
        .unwrap();
    assert_eq!(scenario.motor_state().position_centi_ticks(), 0);
    assert!(!scenario.motor_state().moving());

    scenario
        .advance_to(VirtualInstant::from_nanos(TWO_TICKS))
        .unwrap();
    assert_eq!(scenario.motor_state().position_centi_ticks(), 100);
    assert!(scenario.motor_state().moving());
}

#[test]
fn same_time_input_plant_and_publish_use_the_exact_input_then_plant_then_publish_boundary() {
    let mut scenario = MotorScenario::new();
    scenario
        .advance_to(VirtualInstant::from_nanos(90_000_000))
        .unwrap();
    scenario.send_controller_command(forward(100)).unwrap();

    scenario
        .advance_to(VirtualInstant::from_nanos(100_000_000))
        .unwrap();

    let status = decode_motor_status(
        scenario
            .drain_controller_received_frames()
            .unwrap()
            .last()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(status.position_ticks(), 1);
    assert!(status.moving());
    assert_eq!(status.direction(), MotorDirection::Forward);

    let status_entry = scenario
        .journal()
        .entries()
        .iter()
        .find(|entry| {
            matches!(entry.payload(), CanJournalPayload::FrameObserved(observation)
                if decode_motor_status(observation.frame()).is_ok())
        })
        .expect("the 100 ms publication is present in the canonical journal");
    assert_eq!(
        status_entry.at(),
        VirtualInstant::from_nanos(FIRST_STATUS_PUBLISH)
    );
}

#[test]
fn controller_commands_delivered_before_one_input_phase_are_applied_in_bus_order() {
    let mut scenario = MotorScenario::new();
    scenario.send_controller_command(forward(100)).unwrap();
    scenario
        .send_controller_command(MotorCommand::new(true, MotorDirection::Stop, 0).unwrap())
        .unwrap();

    scenario
        .advance_to(VirtualInstant::from_nanos(ONE_TICK))
        .unwrap();

    assert_eq!(scenario.motor_state().position_centi_ticks(), 0);
    assert!(!scenario.motor_state().moving());
    assert_eq!(scenario.motor_state().direction(), MotorDirection::Stop);
}

#[test]
fn end_stops_clamp_and_a_reverse_command_returns_the_motor_to_minimum() {
    let mut scenario = MotorScenario::new();
    scenario.send_controller_command(forward(100)).unwrap();
    scenario
        .advance_to(VirtualInstant::from_nanos(TEN_SECONDS))
        .unwrap();

    let at_max = scenario.motor_state();
    assert_eq!(at_max.position_ticks(), 1_000);
    assert!(at_max.at_max_end_stop());
    assert!(!at_max.moving());

    scenario.send_controller_command(reverse(100)).unwrap();
    scenario
        .advance_to(VirtualInstant::from_nanos(TWENTY_SECONDS))
        .unwrap();

    let at_min = scenario.motor_state();
    assert_eq!(at_min.position_ticks(), 0);
    assert!(at_min.at_min_end_stop());
    assert!(!at_min.moving());
}

#[test]
fn nontrivial_stepped_and_direct_virtual_runs_have_identical_journal_and_motor_state() {
    let mut direct = MotorScenario::new();
    let mut incremental = MotorScenario::new();
    for scenario in [&mut direct, &mut incremental] {
        scenario.send_controller_command(forward(100)).unwrap();
        scenario
            .advance_to(VirtualInstant::from_nanos(135_000_000))
            .unwrap();
        scenario
            .send_controller_command(MotorCommand::new(true, MotorDirection::Stop, 0).unwrap())
            .unwrap();
        scenario
            .advance_to(VirtualInstant::from_nanos(247_000_000))
            .unwrap();
        scenario.send_controller_command(reverse(40)).unwrap();
        scenario
            .advance_to(VirtualInstant::from_nanos(419_000_000))
            .unwrap();
        scenario.send_controller_command(forward(25)).unwrap();
    }

    direct
        .advance_to(VirtualInstant::from_nanos(ONE_SECOND))
        .unwrap();
    for target in [450_000_000, 610_000_000, 830_000_000, ONE_SECOND] {
        incremental
            .advance_to(VirtualInstant::from_nanos(target))
            .unwrap();
    }

    assert_eq!(direct.motor_state(), incremental.motor_state());
    assert_eq!(direct.journal().entries(), incremental.journal().entries());
}

#[test]
fn extended_command_identity_near_miss_is_raw_evidence_but_never_moves_the_plant() {
    let mut scenario = MotorScenario::new();
    let extended_command_identifier = CanIdentifier::extended(MOTOR_COMMAND_ID).unwrap();
    let extended_near_miss =
        CanFrame::classic_data(extended_command_identifier, &[1, 1, 100]).unwrap();
    scenario.send_controller_frame(extended_near_miss).unwrap();

    scenario
        .advance_to(VirtualInstant::from_nanos(ONE_SECOND))
        .unwrap();

    assert_eq!(scenario.motor_state().position_ticks(), 0);
    assert!(!scenario.motor_state().moving());
    assert!(scenario.motor_state().at_min_end_stop());
    assert!(scenario.journal().entries().iter().any(|entry| {
        matches!(entry.payload(), CanJournalPayload::FrameObserved(observation)
            if observation.frame().identifier() == extended_command_identifier
                && observation.frame().identifier().is_extended())
    }));
}

#[test]
fn malformed_addressed_command_is_recorded_but_never_changes_motor_behavior() {
    let mut scenario = MotorScenario::new();
    let malformed = CanFrame::classic_data(
        CanIdentifier::standard(MOTOR_COMMAND_ID).unwrap(),
        &[1, 3, 100],
    )
    .unwrap();
    scenario.send_controller_frame(malformed).unwrap();

    scenario
        .advance_to(VirtualInstant::from_nanos(ONE_SECOND))
        .unwrap();

    assert_eq!(scenario.motor_state().position_ticks(), 0);
    assert!(!scenario.motor_state().moving());
    assert!(scenario.motor_state().at_min_end_stop());
    assert!(scenario.journal().entries().iter().any(|entry| {
        matches!(entry.payload(), CanJournalPayload::FrameObserved(observation)
            if observation.frame().identifier().raw() == MOTOR_COMMAND_ID)
    }));
}

fn forward(speed_percent: u8) -> MotorCommand {
    MotorCommand::new(true, MotorDirection::Forward, speed_percent).unwrap()
}

fn reverse(speed_percent: u8) -> MotorCommand {
    MotorCommand::new(true, MotorDirection::Reverse, speed_percent).unwrap()
}

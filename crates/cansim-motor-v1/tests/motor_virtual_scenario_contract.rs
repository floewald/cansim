use cansim_core::{CanFrame, CanIdentifier, CanJournalPayload, VirtualInstant};
use cansim_motor_v1::{
    MOTOR_COMMAND_ID, MOTOR_STATUS_FD_ID, MotorCommand, MotorDirection, MotorScenario,
    decode_motor_status,
};

const ONE_TICK: u64 = 10_000_000;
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
fn input_at_a_status_instant_is_applied_before_that_instant_is_published() {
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
fn direct_and_incremental_virtual_advances_have_identical_journal_and_motor_state() {
    let mut direct = MotorScenario::new();
    let mut incremental = MotorScenario::new();
    for scenario in [&mut direct, &mut incremental] {
        scenario.send_controller_command(forward(100)).unwrap();
    }

    direct
        .advance_to(VirtualInstant::from_nanos(ONE_SECOND))
        .unwrap();
    for target in [100_000_000, 300_000_000, 550_000_000, ONE_SECOND] {
        incremental
            .advance_to(VirtualInstant::from_nanos(target))
            .unwrap();
    }

    assert_eq!(direct.motor_state(), incremental.motor_state());
    assert_eq!(direct.journal().entries(), incremental.journal().entries());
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

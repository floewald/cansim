use cansim_motor_v1::{MotorCommand, MotorDirection, MotorPlant};

#[test]
fn plant_starts_at_the_minimum_end_stop() {
    let plant = MotorPlant::new();
    let state = plant.state();

    assert_eq!(state.position_centi_ticks(), 0);
    assert_eq!(state.position_ticks(), 0);
    assert!(state.at_min_end_stop());
    assert!(!state.at_max_end_stop());
    assert!(!state.moving());
    assert_eq!(state.direction(), MotorDirection::Stop);
}

#[test]
fn one_second_at_full_speed_moves_exactly_one_hundred_ticks() {
    let mut plant = MotorPlant::new();
    let command = forward(100);

    for _ in 0..100 {
        plant.tick(command);
    }

    let state = plant.state();
    assert_eq!(state.position_centi_ticks(), 10_000);
    assert_eq!(state.position_ticks(), 100);
    assert!(state.moving());
    assert_eq!(state.direction(), MotorDirection::Forward);
    assert!(!state.at_min_end_stop());
    assert!(!state.at_max_end_stop());
    assert_eq!(
        plant.state(),
        state,
        "published state retains effective motion"
    );
}

#[test]
fn one_percent_command_moves_one_centi_tick_per_ten_millisecond_plant_tick() {
    let mut plant = MotorPlant::new();

    let state = plant.tick(forward(1));

    assert_eq!(state.position_centi_ticks(), 1);
    assert_eq!(state.position_ticks(), 0);
    assert!(state.moving());
    assert_eq!(state.direction(), MotorDirection::Forward);
}

#[test]
fn plant_clamps_at_an_end_stop_and_only_releases_when_reversed() {
    let mut plant = MotorPlant::at_position_centi_ticks(99_950).unwrap();

    let reached_max = plant.tick(forward(100));
    let remains_stopped = plant.tick(forward(100));
    let reversed = plant.tick(reverse(100));

    assert_eq!(reached_max.position_centi_ticks(), 100_000);
    assert!(reached_max.at_max_end_stop());
    assert!(!reached_max.moving());
    assert_eq!(reached_max.direction(), MotorDirection::Stop);
    assert_eq!(remains_stopped, reached_max);
    assert_eq!(reversed.position_centi_ticks(), 99_900);
    assert!(!reversed.at_max_end_stop());
    assert!(reversed.moving());
    assert_eq!(reversed.direction(), MotorDirection::Reverse);
}

#[test]
fn plant_clamps_at_the_minimum_end_stop_without_underflow() {
    let mut plant = MotorPlant::at_position_centi_ticks(50).unwrap();

    let reached_min = plant.tick(reverse(100));
    let remains_stopped = plant.tick(reverse(100));
    let released = plant.tick(forward(1));

    assert_eq!(reached_min.position_centi_ticks(), 0);
    assert!(reached_min.at_min_end_stop());
    assert!(!reached_min.moving());
    assert_eq!(reached_min.direction(), MotorDirection::Stop);
    assert_eq!(remains_stopped, reached_min);
    assert_eq!(released.position_centi_ticks(), 1);
    assert!(!released.at_min_end_stop());
    assert!(released.moving());
    assert_eq!(released.direction(), MotorDirection::Forward);
}

#[test]
fn published_position_is_floor_quantized_from_centi_ticks() {
    let mut plant = MotorPlant::at_position_centi_ticks(99).unwrap();

    assert_eq!(plant.state().position_ticks(), 0);
    assert_eq!(plant.tick(forward(1)).position_ticks(), 1);
    assert_eq!(
        MotorPlant::at_position_centi_ticks(100_000)
            .unwrap()
            .state()
            .position_ticks(),
        1_000
    );
}

#[test]
fn disabled_stop_and_zero_speed_commands_do_not_move_the_plant() {
    let mut plant = MotorPlant::at_position_centi_ticks(50_000).unwrap();
    let initial = plant.state();

    let disabled = plant.tick(MotorCommand::new(false, MotorDirection::Forward, 100).unwrap());
    let stopped = plant.tick(MotorCommand::new(true, MotorDirection::Stop, 100).unwrap());
    let zero_speed = plant.tick(MotorCommand::new(true, MotorDirection::Forward, 0).unwrap());

    for state in [disabled, stopped, zero_speed] {
        assert_eq!(state.position_centi_ticks(), initial.position_centi_ticks());
        assert!(!state.moving());
        assert_eq!(state.direction(), MotorDirection::Stop);
    }
}

#[test]
fn command_and_position_bounds_are_explicitly_validated() {
    assert!(MotorCommand::new(true, MotorDirection::Forward, 101).is_err());
    assert!(MotorPlant::at_position_centi_ticks(100_001).is_err());
}

#[test]
fn identical_command_sequences_produce_identical_plant_state_sequences() {
    let commands = [forward(100), forward(1), reverse(50), forward(0)];
    let mut first = MotorPlant::new();
    let mut second = MotorPlant::new();

    let first_states = commands.map(|command| first.tick(command));
    let second_states = commands.map(|command| second.tick(command));

    assert_eq!(first_states, second_states);
    assert_eq!(first.state(), second.state());
}

fn forward(speed_percent: u8) -> MotorCommand {
    MotorCommand::new(true, MotorDirection::Forward, speed_percent).unwrap()
}

fn reverse(speed_percent: u8) -> MotorCommand {
    MotorCommand::new(true, MotorDirection::Reverse, speed_percent).unwrap()
}

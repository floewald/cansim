use cansim_core::{CanFrame, CanIdentifier, CanJournalPayload, VirtualInstant};
use cansim_motor_target_v1::{
    MOTOR_COMMAND_ID, MOTOR_HEARTBEAT_ID, MOTOR_STATUS_CLASSIC_ID, MotorTargetScenario,
    TargetCommand, decode_motor_heartbeat, decode_motor_status,
};

const TEN_MS: u64 = 10_000_000;
const ONE_HUNDRED_MS: u64 = 100_000_000;
const TWO_HUNDRED_MS: u64 = 200_000_000;
const FIVE_HUNDRED_MS: u64 = 500_000_000;

#[test]
fn target_command_drives_deterministic_classic_status_on_virtual_time() {
    let mut scenario = MotorTargetScenario::new();
    scenario
        .send_controller_command(TargetCommand::move_to(20).unwrap())
        .unwrap();

    scenario
        .advance_to(VirtualInstant::from_nanos(TWO_HUNDRED_MS))
        .unwrap();

    assert_eq!(scenario.now(), VirtualInstant::from_nanos(TWO_HUNDRED_MS));
    assert_eq!(scenario.motor_state().position_ticks(), 20);
    assert!(!scenario.motor_state().moving());
    let received = scenario.drain_controller_received_frames().unwrap();
    assert_eq!(received.len(), 2);
    assert_eq!(received[0].identifier().raw(), MOTOR_STATUS_CLASSIC_ID);
    assert_eq!(
        decode_motor_status(&received[0])
            .unwrap()
            .actual_position_ticks(),
        10
    );
    assert_eq!(
        decode_motor_status(&received[1])
            .unwrap()
            .actual_position_ticks(),
        20
    );
    assert_eq!(
        decode_motor_status(&received[1])
            .unwrap()
            .target_position_ticks(),
        20
    );
}

#[test]
fn status_and_heartbeat_publish_on_their_exact_boundaries() {
    let mut scenario = MotorTargetScenario::new();
    scenario
        .advance_to(VirtualInstant::from_nanos(ONE_HUNDRED_MS - 1))
        .unwrap();
    assert!(scenario.controller_received_frames().unwrap().is_empty());

    scenario
        .advance_to(VirtualInstant::from_nanos(ONE_HUNDRED_MS))
        .unwrap();
    assert_eq!(scenario.controller_received_frames().unwrap().len(), 1);
    assert_eq!(
        scenario.controller_received_frames().unwrap()[0]
            .identifier()
            .raw(),
        MOTOR_STATUS_CLASSIC_ID
    );

    scenario
        .advance_to(VirtualInstant::from_nanos(FIVE_HUNDRED_MS))
        .unwrap();
    let received = scenario.drain_controller_received_frames().unwrap();
    assert_eq!(received.len(), 6, "five statuses and one heartbeat");
    assert_eq!(
        received.last().unwrap().identifier().raw(),
        MOTOR_HEARTBEAT_ID
    );
    assert_eq!(
        decode_motor_heartbeat(received.last().unwrap())
            .unwrap()
            .counter(),
        0
    );
}

#[test]
fn malformed_addressed_input_is_trace_evidence_but_never_changes_the_plant() {
    let mut scenario = MotorTargetScenario::new();
    let malformed = CanFrame::classic_data(
        CanIdentifier::standard(MOTOR_COMMAND_ID).unwrap(),
        &[0, 0, 0x02],
    )
    .unwrap();
    scenario.send_controller_frame(malformed).unwrap();
    scenario
        .advance_to(VirtualInstant::from_nanos(TEN_MS))
        .unwrap();

    assert_eq!(scenario.motor_state().position_ticks(), 0);
    assert!(!scenario.motor_state().moving());
    assert!(scenario.journal().entries().iter().any(|entry| {
        matches!(entry.payload(), CanJournalPayload::FrameObserved(observation)
            if observation.frame().identifier().raw() == MOTOR_COMMAND_ID)
    }));
}

#[test]
fn direct_and_incremental_virtual_advance_have_identical_motor_and_journal_results() {
    let mut direct = MotorTargetScenario::new();
    let mut incremental = MotorTargetScenario::new();
    for scenario in [&mut direct, &mut incremental] {
        scenario
            .send_controller_command(TargetCommand::move_to(30).unwrap())
            .unwrap();
    }

    direct
        .advance_to(VirtualInstant::from_nanos(FIVE_HUNDRED_MS))
        .unwrap();
    for at in [ONE_HUNDRED_MS, TWO_HUNDRED_MS, FIVE_HUNDRED_MS] {
        incremental
            .advance_to(VirtualInstant::from_nanos(at))
            .unwrap();
    }

    assert_eq!(direct.motor_state(), incremental.motor_state());
    assert_eq!(direct.journal().entries(), incremental.journal().entries());
}

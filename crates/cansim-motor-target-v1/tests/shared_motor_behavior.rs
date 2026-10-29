use cansim_core::{
    CanEndpointId, CanJournalPayload, VirtualActorId, VirtualCanSession, VirtualInstant,
    VirtualScheduleStep,
};
use cansim_motor_target_v1::{MotorTargetBehavior, TargetCommand, encode_motor_command};

const A: CanEndpointId = CanEndpointId::new(11);
const B: CanEndpointId = CanEndpointId::new(12);
const CONTROLLER_A: VirtualActorId = VirtualActorId::new(21);
const MOTOR_A: VirtualActorId = VirtualActorId::new(22);
const CONTROLLER_B: VirtualActorId = VirtualActorId::new(23);
const MOTOR_B: VirtualActorId = VirtualActorId::new(24);

#[test]
fn two_motor_behaviors_share_clock_without_cross_network_delivery() {
    let mut session = VirtualCanSession::new();
    for (endpoint, controller, motor) in [(A, CONTROLLER_A, MOTOR_A), (B, CONTROLLER_B, MOTOR_B)] {
        session.add_bus(endpoint).unwrap();
        session.register_receiver(endpoint, controller).unwrap();
        session.register_receiver(endpoint, motor).unwrap();
    }
    let mut a = MotorTargetBehavior::attach(&mut session, A, MOTOR_A, 100).unwrap();
    let mut b = MotorTargetBehavior::attach(&mut session, B, MOTOR_B, 100).unwrap();
    session
        .transmit(
            A,
            CONTROLLER_A,
            encode_motor_command(TargetCommand::move_to(600).unwrap()),
        )
        .unwrap();
    a.notify_delivery(&mut session).unwrap();
    // A notification on an empty mailbox cannot manufacture an input on B.
    b.notify_delivery(&mut session).unwrap();
    while let VirtualScheduleStep::Due(work) = session
        .advance_to_next_due(VirtualInstant::from_nanos(100_000_000))
        .unwrap()
    {
        let a_owns = a.owns_schedule(work.id());
        let b_owns = b.owns_schedule(work.id());
        assert_ne!(a_owns, b_owns, "every wake-up belongs to exactly one motor");
        let motor = if a_owns { &mut a } else { &mut b };
        motor
                    .dispatch_due_work_with(
                        work.id(),
                        &mut session,
                        &mut |session, endpoint, actor, frame| {
                            Ok(session.transmit(endpoint, actor, frame)?)
                        },
                    )
                    .unwrap();
    }
    assert_eq!(a.motor_state().position_ticks(), 10);
    assert_eq!(b.motor_state().position_ticks(), 0);
    let observations: Vec<_> = session
        .journal()
        .entries()
        .iter()
        .filter_map(|entry| match entry.payload() {
            CanJournalPayload::FrameObserved(value) => Some((
                entry.at().as_nanos(),
                value.endpoint(),
                value.frame().identifier().raw(),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(
        observations,
        [
            (0, A, 0x100),
            (100_000_000, A, 0x101),
            (100_000_000, B, 0x101)
        ]
    );
    assert_eq!(session.now().as_nanos(), 100_000_000);
}

#[test]
fn behavior_rejects_wrong_attachment_and_foreign_schedule() {
    let mut session = VirtualCanSession::new();
    session.add_bus(A).unwrap();
    assert!(
        MotorTargetBehavior::attach(&mut session, A, MOTOR_A, 100).is_err(),
        "receiver must be registered"
    );
    session.register_receiver(A, MOTOR_A).unwrap();
    let mut behavior = MotorTargetBehavior::attach(&mut session, A, MOTOR_A, 100).unwrap();
    let foreign = session
        .schedule_at(
            VirtualInstant::from_nanos(1),
            cansim_core::VirtualPhase::Input,
        )
        .unwrap();
    assert!(!behavior.owns_schedule(foreign));
    assert!(
        behavior
            .dispatch_due_work_with(
                foreign,
                &mut session,
                &mut |session, endpoint, actor, frame| Ok(session.transmit(endpoint, actor, frame)?)
            )
            .is_err()
    );
    assert_eq!(behavior.motor_state().position_ticks(), 0);
}

#[test]
fn same_tick_delivery_waits_for_the_next_plant_tick() {
    let mut session = VirtualCanSession::new();
    session.add_bus(A).unwrap();
    session.register_receiver(A, CONTROLLER_A).unwrap();
    session.register_receiver(A, MOTOR_A).unwrap();
    let mut motor = MotorTargetBehavior::attach(&mut session, A, MOTOR_A, 10).unwrap();
    // Register cyclic input before the first pending delivery so it dispatches
    // first at 10ms; its frame must not be added to the older eligible batch.
    let cyclic = session
        .schedule_at(
            VirtualInstant::from_nanos(10_000_000),
            cansim_core::VirtualPhase::Input,
        )
        .unwrap();
    session
        .transmit(
            A,
            CONTROLLER_A,
            encode_motor_command(TargetCommand::move_to(600).unwrap()),
        )
        .unwrap();
    motor.notify_delivery(&mut session).unwrap();
    loop {
        match session
            .advance_to_next_due(VirtualInstant::from_nanos(20_000_000))
            .unwrap()
        {
            VirtualScheduleStep::Due(work) if work.id() == cyclic => {
                session
                    .transmit(
                        A,
                        CONTROLLER_A,
                        encode_motor_command(TargetCommand::move_to(400).unwrap()),
                    )
                    .unwrap();
                motor.notify_delivery(&mut session).unwrap();
            }
            VirtualScheduleStep::Due(work) => motor
                .dispatch_due_work_with(
                    work.id(),
                    &mut session,
                    &mut |session, endpoint, actor, frame| {
                        Ok(session.transmit(endpoint, actor, frame)?)
                    },
                )
                .unwrap(),
            VirtualScheduleStep::ReachedTarget => break,
        }
    }
    let status: Vec<_> = session
        .journal()
        .entries()
        .iter()
        .filter_map(|entry| match entry.payload() {
            CanJournalPayload::FrameObserved(o) if o.frame().identifier().raw() == 0x101 => Some((
                entry.at().as_nanos(),
                cansim_motor_target_v1::decode_motor_status(o.frame())
                    .unwrap()
                    .target_position_ticks(),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(status, [(10_000_000, 600), (20_000_000, 400)]);
}

#[test]
fn attach_rejects_a_mailbox_with_earlier_traffic() {
    let mut session = VirtualCanSession::new();
    session.add_bus(A).unwrap();
    session.register_receiver(A, MOTOR_A).unwrap();
    session
        .transmit(
            A,
            CONTROLLER_A,
            encode_motor_command(TargetCommand::move_to(600).unwrap()),
        )
        .unwrap();
    assert!(
        MotorTargetBehavior::attach(&mut session, A, MOTOR_A, 100).is_err(),
        "attaching a fresh ECU must not consume historical input"
    );
    assert_eq!(session.received_by(A, MOTOR_A).unwrap().len(), 1);
}

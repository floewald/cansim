use cansim_core::{
    CanEndpointId, CanFrame, CanIdentifier, ScheduledVirtualWork, VirtualActorId,
    VirtualCanSession, VirtualDuration, VirtualInstant, VirtualPhase, VirtualScheduleStep,
};

#[test]
fn scheduler_orders_due_work_by_time_phase_then_registration_sequence() {
    let mut session = VirtualCanSession::new();
    let due = VirtualInstant::from_nanos(100);

    let publish = session.schedule_at(due, VirtualPhase::Publish).unwrap();
    let input_first = session.schedule_at(due, VirtualPhase::Input).unwrap();
    let input_second = session.schedule_at(due, VirtualPhase::Input).unwrap();
    let earlier = session
        .schedule_at(VirtualInstant::from_nanos(50), VirtualPhase::Publish)
        .unwrap();

    let mut executed = Vec::new();
    while let VirtualScheduleStep::Due(work) = session.advance_to_next_due(due).unwrap() {
        executed.push((work.due(), work.phase(), work.id()));
    }

    assert_eq!(
        executed,
        vec![
            (
                VirtualInstant::from_nanos(50),
                VirtualPhase::Publish,
                earlier
            ),
            (due, VirtualPhase::Input, input_first),
            (due, VirtualPhase::Input, input_second),
            (due, VirtualPhase::Publish, publish),
        ]
    );
    assert_eq!(session.now(), due);
}

#[test]
fn scheduler_runs_same_time_child_work_in_a_later_phase_during_the_same_advance() {
    let mut session = VirtualCanSession::new();
    let due = VirtualInstant::from_nanos(10);
    let input = session.schedule_at(due, VirtualPhase::Input).unwrap();
    let publish = session.schedule_at(due, VirtualPhase::Publish).unwrap();

    let first = due_step(&mut session, due);
    assert_eq!(first.id(), input);
    let plant = session
        .schedule_at(session.now(), VirtualPhase::Plant)
        .unwrap();
    let second = due_step(&mut session, due);
    let third = due_step(&mut session, due);

    assert_eq!(
        [first.id(), second.id(), third.id()],
        [input, plant, publish]
    );
    assert_eq!(
        [first.phase(), second.phase(), third.phase()],
        [
            VirtualPhase::Input,
            VirtualPhase::Plant,
            VirtualPhase::Publish
        ]
    );
    assert!(matches!(
        session.advance_to_next_due(due).unwrap(),
        VirtualScheduleStep::ReachedTarget
    ));
}

#[test]
fn scheduler_rejects_same_time_work_in_an_earlier_phase() {
    let mut session = VirtualCanSession::new();
    let due = VirtualInstant::from_nanos(10);
    session.schedule_at(due, VirtualPhase::Plant).unwrap();

    let work = due_step(&mut session, due);
    assert_eq!(work.phase(), VirtualPhase::Plant);
    assert!(matches!(
        session.schedule_at(session.now(), VirtualPhase::Input),
        Err(cansim_core::VirtualCanSessionError::Scheduler(
            cansim_core::VirtualSchedulerError::EarlierPhaseAtSameInstant { .. }
        ))
    ));
    assert_eq!(session.pending_scheduled_work_count(), 0);
}

#[test]
fn scheduler_retains_completed_phase_order_after_reaching_the_same_time_target() {
    let mut session = VirtualCanSession::new();
    let due = VirtualInstant::from_nanos(10);
    session.schedule_at(due, VirtualPhase::Plant).unwrap();
    session.schedule_at(due, VirtualPhase::Publish).unwrap();

    assert_eq!(due_step(&mut session, due).phase(), VirtualPhase::Plant);
    assert_eq!(due_step(&mut session, due).phase(), VirtualPhase::Publish);
    assert!(matches!(
        session.advance_to_next_due(due).unwrap(),
        VirtualScheduleStep::ReachedTarget
    ));

    assert!(matches!(
        session.schedule_at(due, VirtualPhase::Input),
        Err(cansim_core::VirtualCanSessionError::Scheduler(
            cansim_core::VirtualSchedulerError::EarlierPhaseAtSameInstant { .. }
        ))
    ));
}

#[test]
fn periodic_work_uses_previous_due_time_without_drift() {
    let mut session = VirtualCanSession::new();
    let period = VirtualDuration::from_nanos(10);
    let tick = session
        .schedule_periodic_at(VirtualInstant::from_nanos(10), period, VirtualPhase::Plant)
        .unwrap();

    let first_run = collect_due_times(&mut session, VirtualInstant::from_nanos(35));
    let second_run = collect_due_times(&mut session, VirtualInstant::from_nanos(100));

    assert_eq!(
        first_run,
        vec![
            (VirtualInstant::from_nanos(10), tick),
            (VirtualInstant::from_nanos(20), tick),
            (VirtualInstant::from_nanos(30), tick),
        ]
    );
    assert_eq!(
        second_run,
        vec![
            (VirtualInstant::from_nanos(40), tick),
            (VirtualInstant::from_nanos(50), tick),
            (VirtualInstant::from_nanos(60), tick),
            (VirtualInstant::from_nanos(70), tick),
            (VirtualInstant::from_nanos(80), tick),
            (VirtualInstant::from_nanos(90), tick),
            (VirtualInstant::from_nanos(100), tick),
        ]
    );
    assert_eq!(session.now(), VirtualInstant::from_nanos(100));
}

#[test]
fn scheduling_errors_and_manual_advance_leave_time_and_queue_unchanged() {
    let mut session = VirtualCanSession::new();
    session.advance_to(VirtualInstant::from_nanos(10)).unwrap();

    assert!(
        session
            .schedule_at(VirtualInstant::from_nanos(9), VirtualPhase::Input)
            .is_err()
    );
    assert!(
        session
            .schedule_periodic_at(
                VirtualInstant::from_nanos(20),
                VirtualDuration::ZERO,
                VirtualPhase::Plant,
            )
            .is_err()
    );
    let due = session
        .schedule_at(VirtualInstant::from_nanos(100), VirtualPhase::Input)
        .unwrap();
    assert!(session.advance_to(VirtualInstant::from_nanos(200)).is_err());

    assert_eq!(session.now(), VirtualInstant::from_nanos(10));
    assert_eq!(session.pending_scheduled_work_count(), 1);
    assert_eq!(
        due_step(&mut session, VirtualInstant::from_nanos(100)).id(),
        due
    );
}

#[test]
fn scheduled_work_and_virtual_transport_share_the_same_clock() {
    let endpoint = CanEndpointId::new(7);
    let sender = VirtualActorId::new(10);
    let receiver = VirtualActorId::new(20);
    let mut session = VirtualCanSession::new();
    session.add_bus(endpoint).unwrap();
    session.register_receiver(endpoint, receiver).unwrap();
    session
        .schedule_at(VirtualInstant::from_nanos(100), VirtualPhase::Input)
        .unwrap();

    let work = due_step(&mut session, VirtualInstant::from_nanos(200));
    assert_eq!(work.due(), VirtualInstant::from_nanos(100));
    let frame = CanFrame::classic_data(CanIdentifier::standard(0x111).unwrap(), &[1]).unwrap();
    session.transmit(endpoint, sender, frame).unwrap();

    assert!(
        session
            .journal()
            .entries()
            .iter()
            .all(|entry| entry.at() == VirtualInstant::from_nanos(100))
    );
}

fn due_step(session: &mut VirtualCanSession, target: VirtualInstant) -> ScheduledVirtualWork {
    let VirtualScheduleStep::Due(work) = session.advance_to_next_due(target).unwrap() else {
        panic!("expected a due scheduled wake-up");
    };
    work
}

fn collect_due_times(
    session: &mut VirtualCanSession,
    target: VirtualInstant,
) -> Vec<(VirtualInstant, cansim_core::VirtualScheduleId)> {
    let mut work = Vec::new();
    while let VirtualScheduleStep::Due(due) = session.advance_to_next_due(target).unwrap() {
        work.push((due.due(), due.id()));
    }
    work
}

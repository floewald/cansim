use cansim_core::{
    CanEndpointId, CanFrame, CanJournalEntry, CanJournalFactSink, CanJournalFactSinkAppend,
    CanJournalPayload, RecordingId, VirtualActorId, VirtualCanSession, VirtualInstant,
    VirtualRecordingCapacity, VirtualRecordingCoordinator, VirtualRecordingHealth,
};
use cansim_motor_target_v1::{MotorTargetScenario, MotorTargetScenarioError, TargetCommand};

#[derive(Default)]
struct MemorySink(Vec<CanJournalEntry>);

impl CanJournalFactSink for MemorySink {
    type Error = std::convert::Infallible;
    fn append(&mut self, entry: &CanJournalEntry) -> CanJournalFactSinkAppend<Self::Error> {
        self.0.push(entry.clone());
        CanJournalFactSinkAppend::Accepted
    }
}

#[test]
fn managed_coordinator_captures_all_fixture_emissions_and_exact_typed_facts() {
    let mut scenario = MotorTargetScenario::with_cyclic_command_ms(100, 100).unwrap();
    let mut sink = MemorySink::default();
    let mut recorder = scenario
        .with_recording_session(|session| {
            VirtualRecordingCoordinator::start_new_virtual_session(
                session,
                RecordingId::new(41),
                VirtualRecordingCapacity::new(32, 4096).unwrap(),
            )
        })
        .unwrap();
    scenario
        .with_recording_session(|session| recorder.drain_into_recording(session, &mut sink))
        .unwrap();
    scenario
        .stage_cyclic_command(TargetCommand::move_to(600).unwrap())
        .unwrap();
    let mut emitted = Vec::new();
    let mut managed = |session: &mut VirtualCanSession, endpoint, sender, frame: CanFrame| {
        emitted.push((session.now().as_nanos(), frame.identifier().raw()));
        let result = recorder
            .transmit(session, endpoint, sender, frame)
            .map_err(|error| MotorTargetScenarioError::Emission(format!("{error:?}")))?;
        recorder
            .drain_into_recording(session, &mut sink)
            .map_err(|error| MotorTargetScenarioError::Emission(format!("{error:?}")))?;
        Ok(result)
    };
    scenario
        .advance_to_with(VirtualInstant::from_nanos(500_000_000), &mut managed)
        .unwrap();
    assert_eq!(emitted.iter().filter(|(_, id)| *id == 0x100).count(), 5);
    assert_eq!(emitted.iter().filter(|(_, id)| *id == 0x101).count(), 5);
    assert_eq!(emitted.iter().filter(|(_, id)| *id == 0x102).count(), 1);
    assert_eq!(sink.0, scenario.journal().entries());
    let status = scenario
        .with_recording_session(|session| recorder.status_for_session(session))
        .unwrap();
    assert_eq!(status.health(), VirtualRecordingHealth::Healthy);
    assert_eq!(status.pending_fact_count(), 0);
    assert!(matches!(
        sink.0[0].payload(),
        CanJournalPayload::RecordingStarted(_)
    ));

    // Managed capture adds its start fact, not another clock or altered model.
    let mut direct = MotorTargetScenario::with_cyclic_command_ms(100, 100).unwrap();
    direct
        .stage_cyclic_command(TargetCommand::move_to(600).unwrap())
        .unwrap();
    direct
        .advance_to(VirtualInstant::from_nanos(500_000_000))
        .unwrap();
    assert_eq!(direct.motor_state(), scenario.motor_state());
    assert_eq!(
        sink.0[1..]
            .iter()
            .map(|entry| (entry.at(), entry.payload()))
            .collect::<Vec<_>>(),
        direct
            .journal()
            .entries()
            .iter()
            .map(|entry| (entry.at(), entry.payload()))
            .collect::<Vec<_>>()
    );
}

#[test]
fn all_emission_sites_propagate_failure_without_direct_transport_fallback() {
    let fail = |_session: &mut VirtualCanSession,
                _endpoint: CanEndpointId,
                _sender: VirtualActorId,
                _frame: CanFrame| {
        Err(MotorTargetScenarioError::Emission(
            "writer unavailable".into(),
        ))
    };
    let mut command = MotorTargetScenario::new();
    assert!(
        command
            .send_controller_command_with(TargetCommand::move_to(600).unwrap(), &mut { fail })
            .is_err()
    );
    assert!(command.journal().entries().is_empty());
    let mut cyclic = MotorTargetScenario::with_cyclic_command_ms(100, 20).unwrap();
    cyclic
        .stage_cyclic_command(TargetCommand::move_to(600).unwrap())
        .unwrap();
    assert!(
        cyclic
            .advance_to_with(VirtualInstant::from_nanos(20_000_000), &mut { fail })
            .is_err()
    );
    assert!(cyclic.journal().entries().is_empty());
    let mut status = MotorTargetScenario::new();
    assert!(
        status
            .advance_to_with(VirtualInstant::from_nanos(100_000_000), &mut { fail })
            .is_err()
    );
    assert!(status.journal().entries().is_empty());
    // The callback protects one emission, not already-dispatched scheduler work.
    assert_eq!(status.now().as_nanos(), 100_000_000);

    let mut heartbeat = MotorTargetScenario::new();
    let result = heartbeat.advance_to_with(
        VirtualInstant::from_nanos(500_000_000),
        &mut |session: &mut VirtualCanSession, endpoint, sender, frame: CanFrame| {
            if frame.identifier().raw() == 0x102 {
                return Err(MotorTargetScenarioError::Emission(
                    "heartbeat refused".into(),
                ));
            }
            Ok(session.transmit(endpoint, sender, frame)?)
        },
    );
    assert!(
        matches!(result, Err(MotorTargetScenarioError::Emission(message)) if message == "heartbeat refused")
    );
    assert_eq!(heartbeat.journal().entries().iter().filter(|entry| matches!(entry.payload(), CanJournalPayload::FrameObserved(raw) if raw.frame().identifier().raw() == 0x101)).count(), 5);
    assert!(!heartbeat.journal().entries().iter().any(|entry| matches!(entry.payload(), CanJournalPayload::FrameObserved(raw) if raw.frame().identifier().raw() == 0x102)));
}

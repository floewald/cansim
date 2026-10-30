//! Bounded CAN/LIN fixture sharing the existing CAN session's scheduler.
//! Report order is a projection, not a canonical mixed-protocol journal.
use cansim_core::{
    CanEndpointId, CanFrame, CanFrameObserved, CanJournalPayload, CanObservationProvenance,
    VirtualActorId, VirtualCanSession, VirtualInstant, VirtualPhase, VirtualScheduleId,
    VirtualScheduleStep, VirtualTransmitResult,
};
use cansim_lin::{LinEvent, LinFact, LinUnconditionalBehavior};
use cansim_motor_target_v1::{
    MotorTargetScenarioError, TargetCommand, encode_motor_command, scenario::MotorTargetBehavior,
};

const CAN: CanEndpointId = CanEndpointId::new(1);
const CONTROLLER: VirtualActorId = VirtualActorId::new(1);
const MOTOR: VirtualActorId = VirtualActorId::new(2);
const END_NS: u64 = 50_000_000;
const SLOT_NS: u64 = 10_000_000;
const TARGET: u16 = 600;

/// The original protocol-local fact, without flattening LIN into a CAN frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MixedVirtualFact {
    Can {
        sequence: u64,
        observation: CanFrameObserved,
    },
    Lin {
        event: LinEvent,
    },
}

/// Report-only order records actual dispatch, not a durable mixed journal identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MixedVirtualEvent {
    pub event_order: u64,
    pub dispatch_order: Option<u64>,
    pub at_ns: u64,
    pub network_id: &'static str,
    pub source_participant: &'static str,
    pub source_port: &'static str,
    pub fact: MixedVirtualFact,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualCanLinReport {
    pub at_ns: u64,
    pub target_ticks: u16,
    pub position_ticks: u16,
    pub events: Vec<MixedVirtualEvent>,
}

struct MixedSession {
    session: VirtualCanSession,
    motor: MotorTargetBehavior,
    lin: LinUnconditionalBehavior,
    lin_wakeups: Vec<(VirtualScheduleId, VirtualInstant)>,
    journal_cursor: usize,
    dispatch_order: u64,
    events: Vec<MixedVirtualEvent>,
}

impl MixedSession {
    fn new() -> Result<Self, String> {
        let mut session = VirtualCanSession::new();
        session.add_bus(CAN).map_err(|e| e.to_string())?;
        session
            .register_receiver(CAN, CONTROLLER)
            .map_err(|e| e.to_string())?;
        session
            .register_receiver(CAN, MOTOR)
            .map_err(|e| e.to_string())?;
        // Register the motor first: equal-time Publish order is deterministic.
        let mut motor =
            MotorTargetBehavior::attach(&mut session, CAN, MOTOR, 10).map_err(|e| e.to_string())?;
        let mut lin_wakeups = Vec::new();
        for slot in 1..=5 {
            let due = VirtualInstant::from_nanos(slot * SLOT_NS);
            let id = session
                .schedule_at(due, VirtualPhase::Publish)
                .map_err(|e| e.to_string())?;
            lin_wakeups.push((id, due));
        }
        let command = TargetCommand::move_to(TARGET).map_err(|e| e.to_string())?;
        let result = session
            .transmit(CAN, CONTROLLER, encode_motor_command(command))
            .map_err(|e| e.to_string())?;
        if !matches!(result, VirtualTransmitResult::Delivered(_)) {
            return Err("mixed example CAN command rejected".into());
        }
        motor
            .notify_delivery(&mut session)
            .map_err(|e| e.to_string())?;
        let mut run = Self {
            session,
            motor,
            lin: LinUnconditionalBehavior::bundled_demo(),
            lin_wakeups,
            journal_cursor: 0,
            dispatch_order: 0,
            events: Vec::new(),
        };
        run.collect_can(None)?;
        Ok(run)
    }

    fn collect_can(&mut self, dispatch_order: Option<u64>) -> Result<(), String> {
        let entries = self.session.journal().entries();
        let fresh = entries[self.journal_cursor..]
            .iter()
            .filter_map(|entry| match entry.payload() {
                CanJournalPayload::FrameObserved(observation) => Some((
                    entry.sequence().value(),
                    entry.at().as_nanos(),
                    observation.clone(),
                )),
                _ => None,
            })
            .collect::<Vec<_>>();
        self.journal_cursor = entries.len();
        for (sequence, at_ns, observation) in fresh {
            if observation.endpoint() != CAN {
                return Err("mixed example observed an unknown CAN network".into());
            }
            let source = match observation.provenance() {
                CanObservationProvenance::VirtualActor(actor) if actor == CONTROLLER => {
                    "controller"
                }
                CanObservationProvenance::VirtualActor(actor) if actor == MOTOR => "motor_ecu",
                _ => return Err("mixed example observed an unknown CAN source".into()),
            };
            self.events.push(MixedVirtualEvent {
                event_order: self.events.len() as u64 + 1,
                dispatch_order,
                at_ns,
                network_id: "can_demo",
                source_participant: source,
                source_port: "can",
                fact: MixedVirtualFact::Can {
                    sequence,
                    observation,
                },
            });
        }
        Ok(())
    }

    fn advance_to(&mut self, target: VirtualInstant) -> Result<(), String> {
        if target < self.session.now() || target.as_nanos() > END_NS {
            return Err("mixed example target must be nondecreasing and at most 50 ms".into());
        }
        let mut emit = |session: &mut VirtualCanSession,
                        endpoint: CanEndpointId,
                        actor: VirtualActorId,
                        frame: CanFrame|
         -> Result<VirtualTransmitResult, MotorTargetScenarioError> {
            Ok(session.transmit(endpoint, actor, frame)?)
        };
        loop {
            match self
                .session
                .advance_to_next_due(target)
                .map_err(|e| e.to_string())?
            {
                VirtualScheduleStep::ReachedTarget => return Ok(()),
                VirtualScheduleStep::Due(work) => {
                    if work.due() != self.session.now() {
                        return Err("mixed example wakeup time does not match session clock".into());
                    }
                    self.dispatch_order += 1;
                    if self.motor.owns_schedule(work.id()) {
                        self.motor
                            .dispatch_due_work_with(work.id(), &mut self.session, &mut emit)
                            .map_err(|e| e.to_string())?;
                        self.collect_can(Some(self.dispatch_order))?;
                    } else if self
                        .lin_wakeups
                        .iter()
                        .any(|(id, due)| *id == work.id() && *due == work.due())
                    {
                        if self.lin.next_due() != Some(work.due()) {
                            return Err(
                                "mixed example LIN slot does not match its scheduler wakeup".into(),
                            );
                        }
                        let pair = self
                            .lin
                            .dispatch_due(work.due())
                            .map_err(|e| e.to_string())?;
                        for event in pair {
                            let participant = match event.fact {
                                LinFact::Header { .. } => "lin_controller",
                                LinFact::Response { .. } => "lin_responder",
                            };
                            self.events.push(MixedVirtualEvent {
                                event_order: self.events.len() as u64 + 1,
                                dispatch_order: Some(self.dispatch_order),
                                at_ns: event.at.as_nanos(),
                                network_id: "lin_demo",
                                source_participant: participant,
                                source_port: "lin",
                                fact: MixedVirtualFact::Lin { event },
                            });
                        }
                    } else {
                        return Err("mixed example received an unknown scheduler wakeup".into());
                    }
                }
            }
        }
    }

    fn report(&self) -> VirtualCanLinReport {
        VirtualCanLinReport {
            at_ns: self.session.now().as_nanos(),
            target_ticks: TARGET,
            position_ticks: self.motor.motor_state().position_ticks(),
            events: self.events.clone(),
        }
    }
}

/// Run two protocol-specific fixtures on one bounded virtual scheduler.
pub fn virtual_can_lin_demo() -> Result<VirtualCanLinReport, String> {
    let mut run = MixedSession::new()?;
    run.advance_to(VirtualInstant::from_nanos(END_NS))?;
    Ok(run.report())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunked_advance_equals_direct_and_invalid_advance_preserves_report() {
        let mut chunked = MixedSession::new().unwrap();
        chunked
            .advance_to(VirtualInstant::from_nanos(SLOT_NS - 1))
            .unwrap();
        assert_eq!(chunked.report().events.len(), 1);
        for at in [SLOT_NS, 14_000_000, 30_000_000, END_NS] {
            chunked.advance_to(VirtualInstant::from_nanos(at)).unwrap();
        }
        assert_eq!(chunked.report(), virtual_can_lin_demo().unwrap());
        let before = chunked.report();
        assert!(
            chunked
                .advance_to(VirtualInstant::from_nanos(END_NS - 1))
                .is_err()
        );
        assert!(
            chunked
                .advance_to(VirtualInstant::from_nanos(END_NS + 1))
                .is_err()
        );
        assert_eq!(chunked.report(), before);
    }

    #[test]
    fn unknown_same_instant_wakeup_is_not_dispatched_as_lin() {
        let mut run = MixedSession::new().unwrap();
        run.session
            .schedule_at(VirtualInstant::from_nanos(SLOT_NS), VirtualPhase::Input)
            .unwrap();
        let error = run
            .advance_to(VirtualInstant::from_nanos(SLOT_NS))
            .unwrap_err();
        assert!(error.contains("unknown scheduler wakeup"), "{error}");
        assert!(
            !run.report()
                .events
                .iter()
                .any(|event| matches!(event.fact, MixedVirtualFact::Lin { .. }))
        );
    }
}

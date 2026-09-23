//! Deterministic virtual-bus composition for the synthetic motor fixture.
//!
//! The scenario owns *when* the fixture consumes inputs, updates mechanics,
//! and publishes a status. The plant stays free of both virtual time and CAN,
//! while the generic core remains unaware of fixture IDs or payload layouts.

use std::error::Error;
use std::fmt;

use cansim_core::{
    CanEndpointId, CanFrame, CanJournal, VirtualActorId, VirtualCanSession, VirtualCanSessionError,
    VirtualInstant, VirtualPhase, VirtualScheduleId, VirtualScheduleStep, VirtualTransmitResult,
};

use crate::{MotorCommand, MotorEcu, MotorPlantState, encode_motor_command};

const PLANT_TICK_NANOS: u64 = 10_000_000;
const STATUS_PERIOD_NANOS: u64 = 100_000_000;

/// The fixture's one selected virtual CAN endpoint.
pub const MOTOR_V1_ENDPOINT: CanEndpointId = CanEndpointId::new(1);
/// The virtual actor used by controller-originated commands.
pub const MOTOR_V1_CONTROLLER_ACTOR: VirtualActorId = VirtualActorId::new(1);
/// The virtual actor used by the synthetic motor ECU's status publications.
pub const MOTOR_V1_MOTOR_ACTOR: VirtualActorId = VirtualActorId::new(2);

/// A runnable, deterministic virtual CAN scenario for `motor-v1`.
///
/// The scenario has a deliberately explicit discrete-time rule: a controller
/// frame is journaled and logically delivered immediately, but the motor
/// applies every received command at the input phase of its next *strictly
/// future* 10 ms plant tick. That makes a command sent at virtual time zero
/// take effect at 10 ms; a command sent after the 10 ms cycle takes effect at
/// 20 ms. At a shared tick, `Input` runs before `Plant`, and `Plant` runs
/// before 100 ms `Publish` status traffic.
#[derive(Debug)]
pub struct MotorScenario {
    session: VirtualCanSession,
    ecu: MotorEcu,
    plant_schedule: VirtualScheduleId,
    status_schedule: VirtualScheduleId,
    pending_input: Option<(VirtualInstant, VirtualScheduleId)>,
}

impl MotorScenario {
    /// Creates the isolated default virtual controller/motor network at time
    /// zero, with recurring 10 ms plant and 100 ms status wake-ups.
    #[must_use]
    pub fn new() -> Self {
        let mut session = VirtualCanSession::new();
        session
            .add_bus(MOTOR_V1_ENDPOINT)
            .expect("a fresh virtual motor scenario has no duplicate endpoint");
        session
            .register_receiver(MOTOR_V1_ENDPOINT, MOTOR_V1_CONTROLLER_ACTOR)
            .expect("a fresh virtual motor scenario has no duplicate controller receiver");
        session
            .register_receiver(MOTOR_V1_ENDPOINT, MOTOR_V1_MOTOR_ACTOR)
            .expect("a fresh virtual motor scenario has no duplicate motor receiver");

        let plant_schedule = session
            .schedule_periodic_at(
                VirtualInstant::from_nanos(PLANT_TICK_NANOS),
                cansim_core::VirtualDuration::from_nanos(PLANT_TICK_NANOS),
                VirtualPhase::Plant,
            )
            .expect("a fresh virtual motor scenario can schedule its plant tick");
        let status_schedule = session
            .schedule_periodic_at(
                VirtualInstant::from_nanos(STATUS_PERIOD_NANOS),
                cansim_core::VirtualDuration::from_nanos(STATUS_PERIOD_NANOS),
                VirtualPhase::Publish,
            )
            .expect("a fresh virtual motor scenario can schedule its status publication");

        Self {
            session,
            ecu: MotorEcu::new(),
            plant_schedule,
            status_schedule,
            pending_input: None,
        }
    }

    /// Returns the current shared virtual-session time.
    #[must_use]
    pub const fn now(&self) -> VirtualInstant {
        self.session.now()
    }

    /// Returns the latest effective mechanical motor state.
    #[must_use]
    pub const fn motor_state(&self) -> MotorPlantState {
        self.ecu.plant_state()
    }

    /// Returns the canonical, append-only virtual CAN journal.
    #[must_use]
    pub const fn journal(&self) -> &CanJournal {
        self.session.journal()
    }

    /// Returns the controller's currently queued received status frames.
    pub fn controller_received_frames(&self) -> Result<&[CanFrame], MotorScenarioError> {
        Ok(self
            .session
            .received_by(MOTOR_V1_ENDPOINT, MOTOR_V1_CONTROLLER_ACTOR)?)
    }

    /// Removes and returns received status frames from the controller mailbox.
    ///
    /// This only drains the fixture-facing queue; it never changes the
    /// canonical journal used for trace analysis.
    pub fn drain_controller_received_frames(
        &mut self,
    ) -> Result<Vec<CanFrame>, MotorScenarioError> {
        Ok(self
            .session
            .drain_received_by(MOTOR_V1_ENDPOINT, MOTOR_V1_CONTROLLER_ACTOR)?)
    }

    /// Transmits one typed motor command from the virtual controller.
    pub fn send_controller_command(
        &mut self,
        command: MotorCommand,
    ) -> Result<VirtualTransmitResult, MotorScenarioError> {
        self.send_controller_frame(encode_motor_command(command))
    }

    /// Transmits one raw frame from the virtual controller.
    ///
    /// This deliberately permits malformed addressed frames so integration
    /// tests can prove that the ECU rejects them without changing its plant.
    /// Delivered controller traffic is drained at the next motor input phase.
    pub fn send_controller_frame(
        &mut self,
        frame: CanFrame,
    ) -> Result<VirtualTransmitResult, MotorScenarioError> {
        let result = self
            .session
            .transmit(MOTOR_V1_ENDPOINT, MOTOR_V1_CONTROLLER_ACTOR, frame)?;
        if matches!(result, VirtualTransmitResult::Delivered(_)) {
            self.ensure_input_wakeup()?;
        }
        Ok(result)
    }

    /// Advances the scenario with no wall-clock waits, dispatching every due
    /// input, plant, and publication wake-up through `target`.
    pub fn advance_to(&mut self, target: VirtualInstant) -> Result<(), MotorScenarioError> {
        loop {
            match self.session.advance_to_next_due(target)? {
                VirtualScheduleStep::Due(work) => self.dispatch_due_work(work.id())?,
                VirtualScheduleStep::ReachedTarget => return Ok(()),
            }
        }
    }

    fn ensure_input_wakeup(&mut self) -> Result<(), MotorScenarioError> {
        let due = self.next_plant_tick_after_now()?;
        if self
            .pending_input
            .is_some_and(|(pending_due, _)| pending_due == due)
        {
            return Ok(());
        }
        let schedule_id = self.session.schedule_at(due, VirtualPhase::Input)?;
        self.pending_input = Some((due, schedule_id));
        Ok(())
    }

    fn next_plant_tick_after_now(&self) -> Result<VirtualInstant, MotorScenarioError> {
        let completed_ticks = self.now().as_nanos() / PLANT_TICK_NANOS;
        let next_tick = completed_ticks
            .checked_add(1)
            .ok_or(MotorScenarioError::NextPlantTickOverflow { now: self.now() })?;
        let next_nanos = next_tick
            .checked_mul(PLANT_TICK_NANOS)
            .ok_or(MotorScenarioError::NextPlantTickOverflow { now: self.now() })?;
        Ok(VirtualInstant::from_nanos(next_nanos))
    }

    fn dispatch_due_work(
        &mut self,
        schedule_id: VirtualScheduleId,
    ) -> Result<(), MotorScenarioError> {
        if schedule_id == self.plant_schedule {
            self.ecu.tick_10ms();
        } else if schedule_id == self.status_schedule {
            let status = self.ecu.pending_status_frame();
            self.session
                .transmit(MOTOR_V1_ENDPOINT, MOTOR_V1_MOTOR_ACTOR, status)?;
            self.ecu.confirm_status_published();
        } else if self
            .pending_input
            .is_some_and(|(_, input_schedule)| input_schedule == schedule_id)
        {
            let frames = self
                .session
                .drain_received_by(MOTOR_V1_ENDPOINT, MOTOR_V1_MOTOR_ACTOR)?;
            for frame in frames {
                self.ecu.receive_command_frame(&frame);
            }
            self.pending_input = None;
        } else {
            return Err(MotorScenarioError::UnexpectedSchedule { schedule_id });
        }
        Ok(())
    }
}

impl Default for MotorScenario {
    fn default() -> Self {
        Self::new()
    }
}

/// Failure while driving the motor fixture's virtual scenario.
#[derive(Debug)]
pub enum MotorScenarioError {
    /// A core virtual-session operation was rejected or exhausted.
    VirtualSession(VirtualCanSessionError),
    /// The next strictly future 10 ms plant tick cannot be represented.
    NextPlantTickOverflow {
        /// The unchanged virtual-session instant.
        now: VirtualInstant,
    },
    /// A wake-up not owned by this fixture scenario was released.
    UnexpectedSchedule {
        /// The unknown opaque schedule identity.
        schedule_id: VirtualScheduleId,
    },
}

impl fmt::Display for MotorScenarioError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VirtualSession(error) => {
                write!(formatter, "motor scenario virtual session error: {error}")
            }
            Self::NextPlantTickOverflow { now } => write!(
                formatter,
                "cannot schedule a strictly future motor plant tick after {} ns",
                now.as_nanos()
            ),
            Self::UnexpectedSchedule { schedule_id } => write!(
                formatter,
                "motor scenario received unknown schedule {}",
                schedule_id.value()
            ),
        }
    }
}

impl Error for MotorScenarioError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::VirtualSession(error) => Some(error),
            Self::NextPlantTickOverflow { .. } | Self::UnexpectedSchedule { .. } => None,
        }
    }
}

impl From<VirtualCanSessionError> for MotorScenarioError {
    fn from(error: VirtualCanSessionError) -> Self {
        Self::VirtualSession(error)
    }
}

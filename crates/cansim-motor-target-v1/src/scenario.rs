//! Deterministic virtual-bus composition for the target-position fixture.

use std::error::Error;
use std::fmt;

use cansim_core::{
    CanEndpointId, CanFrame, CanJournal, VirtualActorId, VirtualCanSession, VirtualCanSessionError,
    VirtualInstant, VirtualPhase, VirtualScheduleId, VirtualScheduleStep, VirtualTransmitResult,
};

use crate::{MotorEcu, MotorPlantState, TargetCommand, encode_motor_command};

const PLANT_TICK_NANOS: u64 = 10_000_000;
const STATUS_PERIOD_NANOS: u64 = 100_000_000;
const HEARTBEAT_PERIOD_NANOS: u64 = 500_000_000;

/// Conservative saved-workspace profile: align status with the fixed plant tick.
pub const MIN_STATUS_PERIOD_MS: u64 = 10;
/// Largest supported publication period in the first configurable fixture.
pub const MAX_STATUS_PERIOD_MS: u64 = 1_000;

/// Checks the publication setting without constructing or advancing a scenario.
pub fn validate_status_period_ms(period_ms: u64) -> Result<(), MotorTargetScenarioError> {
    if !(MIN_STATUS_PERIOD_MS..=MAX_STATUS_PERIOD_MS).contains(&period_ms)
        || !period_ms.is_multiple_of(10)
    {
        return Err(MotorTargetScenarioError::InvalidStatusPeriodMs { period_ms });
    }
    Ok(())
}

/// The selected virtual CAN endpoint for this fixture.
pub const MOTOR_TARGET_V1_ENDPOINT: CanEndpointId = CanEndpointId::new(2);
/// Virtual controller actor that originates motor commands.
pub const MOTOR_TARGET_V1_CONTROLLER_ACTOR: VirtualActorId = VirtualActorId::new(3);
/// Virtual ECU actor that publishes status and heartbeat frames.
pub const MOTOR_TARGET_V1_MOTOR_ACTOR: VirtualActorId = VirtualActorId::new(4);

/// Runnable deterministic virtual scenario for `motor-target-v1`.
///
/// A received command applies at the next strictly future 10 ms plant tick.
/// At a shared time, input happens before the plant, which happens before
/// status/heartbeat publication. This makes timing reproducible without a
/// wall-clock wait or a hidden scheduler thread.
#[derive(Debug)]
pub struct MotorTargetScenario {
    session: VirtualCanSession,
    behavior: MotorTargetBehavior,
    cyclic_schedule: Option<VirtualScheduleId>,
    cyclic_command: Option<TargetCommand>,
}

/// One target motor on a caller-owned virtual CAN session. The caller registers
/// its receiver before attaching and drives every wake-up on the same session.
/// Composition must enforce one behavior per receiver and never reuse this
/// behavior with another session: opaque schedule IDs are session-scoped.
#[derive(Debug)]
pub struct MotorTargetBehavior {
    endpoint: CanEndpointId,
    actor: VirtualActorId,
    ecu: MotorEcu,
    plant_schedule: VirtualScheduleId,
    status_schedule: VirtualScheduleId,
    heartbeat_schedule: VirtualScheduleId,
    // Frames are grouped by their strictly-future eligible plant tick. A
    // same-time cyclic send must not leak into an older input wake-up's drain.
    pending_inputs: Vec<(VirtualInstant, VirtualScheduleId, Vec<CanFrame>)>,
}

impl MotorTargetBehavior {
    /// Attach at time zero to an already registered receiver. Callers must
    /// treat a scheduling error as a failed composition, not reuse the session.
    pub fn attach(
        session: &mut VirtualCanSession,
        endpoint: CanEndpointId,
        actor: VirtualActorId,
        period_ms: u64,
    ) -> Result<Self, MotorTargetScenarioError> {
        validate_status_period_ms(period_ms)?;
        if session.now() != VirtualInstant::ZERO {
            return Err(MotorTargetScenarioError::BehaviorAttachAfterStart);
        }
        if !session.received_by(endpoint, actor)?.is_empty() {
            return Err(MotorTargetScenarioError::BehaviorAttachNonemptyMailbox);
        }
        let plant_schedule = session.schedule_periodic_at(
            VirtualInstant::from_nanos(PLANT_TICK_NANOS),
            cansim_core::VirtualDuration::from_nanos(PLANT_TICK_NANOS),
            VirtualPhase::Plant,
        )?;
        let status_schedule = session.schedule_periodic_at(
            VirtualInstant::from_nanos(period_ms * 1_000_000),
            cansim_core::VirtualDuration::from_nanos(period_ms * 1_000_000),
            VirtualPhase::Publish,
        )?;
        let heartbeat_schedule = session.schedule_periodic_at(
            VirtualInstant::from_nanos(HEARTBEAT_PERIOD_NANOS),
            cansim_core::VirtualDuration::from_nanos(HEARTBEAT_PERIOD_NANOS),
            VirtualPhase::Publish,
        )?;
        Ok(Self {
            endpoint,
            actor,
            ecu: MotorEcu::new(),
            plant_schedule,
            status_schedule,
            heartbeat_schedule,
            pending_inputs: Vec::new(),
        })
    }

    #[must_use]
    pub const fn motor_state(&self) -> MotorPlantState {
        self.ecu.plant_state()
    }

    /// Check the session's opaque wake-up before routing it to this behavior.
    #[must_use]
    pub fn owns_schedule(&self, id: VirtualScheduleId) -> bool {
        id == self.plant_schedule
            || id == self.status_schedule
            || id == self.heartbeat_schedule
            || self
                .pending_inputs
                .iter()
                .any(|(_, pending, _)| *pending == id)
    }

    /// Admit delivered mailbox frames at the next strictly future plant tick.
    pub fn notify_delivery(
        &mut self,
        session: &mut VirtualCanSession,
    ) -> Result<(), MotorTargetScenarioError> {
        let now = session.now();
        let completed_ticks = now.as_nanos() / PLANT_TICK_NANOS;
        let next_nanos = completed_ticks
            .checked_add(1)
            .and_then(|n| n.checked_mul(PLANT_TICK_NANOS))
            .ok_or(MotorTargetScenarioError::NextPlantTickOverflow { now })?;
        let due = VirtualInstant::from_nanos(next_nanos);
        let frames = session.drain_received_by(self.endpoint, self.actor)?;
        if frames.is_empty() {
            return Ok(());
        }
        if let Some((_, _, pending)) = self.pending_inputs.iter_mut().find(|(at, _, _)| *at == due)
        {
            pending.extend(frames);
            return Ok(());
        }
        let schedule_id = session.schedule_at(due, VirtualPhase::Input)?;
        self.pending_inputs.push((due, schedule_id, frames));
        Ok(())
    }

    /// Dispatch a wake-up actually returned by this same session's scheduler,
    /// using the caller's emission boundary for every published frame
    /// (including managed recording). Call exactly once per returned wake-up.
    pub fn dispatch_due_work_with<F>(
        &mut self,
        schedule_id: VirtualScheduleId,
        session: &mut VirtualCanSession,
        emit: &mut F,
    ) -> Result<(), MotorTargetScenarioError>
    where
        F: FnMut(
            &mut VirtualCanSession,
            CanEndpointId,
            VirtualActorId,
            CanFrame,
        ) -> Result<VirtualTransmitResult, MotorTargetScenarioError>,
    {
        if schedule_id == self.plant_schedule {
            self.ecu.tick_10ms();
        } else if schedule_id == self.status_schedule {
            emit(
                session,
                self.endpoint,
                self.actor,
                self.ecu.next_status_frame(),
            )?;
        } else if schedule_id == self.heartbeat_schedule {
            emit(
                session,
                self.endpoint,
                self.actor,
                self.ecu.next_heartbeat_frame(),
            )?;
        } else if let Some(index) = self
            .pending_inputs
            .iter()
            .position(|(_, id, _)| *id == schedule_id)
        {
            let (_, _, frames) = self.pending_inputs.remove(index);
            for frame in frames {
                self.ecu.receive_command_frame(&frame);
            }
        } else {
            return Err(MotorTargetScenarioError::UnexpectedSchedule { schedule_id });
        }
        Ok(())
    }
}

impl MotorTargetScenario {
    /// Creates an isolated virtual controller/motor network at time zero.
    #[must_use]
    pub fn new() -> Self {
        Self::with_status_period_ms(STATUS_PERIOD_NANOS / 1_000_000)
            .expect("the default status period is in the supported fixture profile")
    }

    /// Creates the same fixture with a checked 10..=1000 ms status period in
    /// 10 ms increments. Plant/input and heartbeat semantics do not change.
    pub fn with_status_period_ms(period_ms: u64) -> Result<Self, MotorTargetScenarioError> {
        validate_status_period_ms(period_ms)?;
        let mut session = VirtualCanSession::new();
        session
            .add_bus(MOTOR_TARGET_V1_ENDPOINT)
            .expect("fresh target scenario has no duplicate endpoint");
        session
            .register_receiver(MOTOR_TARGET_V1_ENDPOINT, MOTOR_TARGET_V1_CONTROLLER_ACTOR)
            .expect("fresh target scenario has no duplicate controller receiver");
        session
            .register_receiver(MOTOR_TARGET_V1_ENDPOINT, MOTOR_TARGET_V1_MOTOR_ACTOR)
            .expect("fresh target scenario has no duplicate ECU receiver");

        let behavior = MotorTargetBehavior::attach(
            &mut session,
            MOTOR_TARGET_V1_ENDPOINT,
            MOTOR_TARGET_V1_MOTOR_ACTOR,
            period_ms,
        )?;

        Ok(Self {
            session,
            behavior,
            cyclic_schedule: None,
            cyclic_command: None,
        })
    }

    /// Opt-in finite virtual rest-bus command. Deadlines use this session's
    /// scheduler; absent staged input emits nothing, including at Start.
    pub fn with_cyclic_command_ms(
        status_period_ms: u64,
        command_period_ms: u64,
    ) -> Result<Self, MotorTargetScenarioError> {
        validate_status_period_ms(command_period_ms).map_err(|_| {
            MotorTargetScenarioError::InvalidCommandPeriodMs {
                period_ms: command_period_ms,
            }
        })?;
        let mut scenario = Self::with_status_period_ms(status_period_ms)?;
        scenario.cyclic_schedule = Some(scenario.session.schedule_periodic_at(
            VirtualInstant::from_nanos(command_period_ms * 1_000_000),
            cansim_core::VirtualDuration::from_nanos(command_period_ms * 1_000_000),
            VirtualPhase::Input,
        )?);
        Ok(scenario)
    }

    /// Replaces input for later deadlines; never transmits at the call site.
    pub fn stage_cyclic_command(
        &mut self,
        command: TargetCommand,
    ) -> Result<(), MotorTargetScenarioError> {
        if self.cyclic_schedule.is_none() {
            return Err(MotorTargetScenarioError::CyclicCommandUnavailable);
        }
        self.cyclic_command = Some(command);
        Ok(())
    }

    /// Returns current virtual time.
    #[must_use]
    pub const fn now(&self) -> VirtualInstant {
        self.session.now()
    }

    /// Returns current physical-model state.
    #[must_use]
    pub const fn motor_state(&self) -> MotorPlantState {
        self.behavior.motor_state()
    }

    /// Returns append-only virtual trace evidence.
    #[must_use]
    pub const fn journal(&self) -> &CanJournal {
        self.session.journal()
    }

    /// Compose a trusted application recorder's create/drain/finalize boundary
    /// around this exact session without adding storage dependencies here.
    /// The recorder enforces fresh-start/source continuity. Its caller must
    /// route all emissions through the `_with` APIs, never transmit from this
    /// lifecycle callback. This does not reserve or roll back a scheduler tick.
    pub fn with_recording_session<R, E>(
        &mut self,
        operation: impl FnOnce(&mut VirtualCanSession) -> Result<R, E>,
    ) -> Result<R, E> {
        operation(&mut self.session)
    }

    /// Reads controller mailbox frames without changing canonical journal evidence.
    pub fn controller_received_frames(&self) -> Result<&[CanFrame], MotorTargetScenarioError> {
        Ok(self
            .session
            .received_by(MOTOR_TARGET_V1_ENDPOINT, MOTOR_TARGET_V1_CONTROLLER_ACTOR)?)
    }

    /// Drains only the controller mailbox; it never removes journal evidence.
    pub fn drain_controller_received_frames(
        &mut self,
    ) -> Result<Vec<CanFrame>, MotorTargetScenarioError> {
        Ok(self
            .session
            .drain_received_by(MOTOR_TARGET_V1_ENDPOINT, MOTOR_TARGET_V1_CONTROLLER_ACTOR)?)
    }

    /// Transmits one validated target command from the virtual controller.
    pub fn send_controller_command(
        &mut self,
        command: TargetCommand,
    ) -> Result<VirtualTransmitResult, MotorTargetScenarioError> {
        self.send_controller_frame(encode_motor_command(command))
    }

    /// Sends through one application-selected emission boundary. Cyclic input
    /// and scheduled publication must use the same callback for managed capture.
    pub fn send_controller_command_with<F>(
        &mut self,
        command: TargetCommand,
        emit: &mut F,
    ) -> Result<VirtualTransmitResult, MotorTargetScenarioError>
    where
        F: FnMut(
            &mut VirtualCanSession,
            CanEndpointId,
            VirtualActorId,
            CanFrame,
        ) -> Result<VirtualTransmitResult, MotorTargetScenarioError>,
    {
        self.send_controller_frame_with(encode_motor_command(command), emit)
    }

    /// Transmits raw controller input so malformed addressed frames can be
    /// tested as trace evidence without causing a plant mutation.
    pub fn send_controller_frame(
        &mut self,
        frame: CanFrame,
    ) -> Result<VirtualTransmitResult, MotorTargetScenarioError> {
        self.send_controller_frame_with(frame, &mut direct_emission)
    }

    /// Raw input variant of the same managed emission seam; successful logical
    /// delivery retains the existing strictly-future input eligibility rule.
    pub fn send_controller_frame_with<F>(
        &mut self,
        frame: CanFrame,
        emit: &mut F,
    ) -> Result<VirtualTransmitResult, MotorTargetScenarioError>
    where
        F: FnMut(
            &mut VirtualCanSession,
            CanEndpointId,
            VirtualActorId,
            CanFrame,
        ) -> Result<VirtualTransmitResult, MotorTargetScenarioError>,
    {
        let result = emit(
            &mut self.session,
            MOTOR_TARGET_V1_ENDPOINT,
            MOTOR_TARGET_V1_CONTROLLER_ACTOR,
            frame,
        )?;
        if matches!(result, VirtualTransmitResult::Delivered(_)) {
            self.behavior.notify_delivery(&mut self.session)?;
        }
        Ok(result)
    }

    /// Advances deterministic virtual time to `target`.
    pub fn advance_to(&mut self, target: VirtualInstant) -> Result<(), MotorTargetScenarioError> {
        self.advance_to_with(target, &mut direct_emission)
    }

    /// Advances on the original scheduler while routing every TX through emit.
    /// A callback failure is returned immediately, without fallback or retry.
    /// Already-dispatched clock/plant/ECU work is not transactional or rewound.
    pub fn advance_to_with<F>(
        &mut self,
        target: VirtualInstant,
        emit: &mut F,
    ) -> Result<(), MotorTargetScenarioError>
    where
        F: FnMut(
            &mut VirtualCanSession,
            CanEndpointId,
            VirtualActorId,
            CanFrame,
        ) -> Result<VirtualTransmitResult, MotorTargetScenarioError>,
    {
        loop {
            match self.session.advance_to_next_due(target)? {
                VirtualScheduleStep::Due(work) => self.dispatch_due_work_with(work.id(), emit)?,
                VirtualScheduleStep::ReachedTarget => return Ok(()),
            }
        }
    }

    fn dispatch_due_work_with<F>(
        &mut self,
        schedule_id: VirtualScheduleId,
        emit: &mut F,
    ) -> Result<(), MotorTargetScenarioError>
    where
        F: FnMut(
            &mut VirtualCanSession,
            CanEndpointId,
            VirtualActorId,
            CanFrame,
        ) -> Result<VirtualTransmitResult, MotorTargetScenarioError>,
    {
        if self.cyclic_schedule == Some(schedule_id) {
            if let Some(command) = self.cyclic_command {
                self.send_controller_command_with(command, emit)?;
            }
            Ok(())
        } else {
            self.behavior
                .dispatch_due_work_with(schedule_id, &mut self.session, emit)
        }
    }
}

fn direct_emission(
    session: &mut VirtualCanSession,
    endpoint: CanEndpointId,
    sender: VirtualActorId,
    frame: CanFrame,
) -> Result<VirtualTransmitResult, MotorTargetScenarioError> {
    Ok(session.transmit(endpoint, sender, frame)?)
}

impl Default for MotorTargetScenario {
    fn default() -> Self {
        Self::new()
    }
}

/// Failure while executing the target fixture on the virtual bus.
#[derive(Debug)]
pub enum MotorTargetScenarioError {
    /// An application-selected emission boundary refused or failed. This says
    /// nothing about persistence of preceding successful emissions.
    Emission(String),
    InvalidStatusPeriodMs {
        period_ms: u64,
    },
    InvalidCommandPeriodMs {
        period_ms: u64,
    },
    CyclicCommandUnavailable,
    BehaviorAttachAfterStart,
    BehaviorAttachNonemptyMailbox,
    VirtualSession(VirtualCanSessionError),
    NextPlantTickOverflow {
        now: VirtualInstant,
    },
    UnexpectedSchedule {
        schedule_id: VirtualScheduleId,
    },
}

impl fmt::Display for MotorTargetScenarioError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Emission(message) => write!(formatter, "target motor emission failed: {message}"),
            Self::InvalidCommandPeriodMs { period_ms } => write!(
                formatter,
                "command period must be 10..=1000 in 10 ms increments, got {period_ms}"
            ),
            Self::BehaviorAttachAfterStart => {
                formatter.write_str("motor behavior must attach at virtual time zero")
            }
            Self::BehaviorAttachNonemptyMailbox => {
                formatter.write_str("motor behavior requires an empty receiver mailbox")
            }
            Self::CyclicCommandUnavailable => {
                formatter.write_str("this scenario has no cyclic command schedule")
            }
            Self::InvalidStatusPeriodMs { period_ms } => write!(
                formatter,
                "status_period_ms must be 10..=1000 in 10 ms increments, got {period_ms}"
            ),
            Self::VirtualSession(error) => {
                write!(formatter, "target motor virtual-session error: {error}")
            }
            Self::NextPlantTickOverflow { now } => write!(
                formatter,
                "cannot schedule a strictly future target-motor plant tick after {} ns",
                now.as_nanos()
            ),
            Self::UnexpectedSchedule { schedule_id } => write!(
                formatter,
                "target motor scenario received unknown schedule {}",
                schedule_id.value()
            ),
        }
    }
}

impl Error for MotorTargetScenarioError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::VirtualSession(error) => Some(error),
            Self::Emission(_)
            | Self::InvalidStatusPeriodMs { .. }
            | Self::InvalidCommandPeriodMs { .. }
            | Self::CyclicCommandUnavailable
            | Self::BehaviorAttachAfterStart
            | Self::BehaviorAttachNonemptyMailbox
            | Self::NextPlantTickOverflow { .. }
            | Self::UnexpectedSchedule { .. } => None,
        }
    }
}

impl From<VirtualCanSessionError> for MotorTargetScenarioError {
    fn from(error: VirtualCanSessionError) -> Self {
        Self::VirtualSession(error)
    }
}

//! Bounded configured-node profile on the canonical virtual CAN transport.
use crate::virtual_lock::VirtualLockReceiver;
use crate::{
    ServoNodeBehavior, ServoWorkbenchCanMode, ServoWorkbenchDefinition, ServoWorkbenchMessage,
};
use cansim_core::{
    CanEndpointId, CanFdFlags, CanFrame, CanFrameForm, CanJournalPayload, CanObservationProvenance,
    VirtualActorId, VirtualCanSession, VirtualInstant, VirtualTransmitResult,
};
use std::collections::VecDeque;

const BUS: CanEndpointId = CanEndpointId::new(1);
const MAX_FRAMES: usize = 1024;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfiguredNodeObservation {
    pub sequence: u64,
    pub time_ns: u64,
    pub source: String,
    pub can_id: u16,
    pub data: Vec<u8>,
    pub fd: Option<CanFdFlags>,
}
impl ConfiguredNodeObservation {
    pub fn frame(&self) -> Result<CanFrame, String> {
        ServoWorkbenchMessage {
            can_id: self.can_id,
            data: self.data.clone(),
            fd: self.fd,
        }
        .frame()
    }
    pub fn dlc(&self) -> u8 {
        self.frame()
            .expect("validated observation")
            .data_length_code()
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfiguredNodeReceiver {
    pub id: String,
    pub received: usize,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfiguredNodeDecision {
    pub node_id: String,
    pub input_sequence: u64,
    pub verdict: String,
    pub locked: bool,
    pub last_accepted_sequence: Option<u64>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfiguredNodeReport {
    pub network: String,
    pub can_mode: ServoWorkbenchCanMode,
    pub running: bool,
    pub time_ms: u64,
    pub observations: Vec<ConfiguredNodeObservation>,
    pub receivers: Vec<ConfiguredNodeReceiver>,
    pub decisions: Vec<ConfiguredNodeDecision>,
}

pub struct ConfiguredNodeMeasurement {
    definition: ServoWorkbenchDefinition,
    session: VirtualCanSession,
    running: bool,
    observations: Vec<ConfiguredNodeObservation>,
    received: Vec<usize>,
    decisions: Vec<ConfiguredNodeDecision>,
    next_due: Vec<Option<u64>>,
    locks: Vec<VirtualLockReceiver>,
}
impl ConfiguredNodeMeasurement {
    pub fn start(definition: &ServoWorkbenchDefinition) -> Result<Self, String> {
        let mut session = VirtualCanSession::new();
        session.add_bus(BUS).map_err(|e| e.to_string())?;
        let count = definition.spec().nodes.len() + 2;
        for i in 0..count {
            session
                .register_receiver(BUS, VirtualActorId::new(i as u64 + 1))
                .map_err(|e| e.to_string())?;
        }
        let next_due = definition
            .spec()
            .nodes
            .iter()
            .map(|n| match n.behavior {
                ServoNodeBehavior::Periodic { period_ms } => Some(period_ms),
                _ => None,
            })
            .collect();
        Ok(Self {
            definition: definition.clone(),
            session,
            running: true,
            observations: Vec::new(),
            received: vec![0; count],
            decisions: Vec::new(),
            next_due,
            locks: (0..count - 2)
                .map(|_| VirtualLockReceiver::default())
                .collect(),
        })
    }
    pub fn report(&self) -> ConfiguredNodeReport {
        let ids = ["controller", "ecu"]
            .into_iter()
            .map(str::to_string)
            .chain(self.definition.spec().nodes.iter().map(|n| n.id.clone()));
        ConfiguredNodeReport {
            network: self.definition.spec().network.clone(),
            can_mode: self.definition.spec().can_mode,
            running: self.running,
            time_ms: self.session.now().as_nanos() / 1_000_000,
            observations: self.observations.clone(),
            receivers: ids
                .zip(self.received.iter())
                .map(|(id, received)| ConfiguredNodeReceiver {
                    id,
                    received: *received,
                })
                .collect(),
            decisions: self.decisions.clone(),
        }
    }
    pub fn stop(&mut self) {
        self.running = false;
    }
    pub fn send(&mut self, id: &str) -> Result<(), String> {
        if !self.running {
            return Err("measurement is stopped".into());
        }
        let i = self
            .definition
            .spec()
            .nodes
            .iter()
            .position(|n| n.id == id)
            .ok_or("unknown node")?;
        if !matches!(
            self.definition.spec().nodes[i].behavior,
            ServoNodeBehavior::OnDemand
        ) {
            return Err("node is not an on-demand publisher".into());
        }
        self.emit_chain(i)
    }
    pub fn advance_ms(&mut self, ms: u64) -> Result<(), String> {
        if !self.running {
            return Err("measurement is stopped".into());
        }
        if ms > 1000 {
            return Err("advance exceeds 1000 ms".into());
        }
        let target = self
            .session
            .now()
            .as_nanos()
            .checked_add(ms * 1_000_000)
            .ok_or("time overflow")?;
        loop {
            let next = self
                .next_due
                .iter()
                .enumerate()
                .filter_map(|(i, t)| t.map(|t| (t, i)))
                .min();
            let Some((due, i)) = next else { break };
            if due > target / 1_000_000 {
                break;
            }
            self.session
                .advance_to(VirtualInstant::from_nanos(due * 1_000_000))
                .map_err(|e| e.to_string())?;
            if let ServoNodeBehavior::Periodic { period_ms } =
                self.definition.spec().nodes[i].behavior
            {
                self.next_due[i] = due.checked_add(period_ms);
            }
            self.emit_chain(i)?;
        }
        self.session
            .advance_to(VirtualInstant::from_nanos(target))
            .map_err(|e| e.to_string())
    }
    fn emit_chain(&mut self, initial: usize) -> Result<(), String> {
        let mut pending = VecDeque::from([initial]);
        while let Some(i) = pending.pop_front() {
            if self.observations.len() >= MAX_FRAMES {
                self.running = false;
                return Err("measurement frame limit reached; stopped".into());
            }
            let node = &self.definition.spec().nodes[i];
            let frame = node
                .message
                .as_ref()
                .ok_or("node has no message")?
                .frame()?;
            let actor = VirtualActorId::new(i as u64 + 3);
            let before = self.session.journal().entries().len();
            let receipt = self
                .session
                .transmit(BUS, actor, frame.clone())
                .map_err(|e| e.to_string())?;
            let VirtualTransmitResult::Delivered(tx_id) = receipt else {
                return Err("virtual bus rejected transmission".into());
            };
            let entry = self.session.journal().entries()[before..]
                .iter()
                .find(|e| matches!(e.payload(), CanJournalPayload::FrameObserved(_)))
                .ok_or("missing transport observation")?;
            let CanJournalPayload::FrameObserved(fact) = entry.payload() else {
                unreachable!()
            };
            if fact.provenance() != CanObservationProvenance::VirtualActor(actor)
                || fact.caused_by_tx() != Some(tx_id)
            {
                return Err("invalid transport observation provenance".into());
            }
            let frame = fact.frame().clone();
            let sequence = entry.sequence().value();
            self.observations.push(ConfiguredNodeObservation {
                sequence,
                time_ns: entry.at().as_nanos(),
                source: node.id.clone(),
                can_id: frame.identifier().raw() as u16,
                data: frame.payload().unwrap_or_default().to_vec(),
                fd: frame.fd_flags(),
            });
            // Drain each real mailbox after every emission so bounded runs do not retain duplicates.
            for j in 0..self.received.len() {
                let delivered = self
                    .session
                    .drain_received_by(BUS, VirtualActorId::new(j as u64 + 1))
                    .map_err(|e| e.to_string())?;
                self.received[j] += delivered.len();
            }
            for (j, target) in self.definition.spec().nodes.iter().enumerate() {
                if i == j {
                    continue;
                }
                match target.behavior {
                    ServoNodeBehavior::Receive { trigger_can_id }
                        if frame.form() == CanFrameForm::ClassicData
                            && u32::from(trigger_can_id) == frame.identifier().raw() =>
                    {
                        pending.push_back(j)
                    }
                    ServoNodeBehavior::ReceiveFd { trigger_can_id }
                        if frame.form() == CanFrameForm::FdData
                            && u32::from(trigger_can_id) == frame.identifier().raw() =>
                    {
                        pending.push_back(j)
                    }
                    ServoNodeBehavior::AuthenticatedReceive { trigger_can_id }
                        if frame.form() == CanFrameForm::ClassicData
                            && u32::from(trigger_can_id) == frame.identifier().raw() =>
                    {
                        let decision = self.locks[j].inspect(&frame, sequence);
                        if decision.verdict.accepted() {
                            pending.push_back(j);
                        }
                        self.decisions.push(ConfiguredNodeDecision {
                            node_id: target.id.clone(),
                            input_sequence: sequence,
                            verdict: decision.verdict.as_str().to_string(),
                            locked: decision.locked,
                            last_accepted_sequence: decision.last_accepted_sequence,
                        });
                    }
                    _ => (),
                }
            }
        }
        Ok(())
    }
}

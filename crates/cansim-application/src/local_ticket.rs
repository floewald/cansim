//! Owned LOCAL-001: bounded receiver-layer fault and original virtual evidence.
use crate::prepare_virtual_arxml;
use cansim_core::freshness::FreshnessMonitor;
use cansim_core::{
    CanEndpointId, CanFdFlags, CanFrame, CanFrameForm, CanFrameObserved, CanIdentifier,
    CanJournalPayload, ErrorStateIndicator, VirtualActorId, VirtualCanSession, VirtualInstant,
    VirtualPhase, VirtualScheduleStep,
};
use cansim_definition::FrameDecodeOutcome;

const MS: u64 = 1_000_000;
const BUS: CanEndpointId = CanEndpointId::new(1);
const OTHER_BUS: CanEndpointId = CanEndpointId::new(2);
const SOURCE: VirtualActorId = VirtualActorId::new(1);
const RECEIVER: VirtualActorId = VirtualActorId::new(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketModel {
    Faulty,
    Corrected,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketCase {
    Missing,
    AtDeadline,
    WrongBus,
    ExtendedId,
    WrongForm,
    WrongLength,
    EvidenceGap,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketVerdict {
    Pass,
    Fail,
    Inconclusive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketFrame {
    pub sequence: u64,
    pub at_ns: u64,
    pub observation: CanFrameObserved,
    /// Delivery past the receiver-layer suppression gate, not bus visibility.
    pub delivered: bool,
    pub accepted: bool,
    pub decoded_value: Option<u64>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketEvaluation {
    pub at_ns: u64,
    pub healthy: bool,
    pub expected_healthy: bool,
    pub last_value: Option<u64>,
    pub last_sequence: Option<u64>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalTicketReport {
    pub implementation_digest: String,
    pub model: TicketModel,
    pub case: TicketCase,
    pub verdict: TicketVerdict,
    pub evidence_complete: bool,
    pub definition_digest: String,
    pub channel_path: String,
    pub frames: Vec<TicketFrame>,
    pub evaluations: Vec<TicketEvaluation>,
}

/// Fixed IDs map to owned scenarios only; they are not scripts or file paths.
pub fn run_local_ticket_named(model: &str, case: &str) -> Result<LocalTicketReport, String> {
    let model = parse_ticket_model(model)?;
    let case = parse_ticket_case(case)?;
    run_local_ticket(model, case)
}

pub(crate) fn parse_ticket_model(model: &str) -> Result<TicketModel, String> {
    Ok(match model {
        "faulty" => TicketModel::Faulty,
        "corrected" => TicketModel::Corrected,
        _ => return Err("unknown LOCAL-001 model".into()),
    })
}

pub(crate) fn parse_ticket_case(case: &str) -> Result<TicketCase, String> {
    Ok(match case {
        "missing" => TicketCase::Missing,
        "at_deadline" => TicketCase::AtDeadline,
        "wrong_bus" => TicketCase::WrongBus,
        "extended_id" => TicketCase::ExtendedId,
        "wrong_form" => TicketCase::WrongForm,
        "wrong_length" => TicketCase::WrongLength,
        "evidence_gap" => TicketCase::EvidenceGap,
        _ => return Err("unknown LOCAL-001 case".into()),
    })
}

pub fn run_local_ticket(model: TicketModel, case: TicketCase) -> Result<LocalTicketReport, String> {
    let definition =
        prepare_virtual_arxml(include_str!("../../../examples/arxml/virtual-servo.arxml"))?;
    let mut session = VirtualCanSession::new();
    for bus in [BUS, OTHER_BUS] {
        session.add_bus(bus).map_err(|e| e.to_string())?;
        session
            .register_receiver(bus, RECEIVER)
            .map_err(|e| e.to_string())?;
    }
    let mut sources = Vec::new();
    for at_ms in (0..=700).step_by(100) {
        sources.push(
            session
                .schedule_at(VirtualInstant::from_nanos(at_ms * MS), VirtualPhase::Input)
                .map_err(|e| e.to_string())?,
        );
    }
    // The ticket fixes same-instant ordering locally; no global scheduler change.
    let mut checks = Vec::new();
    for at_ns in [
        0,
        100 * MS,
        200 * MS,
        300 * MS,
        400 * MS,
        500 * MS - 1,
        500 * MS,
        600 * MS,
        700 * MS,
    ] {
        checks.push(
            session
                .schedule_at(VirtualInstant::from_nanos(at_ns), VirtualPhase::Publish)
                .map_err(|e| e.to_string())?,
        );
    }
    let timeout = match model {
        TicketModel::Faulty => 400 * MS,
        TicketModel::Corrected => 300 * MS,
    };
    let mut receiver = FreshnessMonitor::new(timeout)?;
    let mut last_value = None;
    let mut last_sequence = None;
    let mut report = LocalTicketReport {
        implementation_digest: implementation_digest(),
        model,
        case,
        verdict: TicketVerdict::Pass,
        evidence_complete: case != TicketCase::EvidenceGap,
        definition_digest: definition.digest.clone(),
        channel_path: definition.definition.channels()[0].path().into(),
        frames: Vec::new(),
        evaluations: Vec::new(),
    };
    loop {
        let step = session
            .advance_to_next_due(VirtualInstant::from_nanos(700 * MS))
            .map_err(|e| e.to_string())?;
        let VirtualScheduleStep::Due(work) = step else {
            break;
        };
        let at_ns = session.now().as_nanos();
        let gap = case == TicketCase::EvidenceGap && (400 * MS..=600 * MS).contains(&at_ns);
        if sources.contains(&work.id()) {
            let boundary = at_ns == 500 * MS;
            let bus = if boundary && case == TicketCase::WrongBus {
                OTHER_BUS
            } else {
                BUS
            };
            let id = if boundary && case == TicketCase::ExtendedId {
                CanIdentifier::extended(0x101)
            } else {
                CanIdentifier::standard(0x101)
            }
            .map_err(|e| e.to_string())?;
            let bytes = [10, 0, 88, 2, 3, 0, 100, 0];
            let frame = if boundary && case == TicketCase::WrongForm {
                CanFrame::fd_data(
                    id,
                    &bytes,
                    CanFdFlags::new(false, ErrorStateIndicator::ErrorActive),
                )
            } else {
                CanFrame::classic_data(
                    id,
                    if boundary && case == TicketCase::WrongLength {
                        &bytes[..7]
                    } else {
                        &bytes
                    },
                )
            }
            .map_err(|e| e.to_string())?;
            session
                .transmit(bus, SOURCE, frame.clone())
                .map_err(|e| e.to_string())?;
            let delivery = session
                .drain_received_by(bus, RECEIVER)
                .map_err(|e| e.to_string())?;
            if delivery != [frame.clone()] {
                return Err("LOCAL-001 mailbox differs from source".into());
            }
            let (sequence, observation) = session
                .journal()
                .entries()
                .iter()
                .rev()
                .find_map(|entry| match entry.payload() {
                    CanJournalPayload::FrameObserved(observation) => {
                        Some((entry.sequence().value(), observation.clone()))
                    }
                    _ => None,
                })
                .ok_or("LOCAL-001 source observation absent")?;
            let delivered = at_ns <= 200 * MS
                || (boundary && !matches!(case, TicketCase::Missing | TicketCase::EvidenceGap));
            let identity_matches = bus == BUS
                && frame.identifier()
                    == CanIdentifier::standard(0x101).map_err(|e| e.to_string())?
                && frame.form() == CanFrameForm::ClassicData
                && frame.payload().map(<[u8]>::len) == Some(8);
            let decoded_value = if identity_matches {
                match definition.definition.decode(&frame) {
                    FrameDecodeOutcome::Decoded(message) => message
                        .samples()
                        .iter()
                        .find(|s| s.signal_name() == "ModelPosition")
                        .map(|s| s.raw_value()),
                    _ => None,
                }
            } else {
                None
            };
            let accepted = delivered && decoded_value.is_some();
            if accepted {
                receiver.observe(at_ns)?;
                last_value = decoded_value;
                last_sequence = Some(sequence);
            }
            if !gap {
                report.frames.push(TicketFrame {
                    sequence,
                    at_ns,
                    observation,
                    delivered,
                    accepted,
                    decoded_value,
                });
            }
        } else if checks.contains(&work.id()) {
            let healthy = receiver.evaluate(at_ns)?.unwrap_or(false);
            // Independent oracle derived from the ticket's schedule and 300 ms
            // requirement, not the receiver's timeout or accepted-frame history.
            let expected_healthy = at_ns < 500 * MS || case == TicketCase::AtDeadline;
            if !gap {
                report.evaluations.push(TicketEvaluation {
                    at_ns,
                    healthy,
                    expected_healthy,
                    last_value,
                    last_sequence,
                });
            }
        } else {
            return Err("unexpected LOCAL-001 wakeup".into());
        }
    }
    report.verdict = if !report.evidence_complete {
        TicketVerdict::Inconclusive
    } else if report
        .evaluations
        .iter()
        .any(|e| e.healthy != e.expected_healthy)
    {
        TicketVerdict::Fail
    } else {
        TicketVerdict::Pass
    };
    Ok(report)
}

// This identifies compiled source inputs for this behavior, including dirty
// edits. It deliberately is not a claim to hash the executable or compiler.
fn implementation_digest() -> String {
    use sha2::{Digest, Sha256};
    let inputs = [
        ("ticket", include_str!("local_ticket.rs")),
        ("arxml-binding", include_str!("virtual_arxml.rs")),
        (
            "freshness",
            include_str!("../../cansim-core/src/freshness.rs"),
        ),
        (
            "clock",
            include_str!("../../cansim-core/src/virtual_time.rs"),
        ),
        ("bus", include_str!("../../cansim-core/src/virtual_bus.rs")),
        ("journal", include_str!("../../cansim-core/src/journal.rs")),
        ("frames", include_str!("../../cansim-core/src/lib.rs")),
        (
            "arxml",
            include_str!("../../cansim-definition/src/arxml.rs"),
        ),
        (
            "decoder",
            include_str!("../../cansim-definition/src/lib.rs"),
        ),
        ("dependencies", include_str!("../../../Cargo.lock")),
    ];
    let mut hash = Sha256::new();
    for (name, source) in inputs {
        hash.update((name.len() as u64).to_le_bytes());
        hash.update(name.as_bytes());
        hash.update((source.len() as u64).to_le_bytes());
        hash.update(source.as_bytes());
    }
    format!("{:x}", hash.finalize())
}

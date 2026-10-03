//! Bounded historical diagnostics, derived from validated facts rather than logs.

use cansim_core::{CanFrameForm, CanTxId, RecordingId};
use cansim_physical::{
    CanControllerState, GatewayHealthState, GatewayProtocolFaultKind, HostDataLossReason,
    HostProtocolFaultKind, PhysicalAdapterCapabilities, PhysicalDataLossQuantity,
    PhysicalDataLossReason, PhysicalEventScope, PhysicalGatewayEvent, PhysicalHistoryFact,
    PhysicalHistorySequence, PhysicalHistorySource, PhysicalTxTerminalOutcome,
};
use cansim_recording_local::PhysicalRecordingDisposition;

pub const MAX_PHYSICAL_DIAGNOSTIC_CONCERNS: usize = 16;

/// Counts span the entire retained artifact, regardless of the displayed page.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalDiagnosticCounts {
    pub facts: usize,
    pub capability_reports: usize,
    pub can_frames: usize,
    pub classic_data_frames: usize,
    pub classic_remote_frames: usize,
    pub can_fd_frames: usize,
    pub tx_accepted: usize,
    pub tx_terminal: usize,
}

/// The raw fact owns all source/clock/provenance details; this reference does
/// not invent gateway time for a host-only concern.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalDiagnosticConcern {
    pub raw_fact: PhysicalHistorySequence,
    pub kind: PhysicalDiagnosticConcernKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalDiagnosticConcernKind {
    GatewayDataLoss {
        quantity: PhysicalDataLossQuantity,
        reason: PhysicalDataLossReason,
    },
    HostDataLoss {
        quantity: PhysicalDataLossQuantity,
        reason: HostDataLossReason,
    },
    GatewayProtocolFault {
        kind: GatewayProtocolFaultKind,
    },
    HostProtocolFault {
        kind: HostProtocolFaultKind,
    },
    GatewayDisconnected,
    UnknownTx {
        tx_id: CanTxId,
    },
    TxNotSuccessful {
        tx_id: CanTxId,
        outcome: PhysicalTxTerminalOutcome,
    },
    ControllerState {
        state: CanControllerState,
    },
    GatewayHealth {
        state: GatewayHealthState,
    },
    ScopeChanged {
        previous: PhysicalEventScope,
        observed: PhysicalEventScope,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalCapabilityEvidence {
    pub raw_fact: PhysicalHistorySequence,
    pub report: PhysicalAdapterCapabilities,
}

/// A detached read model: editing a returned value cannot change its recording,
/// open serial or grant physical authority. No field asserts current freshness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalRecordingDiagnostics {
    pub recording_id: RecordingId,
    pub source: PhysicalHistorySource,
    pub disposition: PhysicalRecordingDisposition,
    pub source_history_exhausted: Option<bool>,
    pub counts: PhysicalDiagnosticCounts,
    pub latest_capability: Option<PhysicalCapabilityEvidence>,
    /// Capability continuity at the verified historical tail, NOT live readiness.
    pub tail_capability: Option<PhysicalCapabilityEvidence>,
    pub concerns: Vec<PhysicalDiagnosticConcern>,
    pub total_concerns: usize,
    pub omitted_concerns: usize,
}

impl PhysicalRecordingDiagnostics {
    /// Neither private container carries a verified firmware build identity.
    #[must_use]
    pub const fn firmware_build_identity(&self) -> Option<&str> {
        None
    }

    /// TX facts are not the complete Arm/operator/Disarm authority audit lane.
    #[must_use]
    pub const fn authority_audit_available(&self) -> bool {
        false
    }

    pub(crate) fn from_history(
        recording_id: RecordingId,
        source: PhysicalHistorySource,
        disposition: PhysicalRecordingDisposition,
        source_history_exhausted: Option<bool>,
        facts: &[PhysicalHistoryFact],
    ) -> Self {
        let mut summary = Self {
            recording_id,
            source,
            disposition,
            source_history_exhausted,
            counts: PhysicalDiagnosticCounts::default(),
            latest_capability: None,
            tail_capability: None,
            concerns: Vec::new(),
            total_concerns: 0,
            omitted_concerns: 0,
        };
        let mut last_scope = None;
        for fact in facts {
            summary.counts.facts += 1;
            // Known host scope is also evidence of a lifecycle boundary. It is
            // not a new gateway timestamp or sequence, and never grants readiness.
            let scope = fact
                .event()
                .gateway_metadata()
                .map(|m| m.scope())
                .or_else(|| {
                    fact.event()
                        .host_metadata()
                        .and_then(|m| m.last_known_scope())
                });
            if let Some(observed) = scope {
                if let Some(previous) = last_scope.filter(|previous| *previous != observed) {
                    summary.tail_capability = None;
                    summary.note(
                        fact,
                        PhysicalDiagnosticConcernKind::ScopeChanged { previous, observed },
                    );
                }
                last_scope = Some(observed);
            }
            match fact.event() {
                PhysicalGatewayEvent::Capabilities(report) => {
                    summary.counts.capability_reports += 1;
                    let evidence = PhysicalCapabilityEvidence {
                        raw_fact: fact.append_sequence(),
                        report: *report,
                    };
                    summary.latest_capability = Some(evidence);
                    summary.tail_capability = Some(evidence);
                }
                PhysicalGatewayEvent::CanFrameObserved(observed) => {
                    summary.counts.can_frames += 1;
                    match observed.frame().form() {
                        CanFrameForm::ClassicData => summary.counts.classic_data_frames += 1,
                        CanFrameForm::ClassicRemote => summary.counts.classic_remote_frames += 1,
                        CanFrameForm::FdData => summary.counts.can_fd_frames += 1,
                    }
                }
                PhysicalGatewayEvent::TxAccepted(_) => summary.counts.tx_accepted += 1,
                PhysicalGatewayEvent::TxTerminalResult(_) => summary.counts.tx_terminal += 1,
                _ => {}
            }
            if let Some(kind) = concern(fact.event()) {
                // Keep folding after the presentation bound: a late failure must
                // still invalidate the tail and contribute to omission counts.
                summary.tail_capability = None;
                summary.note(fact, kind);
            }
        }
        if !matches!(disposition, PhysicalRecordingDisposition::Finalized { .. })
            || source_history_exhausted == Some(true)
        {
            summary.tail_capability = None;
        }
        summary
    }

    fn note(&mut self, fact: &PhysicalHistoryFact, kind: PhysicalDiagnosticConcernKind) {
        self.total_concerns += 1;
        if self.concerns.len() < MAX_PHYSICAL_DIAGNOSTIC_CONCERNS {
            self.concerns.push(PhysicalDiagnosticConcern {
                raw_fact: fact.append_sequence(),
                kind,
            });
        } else {
            self.omitted_concerns += 1;
        }
    }
}

fn concern(event: &PhysicalGatewayEvent) -> Option<PhysicalDiagnosticConcernKind> {
    use PhysicalDiagnosticConcernKind as Kind;
    match event {
        PhysicalGatewayEvent::DataLoss(v) => Some(Kind::GatewayDataLoss {
            quantity: v.quantity(),
            reason: v.reason(),
        }),
        PhysicalGatewayEvent::HostDataLoss(v) => Some(Kind::HostDataLoss {
            quantity: v.quantity(),
            reason: v.reason(),
        }),
        PhysicalGatewayEvent::ProtocolFault(v) => {
            Some(Kind::GatewayProtocolFault { kind: v.kind() })
        }
        PhysicalGatewayEvent::HostProtocolFault(v) => {
            Some(Kind::HostProtocolFault { kind: v.kind() })
        }
        PhysicalGatewayEvent::HostGatewayDisconnected(_) => Some(Kind::GatewayDisconnected),
        PhysicalGatewayEvent::HostTxTerminalResultUnknown(v) => {
            Some(Kind::UnknownTx { tx_id: v.tx_id() })
        }
        PhysicalGatewayEvent::TxTerminalResult(v)
            if v.outcome() != PhysicalTxTerminalOutcome::ControllerReportedSuccess =>
        {
            Some(Kind::TxNotSuccessful {
                tx_id: v.tx_id(),
                outcome: v.outcome(),
            })
        }
        PhysicalGatewayEvent::ControllerStateChanged(v)
            if v.state() != CanControllerState::Running =>
        {
            Some(Kind::ControllerState { state: v.state() })
        }
        PhysicalGatewayEvent::Health(v) if v.state() != GatewayHealthState::Ready => {
            Some(Kind::GatewayHealth { state: v.state() })
        }
        _ => None,
    }
}

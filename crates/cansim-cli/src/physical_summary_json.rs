//! Outer serialization of existing application diagnostics, not a trace reader,
//! canonical event format, automation service or physical readiness policy.
use cansim_application::{
    PhysicalCapabilityEvidence, PhysicalDiagnosticConcernKind, PhysicalRecordingDisposition,
    PhysicalStreamRecordingAnalysis,
};
use cansim_physical::{
    HostEventMetadata, PhysicalDataLossQuantity, PhysicalEventMetadata, PhysicalEventScope,
    PhysicalHistorySource, PhysicalTxTerminalOutcome,
};
use serde_json::{Value, json};

/// Returns one deterministic private v1 JSON summary. Exact integers are
/// strings; JSON null retains unavailable/unknown rather than inventing zero.
pub fn render_physical_stream_summary_json(analysis: &PhysicalStreamRecordingAnalysis) -> String {
    let summary = analysis.diagnostics();
    let counts = summary.counts;
    let disposition = match summary.disposition {
        PhysicalRecordingDisposition::Finalized {
            final_sequence,
            fact_count,
        } => json!({
            "kind": "finalized", "finalSequence": final_sequence.map(|v| v.to_string()),
            "factCount": fact_count.to_string(),
        }),
        PhysicalRecordingDisposition::RecoverableUncleanPrefix {
            verified_through,
            fact_count,
        } => json!({
            "kind": "recoverableUncleanPrefix", "verifiedThrough": verified_through.map(|v| v.to_string()),
            "factCount": fact_count.to_string(),
        }),
    };
    // Concern count is capped inward at 16. Resolve metadata from the referenced
    // original fact, never from a nearby capability or an invented device clock.
    let concerns: Vec<_> = summary
        .concerns
        .iter()
        .map(|concern| {
            let event = analysis
                .facts()
                .iter()
                .find(|fact| fact.append_sequence() == concern.raw_fact)
                .map(|fact| fact.event());
            json!({
                "rawFact": concern.raw_fact.value().to_string(),
                "detail": concern_json(concern.kind),
                "gatewayMetadata": event.and_then(|v| v.gateway_metadata()).map(metadata_json),
                "hostMetadata": event.and_then(|v| v.host_metadata()).map(host_metadata_json),
            })
        })
        .collect();
    let document = json!({
        "schema": "cansim.physical-stream-diagnostic-summary",
        "version": 1,
        "mode": "offlineReadOnly",
        "recordingId": summary.recording_id.value().to_string(),
        "source": {
            "kind": match summary.source {
                PhysicalHistorySource::FakeGatewayTest { .. } => "fakeGatewayTest",
                PhysicalHistorySource::LiveEsp32Gateway { .. } => "liveEsp32Gateway",
            },
            "adapter": summary.source.adapter().value().to_string(),
            "channel": summary.source.channel().value().to_string(),
        },
        "disposition": disposition,
        "sourceHistoryExhausted": summary.source_history_exhausted,
        "counts": {
            "facts": counts.facts.to_string(),
            "capabilityReports": counts.capability_reports.to_string(),
            "canFrames": counts.can_frames.to_string(),
            "classicDataFrames": counts.classic_data_frames.to_string(),
            "classicRemoteFrames": counts.classic_remote_frames.to_string(),
            "canFdFrames": counts.can_fd_frames.to_string(),
            "txAccepted": counts.tx_accepted.to_string(),
            "txTerminal": counts.tx_terminal.to_string(),
        },
        "totalConcerns": summary.total_concerns.to_string(),
        "omittedConcerns": summary.omitted_concerns.to_string(),
        "concerns": concerns,
        "lastHistoricalCapability": summary.latest_capability.map(capability_json),
        "continuousTailCapability": summary.tail_capability.map(capability_json),
        "historicalFixtureStatus": analysis.current_values().map(|values| json!({
            "definition": "motor-target-v1", "meaning": "simulatedPlantTicksNotMeasuredShaftPosition",
            "rawFact": analysis.samples().last().map(|sample| sample.raw_event().value().to_string()),
            "actualTicks": values.actual_position_ticks().to_string(),
            "targetTicks": values.target_position_ticks().to_string(),
        })),
        "limitations": {
            "serialOpened": false, "transmitAuthorityGranted": false,
            "liveReadinessAssessed": false, "completeBusCaptureProven": false,
            "fullAuthorityAuditAvailable": summary.authority_audit_available(),
            "firmwareBuildIdentity": summary.firmware_build_identity(),
            "rawPayloadsIncluded": false, "originalUartBytesIncluded": false,
        },
    });
    // A Value containing strings, integers and booleans has no custom failing
    // serializer or non-finite float. I/O failure remains the stdout caller's.
    serde_json::to_string_pretty(&document).expect("JSON values serialize")
}

fn scope_json(scope: PhysicalEventScope) -> Value {
    json!({ "adapter": scope.adapter().value().to_string(), "channel": scope.channel().value().to_string(),
        "boot": scope.boot().value().to_string(), "configuration": scope.configuration().value().to_string() })
}
fn metadata_json(metadata: PhysicalEventMetadata) -> Value {
    json!({ "scope": scope_json(metadata.scope()),
        "streamSequence": metadata.stream_sequence().value().to_string(),
        "deviceTimeUs": metadata.device_timestamp().time().value().to_string(),
        "timestampProvenance": format!("{:?}", metadata.device_timestamp().provenance()),
        "hostReceivedAtUs": metadata.host_received_at().value().to_string() })
}
fn host_metadata_json(metadata: HostEventMetadata) -> Value {
    json!({ "lastKnownScope": metadata.last_known_scope().map(scope_json),
        "observedAtUs": metadata.host_observed_at().value().to_string() })
}
fn capability_json(capability: PhysicalCapabilityEvidence) -> Value {
    json!({ "rawFact": capability.raw_fact.value().to_string(), "metadata": metadata_json(capability.report.metadata()),
        "nominalBitrateBps": capability.report.nominal_bitrate().to_string(),
        "supportsClassicCan": capability.report.supports_classic_can(),
        "supportsCanFd": capability.report.supports_can_fd() })
}
fn quantity_json(quantity: PhysicalDataLossQuantity) -> Value {
    match quantity {
        PhysicalDataLossQuantity::Exact(count) => {
            json!({ "kind": "exact", "count": count.to_string(), "unit": "eventStreamFacts" })
        }
        PhysicalDataLossQuantity::Unknown => {
            json!({ "kind": "unknown", "count": null, "unit": "eventStreamFacts" })
        }
    }
}
fn outcome_json(outcome: PhysicalTxTerminalOutcome) -> Value {
    match outcome {
        PhysicalTxTerminalOutcome::ControllerReportedSuccess => {
            json!({ "kind": "controllerReportedSuccess" })
        }
        PhysicalTxTerminalOutcome::ControllerReportedFailure(reason) => {
            json!({ "kind": "controllerReportedFailure", "reason": format!("{reason:?}") })
        }
        PhysicalTxTerminalOutcome::Unknown => json!({ "kind": "unknown" }),
    }
}
fn concern_json(concern: PhysicalDiagnosticConcernKind) -> Value {
    use PhysicalDiagnosticConcernKind as Kind;
    match concern {
        Kind::GatewayDataLoss { quantity, reason } => {
            json!({ "kind": "gatewayDataLoss", "quantity": quantity_json(quantity), "reason": format!("{reason:?}") })
        }
        Kind::HostDataLoss { quantity, reason } => {
            json!({ "kind": "hostDataLoss", "quantity": quantity_json(quantity), "reason": format!("{reason:?}") })
        }
        Kind::GatewayProtocolFault { kind } => {
            json!({ "kind": "gatewayProtocolFault", "reason": format!("{kind:?}") })
        }
        Kind::HostProtocolFault { kind } => {
            json!({ "kind": "hostProtocolFault", "reason": format!("{kind:?}") })
        }
        Kind::GatewayDisconnected => json!({ "kind": "gatewayDisconnected" }),
        Kind::UnknownTx { tx_id } => {
            json!({ "kind": "unknownTx", "txId": tx_id.value().to_string() })
        }
        Kind::TxNotSuccessful { tx_id, outcome } => {
            json!({ "kind": "txNotSuccessful", "txId": tx_id.value().to_string(), "outcome": outcome_json(outcome) })
        }
        Kind::ControllerState { state } => {
            json!({ "kind": "controllerState", "state": format!("{state:?}") })
        }
        Kind::GatewayHealth { state } => {
            json!({ "kind": "gatewayHealth", "state": format!("{state:?}") })
        }
        Kind::ScopeChanged { previous, observed } => {
            json!({ "kind": "scopeChanged", "previous": scope_json(previous), "observed": scope_json(observed) })
        }
    }
}

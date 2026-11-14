use cansim_application::{
    ArxmlMatrix, ArxmlSelectionInfo, ArxmlTraceProjection, FrameDecodeOutcome,
    LocalRecordingAnalysisPage, MotorWorkspacePhase, MotorWorkspaceStatus, ProjectProbeDelivery,
    ProjectProbeObservation, VirtualAutomationSnapshot, VirtualRecordingSnapshot,
    VirtualWorkspaceJobSnapshot,
};
use cansim_core::{
    CanCapturePoint, CanFrame, CanFrameForm, CanJournalPayload, CanObservationProvenance,
    CanTransmitOrigin, CanTxRejectReason, RecordedCanJournalFact, RecordingWriteFailure,
};
use serde_json::{Value, json};

pub(crate) fn arxml_matrix(value: &ArxmlMatrix) -> Value {
    json!({"profile":value.profile,"source_digest":value.source_digest,
        "channel":{"name":value.channel.name,"path":value.channel.path,
            "messages":value.channel.messages.iter().map(|message|json!({
                "name":message.name,"identifier":message.identifier,"payload_length":message.payload_length,"frame_form":message.frame_form,
                "signals":message.signals.iter().map(|signal|json!({
                    "name":signal.name,"start_bit":signal.start_bit,"bit_length":signal.bit_length,
                    "encoding":signal.encoding,"raw_minimum":signal.raw_minimum,"raw_maximum":signal.raw_maximum,
                    "named_values":signal.named_values.iter().map(|value|json!({"raw_value":value.raw_value,"label":value.label})).collect::<Vec<_>>(),
                    "conversion":signal.conversion.as_ref().map(|c|json!({"offset_numerator":c.offset_numerator.to_string(),"factor_numerator":c.factor_numerator.to_string(),"denominator":c.denominator.to_string(),"unit":c.unit}))
                })).collect::<Vec<_>>()
            })).collect::<Vec<_>>()
        }
    })
}

pub(crate) fn arxml_selection(info: &ArxmlSelectionInfo) -> Value {
    json!({"selection_revision":info.revision.to_string(),"digest":info.digest,"channel_path":info.channel_path,
        "binding":"Selected ARXML channel interpreted on this fixed virtual motor bus; not independently observed channel identity."})
}

pub(crate) fn arxml_trace(value: &ArxmlTraceProjection) -> Value {
    let names: Vec<_> = value
        .rows
        .iter()
        .filter_map(|row| match &row.decode {
            FrameDecodeOutcome::Decoded(message) => Some(message.samples()),
            _ => None,
        })
        .flatten()
        .map(|sample| sample.signal_name())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    // Labels are catalogued once because a retained observation window can
    // contain the same named value hundreds of times. The indices are local to
    // this projection and do not identify signals across source revisions.
    let labels: Vec<_> = value
        .rows
        .iter()
        .filter_map(|row| match &row.decode {
            FrameDecodeOutcome::Decoded(message) => Some(message.samples()),
            _ => None,
        })
        .flatten()
        .filter_map(|sample| sample.enum_label())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    // Units are bounded imported definition text; catalogue them once so a
    // recurring signal does not repeat its potentially escaped unit per row.
    let units: Vec<_> = value
        .rows
        .iter()
        .filter_map(|row| match &row.decode {
            FrameDecodeOutcome::Decoded(message) => Some(message.samples()),
            _ => None,
        })
        .flatten()
        .filter_map(|sample| sample.physical_value().and_then(|physical| physical.unit()))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    json!({"api_version":1,"instance_id":value.instance_id,"session_token":format!("{}:{}", value.instance_id,value.session_token),
        "session_revision":value.session_revision.to_string(),"selection_revision":value.selection_revision.to_string(),
        "definition_digest":value.definition_digest,"channel_path":value.channel_path,
        "virtual_time_ns":value.virtual_time_ns.to_string(),"omitted_observations":value.omitted_observations.to_string(),
        "binding":"Selected ARXML channel interpreted on the fixed virtual motor bus; not an observed channel identity.","signal_names":names,"label_catalog":labels,"unit_catalog":units,
        "rows":value.rows.iter().map(|row| {
            let decode = match &row.decode {
                FrameDecodeOutcome::NoMatchingMessage => json!({"kind":"no_match"}),
                FrameDecodeOutcome::Rejected {message_name,reason} => json!({"kind":"rejected","message_name":message_name,"reason":format!("{reason:?}")}),
                FrameDecodeOutcome::Decoded(message) => json!({"kind":"decoded","message_name":message.message_name(),"samples":message.samples().iter().map(|sample| {
                    let mut output = json!({"signal_index":names.binary_search(&sample.signal_name()).expect("catalog contains every sample"),"raw_value":sample.raw_value().to_string()});
                    if let Some(label) = sample.enum_label() {
                        output["label_index"] = json!(labels.binary_search(&label).expect("catalog contains every label"));
                    }
                    if let Some(physical) = sample.physical_value() {
                        let unit_index = physical.unit().map(|unit| units.binary_search(&unit).expect("catalog contains every unit"));
                        output["physical_value"] = json!({"numerator":physical.numerator().to_string(),"denominator":physical.denominator().to_string(),"display":physical.display(),"unit_index":unit_index});
                    }
                    output
                }).collect::<Vec<_>>()})
            };
            let observed = &row.source.observation;
            json!({"sequence":row.source.sequence.to_string(),"at_ns":row.source.at_ns.to_string(),
                "endpoint":observed.endpoint().value().to_string(),"frame":frame(observed.frame()),
                "capture_point":match observed.capture_point(){CanCapturePoint::VirtualBusMonitor=>"virtual_bus_monitor",CanCapturePoint::AdapterBusCapture=>"adapter_bus_capture",CanCapturePoint::AdapterLocalTxEcho=>"adapter_local_tx_echo"},
                "provenance":match observed.provenance(){CanObservationProvenance::VirtualActor(actor)=>json!({"kind":"virtual_actor","id":actor.value().to_string()}),CanObservationProvenance::Adapter(adapter)=>json!({"kind":"adapter","id":adapter.value().to_string()})},
                "caused_by_tx":observed.caused_by_tx().map(|id|id.value().to_string()),"decode":decode})
        }).collect::<Vec<_>>()})
}

fn status(s: &MotorWorkspaceStatus) -> Value {
    json!({"raw_sequence":s.raw_sequence.to_string(),"at_ns":s.at_ns.to_string(),"target_ticks":s.target_ticks,"actual_ticks":s.actual_ticks,"enabled":s.enabled,"moving":s.moving,"rolling_counter":s.rolling_counter})
}

pub(crate) fn snapshot(instance: &str, snapshot: VirtualAutomationSnapshot) -> Value {
    let recording_available = snapshot.recording_available;
    let current_recording = snapshot
        .recording
        .as_ref()
        .map(|value| recording(instance, value));
    let current_job = snapshot.job.as_ref().map(|value| job(instance, value));
    let s = snapshot.state;
    let phase = match s.phase {
        MotorWorkspacePhase::Ready => "ready",
        MotorWorkspacePhase::Running => "running",
        MotorWorkspacePhase::Stopped => "stopped",
        MotorWorkspacePhase::Completed => "completed",
        MotorWorkspacePhase::Faulted => "faulted",
    };
    let mut value = json!({
        "api_version":1,"mode":"virtual","profile":"motor-target-v1",
        "instance_id":snapshot.instance_id,"revision":snapshot.revision.to_string(),"has_workspace":true,
        "session_token":format!("{instance}:{}", snapshot.token),"name":s.name,"phase":phase,
        "clock":"session_virtual_nanoseconds","virtual_time_ns":s.virtual_time_ns.to_string(),
        "status_period_ms":s.status_period_ms,"cyclic_period_ms":s.cyclic_command.map(|c| c.period_ms),
        "actions":s.actions.iter().map(|a| json!({"id":a.id,"target_ticks":a.target_ticks})).collect::<Vec<_>>(),
        "requested_target_ticks":s.requested_target_ticks,"latest_status":s.latest_status.as_ref().map(status),
        "status_samples":s.status_samples.iter().map(status).collect::<Vec<_>>(),
        "transmitted_commands":s.transmitted_commands.to_string(),"admitted_inputs":s.admitted_commands,
        "total_observations":s.total_observations.to_string(),"omitted_observations":s.omitted_observations.to_string(),
        "observations":s.observations.iter().map(|raw| {
            let frame = raw.observation.frame();
            json!({"sequence":raw.sequence.to_string(),"at_ns":raw.at_ns.to_string(),
                "endpoint":raw.observation.endpoint().value().to_string(),
                "capture_point":"virtual_bus_monitor","identifier":frame.identifier().raw(),
                "extended":frame.identifier().is_extended(),"frame_form":match frame.form() {
                    CanFrameForm::ClassicData => "classic_data",
                    CanFrameForm::ClassicRemote => "classic_remote",
                    CanFrameForm::FdData => "fd_data",
                },
                "data":frame.payload().unwrap_or_default()})
        }).collect::<Vec<_>>(),
        "operation_receipts":snapshot.operations.iter().map(|r| json!({"sequence":r.sequence.to_string(),"operation":r.operation,"succeeded":r.succeeded,"at_ns":r.at_ns.to_string()})).collect::<Vec<_>>(),
        "total_operations":snapshot.total_operations.to_string(),"omitted_operations":snapshot.omitted_operations.to_string(),
        "fault":s.fault,"recording":"unavailable; in-memory history only",
        "limits":{"raw_window":64,"operation_receipts":64,"duration_ms":60000,"input_actions":256},
        "evidence":"Original virtual observations; display omission is not bus loss. Latest status may reference an evicted row. Model position is not measured hardware. No durable recording/audit."
    });
    if let Some(panel) = s.panel {
        let inputs: Vec<_> = panel.widgets.iter().filter_map(|widget| {
            if let cansim_application::MotorWorkspaceWidget::TargetInput { label, input_id, minimum, maximum, step, initial }=widget {
                Some(json!({"id":input_id,"label":label,"source":"motor.requested_target_ticks","unit":"ticks","minimum":minimum,"maximum":maximum,"step":step,"initial":initial}))
            } else {None}
        }).collect();
        if !inputs.is_empty() {
            value["inputs"] = json!(inputs);
        }
    }
    // Legacy synchronous projections retain their exact previous shape.
    if recording_available || current_job.is_some() || current_recording.is_some() {
        value["recording_available"] = json!(recording_available);
        value["job"] = json!(current_job);
        value["recording"] = json!(current_recording);
        value["evidence"] = json!(
            "Original settled virtual observations; a running job is not completion. Recording write progress, clean finalization and decoded historical values are distinct. Latest live status may reference an evicted raw row; no hardware effect or universal durability guarantee."
        );
    }
    value
}

pub(crate) fn recording(instance: &str, value: &VirtualRecordingSnapshot) -> Value {
    json!({"id":value.id,"session_token":format!("{instance}:{}",value.session_token),"profile":value.profile,"state":value.state,"completed_fact_writes":value.completed_fact_writes.to_string(),"finalized_fact_count":value.finalized_fact_count.map(|count|count.to_string()),"failure":value.failure})
}
pub(crate) fn job(instance: &str, value: &VirtualWorkspaceJobSnapshot) -> Value {
    // Every page returned by this facade has already passed the explicit
    // motor-target profile check, including pages opened from the catalog.
    let profile = value.page.as_ref().map(|_| "motor-target-v1");
    json!({"id":value.id,"kind":value.kind,"state":value.state,"stage":value.stage,"completed_fact_writes":value.completed_fact_writes.to_string(),"error":value.error,"recording":value.recording.as_ref().map(|value|recording(instance,value)),"inspection_id":value.inspection_id,"page":value.page.as_ref().map(|page|recording_page(page,profile)),"catalog":value.catalog.as_ref().map(|entries|entries.iter().map(|entry|json!({"id":entry.id,"label":entry.label})).collect::<Vec<_>>())})
}
fn recording_page(page: &LocalRecordingAnalysisPage, profile: Option<&str>) -> Value {
    use cansim_recording_local::LocalRecordingDisposition;
    let disposition = match page.disposition() {
        LocalRecordingDisposition::Finalized {
            final_sequence,
            fact_count,
        } => {
            json!({"kind":"finalized","final_sequence":final_sequence.to_string(),"fact_count":fact_count.to_string()})
        }
        LocalRecordingDisposition::RecoverableUncleanPrefix {
            verified_through,
            fact_count,
        } => {
            json!({"kind":"unclean_verified_prefix","verified_through":verified_through.map(|value|value.to_string()),"fact_count":fact_count.to_string()})
        }
    };
    let facts = page.facts().iter().map(fact).collect::<Vec<_>>();
    let samples = page
        .facts()
        .iter()
        .filter_map(|fact| decoded_status(fact, profile))
        .collect::<Vec<_>>();
    json!({"source_recording_id":page.recording_id().value().to_string(),"profile":profile,"clock":"session_virtual_nanoseconds","disposition":disposition,"facts":facts,"has_more":page.has_more(),"next_sequence":if page.has_more(){page.facts().last().and_then(|fact|fact.sequence().value().checked_add(1)).map(|value|value.to_string())}else{None},"status_samples":samples,"evidence":"Immutable original typed facts. source_recording_id is the persisted journal identity, not the opaque catalog handle. Decoded status exists only for the explicit persisted motor-target-v1 profile and strict frame codec, linked to its raw sequence/time. A verified prefix is not clean finalization or measured hardware."})
}
fn decoded_status(fact: &RecordedCanJournalFact, profile: Option<&str>) -> Option<Value> {
    if profile != Some("motor-target-v1") {
        return None;
    }
    let sample = cansim_application::recording_motor_status(
        fact,
        cansim_recording_local::VirtualCaptureProfile::MotorTargetV1,
    )?;
    Some(status(&sample))
}
pub(crate) fn frame(value: &CanFrame) -> Value {
    frame_with_form_field(value, "frame_form")
}

// Project probes use "form"; recording and ARXML clients use "frame_form".
fn frame_with_form_field(value: &CanFrame, form_field: &str) -> Value {
    let flags = value.fd_flags().map(|flags| {
        let indicator = match flags.error_state_indicator() {
            cansim_core::ErrorStateIndicator::ErrorActive => "error_active",
            cansim_core::ErrorStateIndicator::ErrorPassive => "error_passive",
        };
        json!({"bit_rate_switch":flags.bit_rate_switch(), "error_state_indicator":indicator})
    });
    json!({
        "identifier": value.identifier().raw(), "extended": value.identifier().is_extended(),
        (form_field): form(value.form()), "dlc": value.data_length_code(),
        "data": value.payload(), "fd_flags": flags
    })
}

pub(crate) fn probe_observations(observations: &[ProjectProbeObservation]) -> Vec<Value> {
    observations
        .iter()
        .map(|row| {
            json!({
                "sequence": row.sequence.to_string(), "at_ns": row.at_ns.to_string(),
                "network_id": row.network_id, "source_participant": row.source_participant,
                "source_port": row.source_port, "frame": frame_with_form_field(&row.frame, "form")
            })
        })
        .collect()
}

pub(crate) fn probe_deliveries(deliveries: &[ProjectProbeDelivery]) -> Vec<Value> {
    deliveries
        .iter()
        .map(|port| {
            json!({
                "network_id": port.network_id, "participant_id": port.participant_id,
                "port_id": port.port_id, "received_frames": port.received_frames
            })
        })
        .collect()
}

pub(crate) fn form(value: CanFrameForm) -> &'static str {
    match value {
        CanFrameForm::ClassicData => "classic_data",
        CanFrameForm::ClassicRemote => "classic_remote",
        CanFrameForm::FdData => "fd_data",
    }
}
fn fact(value: &RecordedCanJournalFact) -> Value {
    let mut result = json!({"sequence":value.sequence().value().to_string(),"at_ns":value.at().as_nanos().to_string()});
    let (kind, payload) = match value.payload() {
        CanJournalPayload::RecordingStarted(value) => (
            "recording_started",
            json!({"recording_id":value.recording_id().value().to_string()}),
        ),
        CanJournalPayload::RecordingBackpressureChanged(value) => (
            "recording_backpressure_changed",
            json!({"recording_id":value.recording_id().value().to_string(),"backpressured":value.is_backpressured()}),
        ),
        CanJournalPayload::RecordingWriteFailed(value) => (
            "recording_write_failed",
            json!({"recording_id":value.recording_id().value().to_string(),"failure":match value.failure(){RecordingWriteFailure::SinkRejected=>"sink_rejected",RecordingWriteFailure::SinkIndeterminate=>"sink_indeterminate"}}),
        ),
        CanJournalPayload::RecordingPersistenceGap(value) => (
            "recording_persistence_gap",
            json!({"recording_id":value.recording_id().value().to_string(),"first_missing":value.first_missing().value().to_string(),"last_missing":value.last_missing().value().to_string()}),
        ),
        CanJournalPayload::TransmitIntent(value) => (
            "transmit_intent",
            json!({"tx_id":value.tx_id().value().to_string(),"endpoint":value.endpoint().value().to_string(),"origin":match value.origin(){CanTransmitOrigin::LocalApplication=>json!({"kind":"local_application"}),CanTransmitOrigin::VirtualActor(actor)=>json!({"kind":"virtual_actor","id":actor.value().to_string()})},"frame":frame(value.frame())}),
        ),
        CanJournalPayload::TransmitAccepted(value) => (
            "transmit_accepted",
            json!({"tx_id":value.tx_id().value().to_string(),"endpoint":value.endpoint().value().to_string()}),
        ),
        CanJournalPayload::TransmitRejected(value) => (
            "transmit_rejected",
            json!({"tx_id":value.tx_id().value().to_string(),"endpoint":value.endpoint().value().to_string(),"reason":match value.reason(){CanTxRejectReason::UnknownEndpoint=>json!({"kind":"unknown_endpoint"}),CanTxRejectReason::EndpointUnavailable=>json!({"kind":"endpoint_unavailable"}),CanTxRejectReason::UnsupportedFrameForm{form:rejected}=>json!({"kind":"unsupported_frame_form","form":form(rejected)})}}),
        ),
        CanJournalPayload::TransmitCompleted(value) => (
            "transmit_completed",
            json!({"tx_id":value.tx_id().value().to_string(),"endpoint":value.endpoint().value().to_string(),"evidence":"virtual_bus_delivered"}),
        ),
        CanJournalPayload::FrameObserved(value) => (
            "frame_observed",
            json!({"endpoint":value.endpoint().value().to_string(),"frame":frame(value.frame()),"capture_point":match value.capture_point(){CanCapturePoint::VirtualBusMonitor=>"virtual_bus_monitor",CanCapturePoint::AdapterBusCapture=>"adapter_bus_capture",CanCapturePoint::AdapterLocalTxEcho=>"adapter_local_tx_echo"},"provenance":match value.provenance(){CanObservationProvenance::VirtualActor(actor)=>json!({"kind":"virtual_actor","id":actor.value().to_string()}),CanObservationProvenance::Adapter(adapter)=>json!({"kind":"adapter","id":adapter.value().to_string()})},"caused_by_tx":value.caused_by_tx().map(|tx|tx.value().to_string())}),
        ),
    };
    result["kind"] = json!(kind);
    result["payload"] = payload;
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_core::{
        CanEndpointId, CanFrameObserved, CanIdentifier, JournalSequence, VirtualActorId,
        VirtualInstant,
    };
    fn observed(identifier: CanIdentifier) -> RecordedCanJournalFact {
        RecordedCanJournalFact::from_validated_storage(
            JournalSequence::from_recorded(23).unwrap(),
            VirtualInstant::from_nanos(100_000_000),
            CanJournalPayload::FrameObserved(CanFrameObserved::new(
                CanEndpointId::new(1),
                CanFrame::classic_data(identifier, &[8, 0, 88, 2, 3, 0, 100, 0]).unwrap(),
                CanCapturePoint::VirtualBusMonitor,
                CanObservationProvenance::VirtualActor(VirtualActorId::new(2)),
                None,
            )),
        )
    }
    #[test]
    fn historical_decoder_requires_persisted_profile_and_exact_frame_identity() {
        let original = observed(CanIdentifier::standard(0x101).unwrap());
        let decoded = decoded_status(&original, Some("motor-target-v1")).unwrap();
        assert_eq!(decoded["raw_sequence"], "23");
        assert_eq!(decoded["at_ns"], "100000000");
        assert_eq!(decoded["target_ticks"], 600);
        assert!(decoded_status(&original, None).is_none());
        assert!(decoded_status(&original, Some("motor-v1")).is_none());
        let near_miss = observed(CanIdentifier::extended(0x101).unwrap());
        assert!(decoded_status(&near_miss, Some("motor-target-v1")).is_none());
        assert_eq!(
            fact(&near_miss)["payload"]["frame"]["extended"],
            true,
            "unmatched frames remain original raw evidence"
        );
    }
}

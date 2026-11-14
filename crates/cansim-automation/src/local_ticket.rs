//! Shared JSON projection; verdicts and timing are owned by the application.
use cansim_application::{LocalTicketReport, TicketCase, TicketModel, TicketVerdict};
use serde_json::{Value, json};

pub fn local_ticket_report_json(report: &LocalTicketReport) -> Value {
    let model = match report.model {
        TicketModel::Faulty => "faulty",
        TicketModel::Corrected => "corrected",
    };
    let case = match report.case {
        TicketCase::Missing => "missing",
        TicketCase::AtDeadline => "at_deadline",
        TicketCase::WrongBus => "wrong_bus",
        TicketCase::ExtendedId => "extended_id",
        TicketCase::WrongForm => "wrong_form",
        TicketCase::WrongLength => "wrong_length",
        TicketCase::EvidenceGap => "evidence_gap",
    };
    json!({"api_version":1,"ticket_id":"LOCAL-001","scenario_version":1,"model_version":1,
        "ownership":"isolated_virtual_ticket","model":model,"case":case,
        "clock":"session_virtual_nanoseconds","end_ns":"700000000","required_timeout_ns":"300000000",
        "model_timeout_ns":if report.model == TicketModel::Faulty {"400000000"} else {"300000000"},
        "verdict":match report.verdict { TicketVerdict::Pass => "pass", TicketVerdict::Fail => "fail", TicketVerdict::Inconclusive => "inconclusive" },
        "symptom":match report.verdict { TicketVerdict::Pass => "not_observed", TicketVerdict::Fail => "reproduced", TicketVerdict::Inconclusive => "unknown" },
        "implementation":{"kind":"source_profile_sha256","digest":report.implementation_digest,"package_version":env!("CARGO_PKG_VERSION"),"executable_hash":Value::Null},
        "definition_digest":report.definition_digest,"channel_path":report.channel_path,
        "network_id":"VirtualCAN","endpoint":"1","evidence_complete":report.evidence_complete,
        "recording":"in_memory_report_only",
        "fault":{"layer":"receiver","kind":"suppress_delivery","from_ns":"300000000","through_ns":"700000000",
            "exception_at_ns":if matches!(report.case, TicketCase::Missing | TicketCase::EvidenceGap) {None} else {Some("500000000")}},
        "evidence_gap":if report.evidence_complete {Value::Null} else {json!({"from_ns":"400000000","through_ns":"600000000","omitted_frames":3,"omitted_evaluations":4})},
        "frames":report.frames.iter().map(|f| json!({"sequence":f.sequence.to_string(),"at_ns":f.at_ns.to_string(),
            "endpoint":f.observation.endpoint().value().to_string(),"frame":crate::projection::frame(f.observation.frame()),
            "capture_point":"virtual_bus_monitor","source_actor":"1","caused_by_tx":f.observation.caused_by_tx().map(|id|id.value().to_string()),
            "delivered_to_receiver":f.delivered,"accepted_by_receiver":f.accepted,"decoded_model_position":f.decoded_value.map(|v|v.to_string())})).collect::<Vec<_>>(),
        "evaluations":report.evaluations.iter().map(|e|json!({"at_ns":e.at_ns.to_string(),"healthy":e.healthy,
            "expected_healthy":e.expected_healthy,"last_value":e.last_value.map(|v|v.to_string()),"last_sequence":e.last_sequence.map(|v|v.to_string())})).collect::<Vec<_>>()})
}

//! Read-only, page-local presentation of an already closed owned recording.
use cansim_application::*;
use cansim_physical::{
    gateway_capture_admission_v2::CaptureAdmissionKindV2,
    gateway_evidence_payload_v2::EvidenceBodyV2,
};
use serde::Serialize;
use std::{path::Path, sync::Arc};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NativeMotorSample {
    pub(crate) raw_sequence: String,
    segment: String,
    device_time_us: String,
    pub(crate) actual_position_ticks: u16,
    target_position_ticks: u16,
}
pub(crate) fn motor_sample(s: SessionV2MotorSample) -> NativeMotorSample {
    NativeMotorSample {
        raw_sequence: s.raw_record_index.to_string(),
        segment: s.segment,
        device_time_us: s.device_time_us.to_string(),
        actual_position_ticks: s.actual_position_ticks,
        target_position_ticks: s.target_position_ticks,
    }
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NativeFrame {
    pub(crate) record_index: String,
    identifier: String,
    extended: bool,
    frame_form: String,
    payload: Option<Vec<u8>>,
    device_time_us: String,
}
pub(crate) fn frame(record: &RxSessionV2Record, index: u64) -> Option<NativeFrame> {
    if let RxSessionV2Record::Admission(a) = record
        && let CaptureAdmissionKindV2::Evidence {
            value,
            concern: None,
        } = &a.classification
        && let EvidenceBodyV2::Frame { frame, .. } = &value.body
    {
        return Some(NativeFrame {
            record_index: index.to_string(),
            identifier: format!("0x{:03x}", frame.identifier().raw()),
            extended: frame.identifier().is_extended(),
            frame_form: format!("{:?}", frame.form()),
            payload: frame.payload().map(<[u8]>::to_vec),
            device_time_us: value.metadata.device_time_us.to_string(),
        });
    }
    None
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NativeSavedRecord {
    record_index: String,
    host_time_us: String,
    kind: &'static str,
    frame: Option<NativeFrame>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SavedSummary {
    state: String,
    stop_confirmed: bool,
    frames: String,
    first_fault: Option<String>,
    omitted_records: String,
    omitted_bytes: String,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NativeSavedRecordingPage {
    attempt_id: String,
    start_record: String,
    verified_records: String,
    next_record: Option<String>,
    recovery: String,
    origin: String,
    adapter: u32,
    channel: u8,
    summary: Option<SavedSummary>,
    records: Vec<NativeSavedRecord>,
    motor_samples: Vec<NativeMotorSample>,
}
pub(crate) fn read_page(
    id: &str,
    path: &Path,
    offset: &str,
) -> Result<NativeSavedRecordingPage, String> {
    // Offsets cross JS without floating-point conversion. Reject aliases and
    // caller-controlled limits; this is a finite scan, not an indexed query.
    if offset.is_empty()
        || offset.len() > 20
        || !offset.bytes().all(|b| b.is_ascii_digit())
        || (offset.len() > 1 && offset.starts_with('0'))
    {
        return Err("record offset must be a canonical unsigned decimal".into());
    }
    let first: u64 = offset.parse().map_err(|_| "record offset out of range")?;
    // Owned location only. Preserve old finite files; new captures use a growing
    // directory. Never follow a replaced top-level symlink or guess by suffix.
    let metadata = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    let (source, summary, recovery, verified, next, raw) = if metadata.is_dir() {
        let p = open_growing_rx_session_v2_page(path, first, 128).map_err(|e| e.to_string())?;
        (
            p.source,
            p.summary,
            format!("{:?}", p.recovery),
            p.verified_records,
            p.next_record,
            p.records,
        )
    } else if metadata.is_file() {
        let start = usize::try_from(first).map_err(|_| "record offset out of range")?;
        let p = open_rx_session_v2_archive_page(path, start, 128).map_err(|e| e.to_string())?;
        (
            p.source,
            p.summary,
            format!("{:?}", p.recovery),
            p.verified_records as u64,
            p.next_record.map(|n| n as u64),
            p.records,
        )
    } else {
        return Err("owned traffic recording must be a regular file or directory".into());
    };
    let shared: Vec<_> = raw.into_iter().map(Arc::new).collect();
    let samples = project_session_v2_motor_samples(first, &shared)?;
    let records = shared
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let (at, kind) = match r.as_ref() {
                RxSessionV2Record::Write { at, .. } => (*at, "Host write"),
                RxSessionV2Record::Read { at, .. } => (*at, "Host read"),
                RxSessionV2Record::Unadmitted { at, .. } => (*at, "Unadmitted packet"),
                RxSessionV2Record::Framing { at, .. } => (*at, "Framing observation"),
                RxSessionV2Record::Admission(a) => (
                    a.received_at,
                    match &a.classification {
                        CaptureAdmissionKindV2::Bootstrap { .. } => "Bootstrap",
                        CaptureAdmissionKindV2::Ready { .. } => "Ready",
                        CaptureAdmissionKindV2::Control(_) => "Capture control",
                        CaptureAdmissionKindV2::Evidence { concern: None, .. } => {
                            "Admitted evidence"
                        }
                        CaptureAdmissionKindV2::Evidence { .. } => "Evidence with concern",
                        CaptureAdmissionKindV2::TxEvidence { .. } => "Transmit evidence",
                        CaptureAdmissionKindV2::Stopped { .. } => "Capture Stop",
                        CaptureAdmissionKindV2::Fault(_) => "Admission fault",
                    },
                ),
            };
            let index = first + i as u64; // projection checked the same bounded range
            NativeSavedRecord {
                record_index: index.to_string(),
                host_time_us: at.value().to_string(),
                kind,
                frame: frame(r, index),
            }
        })
        .collect();
    Ok(NativeSavedRecordingPage {
        attempt_id: id.into(),
        start_record: first.to_string(),
        verified_records: verified.to_string(),
        next_record: next.map(|n| n.to_string()),
        recovery,
        origin: format!("{:?}", source.origin),
        adapter: source.adapter,
        channel: source.channel,
        summary: summary.map(|s| SavedSummary {
            state: format!("{:?}", s.state),
            stop_confirmed: s.stop_confirmed,
            frames: s.frames.to_string(),
            first_fault: s.first_fault,
            omitted_records: s.omitted_records.to_string(),
            omitted_bytes: s.omitted_bytes.to_string(),
        }),
        records,
        motor_samples: samples.into_iter().map(motor_sample).collect(),
    })
}

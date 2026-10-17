//! Bounded historical display projection, never source ownership or authority.

use crate::RxSessionV2Record;
use cansim_core::CanCapturePoint;
use cansim_physical::{
    gateway_capture_admission_v2::CaptureAdmissionKindV2,
    gateway_evidence_payload_v2::{EvidenceBodyV2, EvidenceHealthV2, EvidencePayloadV2},
    gateway_tx_payload_v2::TxScopeV2,
};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionV2MotorSample {
    pub raw_record_index: u64,
    pub device_time_us: u64,
    pub segment: String,
    pub actual_position_ticks: u16,
    pub target_position_ticks: u16,
}
/// Only observations in this bounded supplied page; not live freshness, a
/// whole-run index or continuity before/after the page. Raw records stay intact.
pub fn project_session_v2_motor_samples(
    first_record: u64,
    records: &[Arc<RxSessionV2Record>],
) -> Result<Vec<SessionV2MotorSample>, String> {
    if records.len() > 128 || first_record.checked_add(records.len() as u64).is_none() {
        return Err("motor display page exceeds 128 records or index horizon".into());
    }
    let mut samples = Vec::new();
    let mut boundary = None;
    let mut previous: Option<(TxScopeV2, u64)> = None;
    for (offset, record) in records.iter().enumerate() {
        let index = first_record + offset as u64;
        let a = match record.as_ref() {
            RxSessionV2Record::Admission(a) => a,
            RxSessionV2Record::Framing { .. } | RxSessionV2Record::Unadmitted { .. } => {
                boundary = Some(index);
                continue;
            }
            _ => continue,
        };
        let value = match &a.classification {
            CaptureAdmissionKindV2::Evidence {
                value,
                concern: None,
            } if EvidencePayloadV2::decode(&a.packet).as_ref() == Ok(value) => value,
            CaptureAdmissionKindV2::Evidence { .. }
            | CaptureAdmissionKindV2::Fault(_)
            | CaptureAdmissionKindV2::Stopped { .. }
            | CaptureAdmissionKindV2::Ready { .. }
            | CaptureAdmissionKindV2::Bootstrap {
                concern: Some(_), ..
            }
            | CaptureAdmissionKindV2::TxEvidence {
                concern: Some(_), ..
            } => {
                boundary = Some(index);
                continue;
            }
            _ => continue,
        };
        let scope = TxScopeV2 {
            identity: value.metadata.identity,
            configuration: value.metadata.configuration,
        };
        if previous.is_some_and(|(old, time)| old != scope || value.metadata.device_time_us < time)
        {
            boundary = Some(index);
        }
        previous = Some((scope, value.metadata.device_time_us));
        match &value.body {
            EvidenceBodyV2::Loss { .. }
            | EvidenceBodyV2::Controller(_)
            | EvidenceBodyV2::Health(EvidenceHealthV2::Degraded | EvidenceHealthV2::Faulted) => {
                boundary = Some(index);
            }
            EvidenceBodyV2::Frame {
                capture_point: CanCapturePoint::AdapterBusCapture,
                frame,
            } => {
                // Reuse the exact versioned fixture codec. Numeric ID alone
                // cannot admit extended/remote/FD or semantically wrong bytes.
                if let Ok(status) = cansim_motor_target_v1::decode_motor_status(frame) {
                    let nonce: String = scope
                        .identity
                        .nonce
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect();
                    samples.push(SessionV2MotorSample {
                        raw_record_index: index,
                        device_time_us: value.metadata.device_time_us,
                        segment: format!(
                            "{}:{}:{nonce}:{}:{boundary:?}",
                            scope.identity.boot, scope.identity.capture_epoch, scope.configuration
                        ),
                        actual_position_ticks: status.actual_position_ticks(),
                        target_position_ticks: status.target_position_ticks(),
                    });
                }
            }
            _ => (),
        }
    }
    Ok(samples)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RxSessionV2Record;
    use cansim_core::{CanCapturePoint, CanFrame, CanIdentifier, ClassicDlc};
    use cansim_physical::{
        HostReceiptTimeUs,
        gateway_capture_admission_v2::{
            CaptureAdmissionFaultV2, CaptureAdmissionKindV2, CaptureAdmissionRecordV2,
        },
        gateway_evidence_payload_v2::{EvidenceBodyV2, EvidenceMetadataV2, EvidencePayloadV2},
        gateway_session_payload_v2::CaptureIdentityV2,
    };
    use std::sync::Arc;
    fn record(frame: CanFrame, time: u64) -> Arc<RxSessionV2Record> {
        let value = EvidencePayloadV2 {
            metadata: EvidenceMetadataV2 {
                identity: CaptureIdentityV2 {
                    boot: 1,
                    capture_epoch: 2,
                    nonce: [3; 16],
                },
                configuration: 4,
                stream_sequence: 0,
                device_time_us: time,
            },
            body: EvidenceBodyV2::Frame {
                capture_point: CanCapturePoint::AdapterBusCapture,
                frame,
            },
        };
        let packet = value.to_packet().unwrap();
        Arc::new(RxSessionV2Record::Admission(CaptureAdmissionRecordV2 {
            packet,
            received_at: HostReceiptTimeUs::new(99),
            classification: CaptureAdmissionKindV2::Evidence {
                value,
                concern: None,
            },
        }))
    }
    fn status() -> CanFrame {
        CanFrame::classic_data(
            CanIdentifier::standard(0x101).unwrap(),
            &[10, 0, 0xd5, 2, 3, 0, 100, 0],
        )
        .unwrap()
    }
    fn evidence(
        original: &Arc<RxSessionV2Record>,
        update: impl FnOnce(&mut EvidencePayloadV2),
    ) -> Arc<RxSessionV2Record> {
        let mut changed = original.as_ref().clone();
        if let RxSessionV2Record::Admission(a) = &mut changed
            && let CaptureAdmissionKindV2::Evidence { value, .. } = &mut a.classification
        {
            update(value);
            a.packet = value.to_packet().unwrap();
        }
        Arc::new(changed)
    }
    #[test]
    fn exact_motor_codec_and_original_anchor_are_required() {
        let good = record(status(), 9_007_199_254_741_001);
        let samples = project_session_v2_motor_samples(40, std::slice::from_ref(&good)).unwrap();
        assert_eq!(samples[0].raw_record_index, 40);
        assert_eq!(samples[0].actual_position_ticks, 10);
        assert_eq!(samples[0].target_position_ticks, 725);
        assert_eq!(samples[0].device_time_us, 9_007_199_254_741_001);
        let payload = status().payload().unwrap().to_vec();
        for frame in [
            CanFrame::classic_data(CanIdentifier::extended(0x101).unwrap(), &payload).unwrap(),
            CanFrame::classic_remote(
                CanIdentifier::standard(0x101).unwrap(),
                ClassicDlc::new(8).unwrap(),
            ),
            CanFrame::classic_data(CanIdentifier::standard(0x101).unwrap(), &[1, 2]).unwrap(),
            // Correct identity/length, but reserved status flags are invalid.
            CanFrame::classic_data(
                CanIdentifier::standard(0x101).unwrap(),
                &[10, 0, 0xd5, 2, 0xff, 0, 100, 0],
            )
            .unwrap(),
        ] {
            assert!(
                project_session_v2_motor_samples(0, &[record(frame, 100)])
                    .unwrap()
                    .is_empty()
            );
        }
        let mut changed = good.as_ref().clone();
        if let RxSessionV2Record::Admission(a) = &mut changed
            && let CaptureAdmissionKindV2::Evidence { value, .. } = &mut a.classification
            && let EvidenceBodyV2::Frame { capture_point, .. } = &mut value.body
        {
            *capture_point = CanCapturePoint::AdapterLocalTxEcho;
            a.packet = value.to_packet().unwrap();
        }
        assert!(
            project_session_v2_motor_samples(0, &[Arc::new(changed)])
                .unwrap()
                .is_empty()
        );
        let mut mismatched = good.as_ref().clone();
        if let RxSessionV2Record::Admission(a) = &mut mismatched
            && let CaptureAdmissionKindV2::Evidence { value, .. } = &mut a.classification
        {
            value.metadata.device_time_us += 1;
        }
        assert!(
            project_session_v2_motor_samples(0, &[Arc::new(mismatched)])
                .unwrap()
                .is_empty(),
            "classification cannot replace its raw packet"
        );
    }
    #[test]
    fn admission_and_source_boundaries_cannot_gain_connectors() {
        use cansim_physical::gateway_evidence_payload_v2::{
            EvidenceLossQuantityV2, EvidenceLossReasonV2,
        };
        let first = record(status(), 100);
        let mut concerned = first.as_ref().clone();
        if let RxSessionV2Record::Admission(a) = &mut concerned
            && let CaptureAdmissionKindV2::Evidence { concern, .. } = &mut a.classification
        {
            *concern = Some(CaptureAdmissionFaultV2::ForeignScope);
        }
        let mut bootstrap = first.as_ref().clone();
        if let RxSessionV2Record::Admission(a) = &mut bootstrap {
            a.classification = CaptureAdmissionKindV2::Bootstrap {
                concern: Some(CaptureAdmissionFaultV2::EnvelopeFault),
            };
        }
        let packet = match first.as_ref() {
            RxSessionV2Record::Admission(a) => a.packet.clone(),
            _ => unreachable!(),
        };
        let boundaries = [
            Arc::new(concerned),
            Arc::new(bootstrap),
            Arc::new(RxSessionV2Record::Unadmitted {
                at: HostReceiptTimeUs::new(101),
                packet,
            }),
            evidence(&first, |v| {
                v.body = EvidenceBodyV2::Loss {
                    quantity: EvidenceLossQuantityV2::Exact(1),
                    reason: EvidenceLossReasonV2::GatewayEgressQueueOverflow,
                }
            }),
            evidence(&first, |v| {
                v.body = EvidenceBodyV2::Health(EvidenceHealthV2::Degraded)
            }),
        ];
        for boundary in boundaries {
            let samples = project_session_v2_motor_samples(
                0,
                &[first.clone(), boundary, record(status(), 200)],
            )
            .unwrap();
            assert_eq!(samples.len(), 2);
            assert_ne!(samples[0].segment, samples[1].segment);
        }
        let other_scope = evidence(&first, |v| {
            v.metadata.configuration += 1;
            v.metadata.device_time_us = 200;
        });
        let samples = project_session_v2_motor_samples(0, &[first, other_scope]).unwrap();
        assert_eq!(samples.len(), 2);
        assert_ne!(samples[0].segment, samples[1].segment);
    }
    #[test]
    fn faults_scope_and_clock_changes_break_connectors_and_bounds_refuse() {
        let a = record(status(), 100);
        let mut fault = a.as_ref().clone();
        if let RxSessionV2Record::Admission(r) = &mut fault {
            r.classification = CaptureAdmissionKindV2::Fault(CaptureAdmissionFaultV2::SourceLoss);
        }
        let samples = project_session_v2_motor_samples(
            10,
            &[
                a.clone(),
                Arc::new(fault),
                record(status(), 200),
                record(status(), 150),
            ],
        )
        .unwrap();
        assert_ne!(samples[0].segment, samples[1].segment);
        assert_ne!(samples[1].segment, samples[2].segment);
        assert!(project_session_v2_motor_samples(0, &vec![a.clone(); 129]).is_err());
        assert!(project_session_v2_motor_samples(u64::MAX, &[a]).is_err());
        assert!(project_session_v2_motor_samples(0, &[]).unwrap().is_empty());
    }
}

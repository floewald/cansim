//! Constant-space historical readouts, not health, authority or a raw cache.

use crate::{GuardedCommandSnapshotV2, RxSessionV2Record};
use cansim_core::CanCapturePoint;
use cansim_physical::{
    GatewayRequestId, HostReceiptTimeUs,
    gateway_capture_admission_v2::CaptureAdmissionKindV2,
    gateway_evidence_payload_v2::{EvidenceBodyV2, EvidencePayloadV2},
    gateway_tx_payload_v2::{TxControlV2, TxScopeV2},
};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GuardedMotorPanelEvidence {
    /// Staged intent history; cancellation/failure does not invent dispatch.
    pub requested: Option<GuardedMotorPanelIntent>,
    /// Last supported receipt, historical even while the source is connected.
    pub reported: Option<GuardedMotorPanelStatus>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardedMotorPanelIntent {
    pub request_id: GatewayRequestId,
    pub prepared_at: HostReceiptTimeUs,
    pub target_ticks: u16,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardedMotorPanelStatus {
    pub scope: TxScopeV2,
    pub raw_record_index: u64,
    pub device_time_us: u64,
    pub received_at: HostReceiptTimeUs,
    pub stream_sequence: u64,
    pub target_ticks: u16,
    pub actual_ticks: u16,
}

impl GuardedMotorPanelEvidence {
    pub(crate) fn staged(&mut self, scope: TxScopeV2, command: GuardedCommandSnapshotV2) {
        if command.request.scope == scope
            && let TxControlV2::MoveTo { target_ticks, .. } = command.request.control
        {
            self.requested = Some(GuardedMotorPanelIntent {
                request_id: command.request_id,
                prepared_at: command.prepared_at,
                target_ticks,
            });
        }
    }

    pub(crate) fn observe(&mut self, scope: TxScopeV2, index: u64, record: &RxSessionV2Record) {
        let RxSessionV2Record::Admission(admission) = record else {
            return;
        };
        let CaptureAdmissionKindV2::Evidence {
            value,
            concern: None,
        } = &admission.classification
        else {
            return;
        };
        if value.metadata.identity != scope.identity
            || value.metadata.configuration != scope.configuration
            || EvidencePayloadV2::decode(&admission.packet).as_ref() != Ok(value)
        {
            return;
        }
        let EvidenceBodyV2::Frame {
            capture_point: CanCapturePoint::AdapterBusCapture,
            frame,
        } = &value.body
        else {
            return;
        };
        // The same exact fixture codec as the chart; numeric ID/length alone
        // cannot admit extended/remote/FD, echoes or malformed payloads.
        let Ok(status) = cansim_motor_target_v1::decode_motor_status(frame) else {
            return;
        };
        self.reported = Some(GuardedMotorPanelStatus {
            scope,
            raw_record_index: index,
            device_time_us: value.metadata.device_time_us,
            received_at: admission.received_at,
            stream_sequence: value.metadata.stream_sequence,
            target_ticks: status.target_position_ticks(),
            actual_ticks: status.actual_position_ticks(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_core::{CanFrame, CanIdentifier};
    use cansim_physical::{
        gateway_capture_admission_v2::{CaptureAdmissionFaultV2, CaptureAdmissionRecordV2},
        gateway_evidence_payload_v2::EvidenceMetadataV2,
        gateway_session_payload_v2::CaptureIdentityV2,
    };

    fn scope() -> TxScopeV2 {
        TxScopeV2 {
            identity: CaptureIdentityV2 {
                boot: 1,
                capture_epoch: 2,
                nonce: [3; 16],
            },
            configuration: 4,
        }
    }

    fn command(control: TxControlV2, id: u32) -> GuardedCommandSnapshotV2 {
        use crate::{GuardedCommandCorrelationV2, RxSessionV2WriteOutcome};
        use cansim_physical::{
            gateway_packet_v2::GatewayPacketV2Codec, gateway_tx_payload_v2::TxRequestPayloadV2,
        };
        let packet = TxRequestPayloadV2 {
            scope: scope(),
            control,
        }
        .to_packet(GatewayRequestId::new(id))
        .unwrap();
        let write = RxSessionV2Record::Write {
            at: HostReceiptTimeUs::new(55),
            finished_at: None,
            bytes: GatewayPacketV2Codec::encode(&packet),
            outcome: RxSessionV2WriteOutcome::Pending,
        };
        GuardedCommandCorrelationV2::prepare(&write)
            .unwrap()
            .snapshot()
    }

    #[test]
    fn staged_target_history_is_not_a_command_window_or_dispatch_receipt() {
        let mut state = GuardedMotorPanelEvidence::default();
        let intent = command(
            TxControlV2::MoveTo {
                grant_id: [1; 16],
                target_ticks: 600,
            },
            11,
        );
        state.staged(scope(), intent);
        assert_eq!(state.requested.as_ref().unwrap().target_ticks, 600);
        assert_eq!(state.requested.as_ref().unwrap().prepared_at.value(), 55);
        assert_eq!(state.requested.as_ref().unwrap().request_id.value(), 11);
        let original = state.clone();
        for id in 20..120 {
            state.staged(scope(), command(TxControlV2::Arm, id));
        }
        let mut foreign = scope();
        foreign.configuration += 1;
        state.staged(
            foreign,
            command(
                TxControlV2::MoveTo {
                    grant_id: [1; 16],
                    target_ticks: 400,
                },
                121,
            ),
        );
        assert_eq!(
            state, original,
            "non-target intents or foreign scope cannot erase/replace the historical target"
        );
        assert!(state.reported.is_none(), "staging fabricates no ECU status");
    }
    fn record(change: impl FnOnce(&mut EvidencePayloadV2)) -> RxSessionV2Record {
        let mut value = EvidencePayloadV2 {
            metadata: EvidenceMetadataV2 {
                identity: scope().identity,
                configuration: 4,
                stream_sequence: 5,
                device_time_us: 9007199254741001,
            },
            body: EvidenceBodyV2::Frame {
                capture_point: CanCapturePoint::AdapterBusCapture,
                frame: CanFrame::classic_data(
                    CanIdentifier::standard(0x101).unwrap(),
                    &[10, 0, 0x58, 2, 3, 0, 100, 0],
                )
                .unwrap(),
            },
        };
        change(&mut value);
        RxSessionV2Record::Admission(CaptureAdmissionRecordV2 {
            packet: value.to_packet().unwrap(),
            received_at: HostReceiptTimeUs::new(99),
            classification: CaptureAdmissionKindV2::Evidence {
                value,
                concern: None,
            },
        })
    }
    #[test]
    fn retained_receipt_has_exact_scope_packet_and_clocks_not_page_or_health_semantics() {
        let mut state = GuardedMotorPanelEvidence::default();
        assert!(state.reported.is_none());
        state.observe(scope(), 44, &record(|_| {}));
        let good = state.clone();
        let status = state.reported.as_ref().unwrap();
        assert_eq!(status.raw_record_index, 44);
        assert_eq!(status.actual_ticks, 10);
        assert_eq!(status.target_ticks, 600);
        assert_eq!(status.device_time_us, 9007199254741001);
        assert_eq!(status.received_at.value(), 99);
        for near_miss in [
            record(|v| v.metadata.configuration += 1),
            record(|v| v.metadata.identity.boot += 1),
            record(|v| {
                if let EvidenceBodyV2::Frame { capture_point, .. } = &mut v.body {
                    *capture_point = CanCapturePoint::AdapterLocalTxEcho;
                }
            }),
            record(|v| {
                if let EvidenceBodyV2::Frame { frame, .. } = &mut v.body {
                    *frame = CanFrame::classic_data(
                        CanIdentifier::extended(0x101).unwrap(),
                        frame.payload().unwrap(),
                    )
                    .unwrap();
                }
            }),
            record(|v| {
                if let EvidenceBodyV2::Frame { frame, .. } = &mut v.body {
                    *frame = CanFrame::classic_data(
                        CanIdentifier::standard(0x101).unwrap(),
                        &[10, 0, 0x58, 2, 0xff, 0, 100, 0],
                    )
                    .unwrap();
                }
            }),
        ] {
            state.observe(scope(), 45, &near_miss);
            assert_eq!(state, good);
        }
        let mut concerned = record(|_| {});
        if let RxSessionV2Record::Admission(a) = &mut concerned
            && let CaptureAdmissionKindV2::Evidence { concern, .. } = &mut a.classification
        {
            *concern = Some(CaptureAdmissionFaultV2::SourceLoss);
        }
        state.observe(scope(), 46, &concerned);
        let mut unanchored = record(|_| {});
        if let RxSessionV2Record::Admission(a) = &mut unanchored
            && let CaptureAdmissionKindV2::Evidence { value, .. } = &mut a.classification
        {
            value.metadata.device_time_us += 1;
        }
        state.observe(scope(), 47, &unanchored);
        assert_eq!(
            state, good,
            "concerns and tampered classifications cannot overwrite retained history"
        );
        assert_eq!(
            GuardedMotorPanelEvidence::default().reported,
            None,
            "a fresh attempt inherits nothing"
        );
    }
}

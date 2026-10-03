use cansim_application::{
    PhysicalCanReceiveAssessment, PhysicalCanReceiveIntent, PhysicalCapabilityEvidence,
};
use cansim_core::AdapterId;
use cansim_physical::{
    DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayStreamSequence,
    HostReceiptTimeUs, PhysicalAdapterCapabilities, PhysicalChannelId, PhysicalConfigEpoch,
    PhysicalEventMetadata, PhysicalHistorySequence, PhysicalTimeUs,
};

fn report(adapter: u64, channel: u16, nominal: u32, classic: bool) -> PhysicalCapabilityEvidence {
    let metadata = PhysicalEventMetadata::new(
        AdapterId::new(adapter),
        PhysicalChannelId::new(channel),
        GatewayBootId::new(7),
        PhysicalConfigEpoch::new(3),
        GatewayStreamSequence::new(10),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(100),
            DeviceTimestampProvenance::SoftwareReceive,
        ),
        HostReceiptTimeUs::new(200),
    );
    PhysicalCapabilityEvidence {
        raw_fact: PhysicalHistorySequence::from_recorded(12).unwrap(),
        report: PhysicalAdapterCapabilities::new(metadata, nominal, classic, false).unwrap(),
    }
}

#[test]
fn intent_is_explicit_and_observation_matches_retain_scope_and_raw_reference() {
    let intent =
        PhysicalCanReceiveIntent::motor_target_v1(AdapterId::new(1), PhysicalChannelId::new(0));
    assert_eq!(intent.adapter(), AdapterId::new(1));
    assert_eq!(intent.channel(), PhysicalChannelId::new(0));
    assert_eq!(intent.nominal_bitrate_bps(), 500_000);
    let evidence = report(1, 0, 500_000, true);
    assert_eq!(
        intent.assess(Some(evidence)),
        PhysicalCanReceiveAssessment::ObservedMatch {
            scope: evidence.report.metadata().scope(),
            raw_fact: evidence.raw_fact,
        }
    );
    assert_eq!(
        intent.assess(Some(evidence)),
        intent.assess(Some(evidence)),
        "pure reads do not alter intent or grant authority"
    );
    assert_eq!(intent.nominal_bitrate_bps(), 500_000);
}

#[test]
fn closest_scope_and_profile_mismatches_are_distinct_and_do_not_modify_intent() {
    let intent =
        PhysicalCanReceiveIntent::new(AdapterId::new(1), PhysicalChannelId::new(0), 500_000)
            .unwrap();
    assert_eq!(
        intent.assess(None),
        PhysicalCanReceiveAssessment::NoContinuousCapabilityEvidence
    );
    assert_eq!(
        intent.assess(Some(report(2, 0, 500_000, true))),
        PhysicalCanReceiveAssessment::WrongAdapter {
            expected: AdapterId::new(1),
            observed: AdapterId::new(2),
        }
    );
    assert_eq!(
        intent.assess(Some(report(1, 1, 500_000, true))),
        PhysicalCanReceiveAssessment::WrongChannel {
            expected: PhysicalChannelId::new(0),
            observed: PhysicalChannelId::new(1),
        }
    );
    assert_eq!(
        intent.assess(Some(report(1, 0, 500_000, false))),
        PhysicalCanReceiveAssessment::ClassicCanNotReported
    );
    assert_eq!(
        intent.assess(Some(report(1, 0, 250_000, true))),
        PhysicalCanReceiveAssessment::NominalBitrateMismatch {
            expected: 500_000,
            observed: 250_000,
        }
    );
    // The desired bitrate is not copied from the mismatching device report.
    assert_eq!(intent.nominal_bitrate_bps(), 500_000);
    assert!(
        PhysicalCanReceiveIntent::new(AdapterId::new(1), PhysicalChannelId::new(0), 0).is_err()
    );
}

#[test]
fn additional_fd_capability_does_not_claim_fd_configuration_or_arming() {
    let intent =
        PhysicalCanReceiveIntent::motor_target_v1(AdapterId::new(1), PhysicalChannelId::new(0));
    let mut evidence = report(1, 0, 500_000, true);
    evidence.report =
        PhysicalAdapterCapabilities::new(evidence.report.metadata(), 500_000, true, true).unwrap();
    assert!(matches!(
        intent.assess(Some(evidence)),
        PhysicalCanReceiveAssessment::ObservedMatch { .. }
    ));
    assert_eq!(intent.frame_family_label(), "Classic CAN receive only");
}

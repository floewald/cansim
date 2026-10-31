use cansim_application::recording_motor_status;
use cansim_core::{
    CanCapturePoint, CanEndpointId, CanFrame, CanFrameObserved, CanIdentifier, CanJournalPayload,
    CanObservationProvenance, JournalSequence, RecordedCanJournalFact, VirtualActorId,
    VirtualInstant,
};
use cansim_recording_local::VirtualCaptureProfile;

fn observed(id: CanIdentifier) -> RecordedCanJournalFact {
    RecordedCanJournalFact::from_validated_storage(
        JournalSequence::from_recorded(23).unwrap(),
        VirtualInstant::from_nanos(100_000_000),
        CanJournalPayload::FrameObserved(CanFrameObserved::new(
            CanEndpointId::new(1),
            CanFrame::classic_data(id, &[8, 0, 88, 2, 3, 0, 100, 0]).unwrap(),
            CanCapturePoint::VirtualBusMonitor,
            CanObservationProvenance::VirtualActor(VirtualActorId::new(2)),
            None,
        )),
    )
}

#[test]
fn recording_status_projection_requires_profile_and_full_frame_identity() {
    let fact = observed(CanIdentifier::standard(0x101).unwrap());
    let sample = recording_motor_status(&fact, VirtualCaptureProfile::MotorTargetV1).unwrap();
    assert_eq!(
        (
            sample.raw_sequence,
            sample.at_ns,
            sample.target_ticks,
            sample.actual_ticks
        ),
        (23, 100_000_000, 600, 8)
    );
    assert!(recording_motor_status(&fact, VirtualCaptureProfile::ClassicAndCanFd).is_none());
    let extended = observed(CanIdentifier::extended(0x101).unwrap());
    assert!(recording_motor_status(&extended, VirtualCaptureProfile::MotorTargetV1).is_none());
}

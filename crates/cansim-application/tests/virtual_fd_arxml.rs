use cansim_application::{inspect_arxml_matrix, virtual_fd_arxml_demo};
use cansim_core::{
    CanCapturePoint, CanFrameForm, CanObservationProvenance, ErrorStateIndicator, VirtualActorId,
};
use cansim_definition::FrameDecodeOutcome;

#[test]
fn actual_virtual_fd_observation_decodes_with_definition_source_and_original_identity() {
    let report = virtual_fd_arxml_demo().unwrap();
    assert_eq!(
        report,
        virtual_fd_arxml_demo().unwrap(),
        "deterministic repeat"
    );
    assert_eq!(report.network_id, "can_fd_demo");
    assert_eq!(report.source_participant, "fd_sensor");
    assert_eq!(report.source_port, "can");
    assert_eq!((report.sequence, report.at_ns), (3, 1_000_000));
    assert_eq!(
        report.observation.capture_point(),
        CanCapturePoint::VirtualBusMonitor
    );
    assert_eq!(
        report.observation.provenance(),
        CanObservationProvenance::VirtualActor(VirtualActorId::new(1))
    );
    assert!(report.observation.caused_by_tx().is_some());
    let frame = report.observation.frame();
    assert_eq!(frame.identifier().raw(), 0x321);
    assert!(!frame.identifier().is_extended());
    assert_eq!(frame.form(), CanFrameForm::FdData);
    assert_eq!(frame.data_length_code(), 10);
    assert_eq!(
        frame.payload().unwrap(),
        &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xa5, 0x02, 0, 0, 0, 0]
    );
    let flags = frame.fd_flags().unwrap();
    assert!(flags.bit_rate_switch());
    assert_eq!(
        flags.error_state_indicator(),
        ErrorStateIndicator::ErrorActive
    );
    let FrameDecodeOutcome::Decoded(message) = &report.decode else {
        panic!("real observation must decode")
    };
    assert_eq!(message.message_name(), "ProbeFrame");
    let sample = message
        .samples()
        .iter()
        .find(|s| s.signal_name() == "ProbeValue")
        .unwrap();
    assert_eq!(sample.raw_value(), 677);
    let physical = sample.physical_value().unwrap();
    assert_eq!(
        (
            physical.numerator(),
            physical.denominator(),
            physical.display(),
            physical.unit()
        ),
        (677, 10, "67.7", Some("probe units"))
    );
    let matrix = inspect_arxml_matrix(include_str!(
        "../../../examples/arxml/virtual-fd-probe.arxml"
    ))
    .unwrap();
    assert_eq!(matrix.source_digest, report.definition_digest);
    assert_eq!(matrix.channel.path, report.channel_path);
    assert_eq!(matrix.channel.messages[0].frame_form, "fd_data");
    assert_eq!(matrix.channel.messages[0].signals[0].start_bit, 80);
}

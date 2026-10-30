use cansim_core::{CanFdFlags, CanFrame, CanFrameForm, CanIdentifier, ErrorStateIndicator};
use cansim_definition::{FrameDecodeOutcome, StructuralRejection, arxml::import_arxml};

const FD: &str = include_str!("../../../examples/arxml/virtual-fd-probe.arxml");
const CLASSIC: &str = include_str!("../../../examples/arxml/virtual-servo.arxml");

#[test]
fn fd_fixture_decodes_original_payload_and_exact_conversion_beyond_byte_eight() {
    let definition = import_arxml(FD).unwrap();
    let message = &definition.channels()[0].messages()[0];
    assert_eq!(message.frame_form(), CanFrameForm::FdData);
    assert_eq!(message.payload_length(), 16);
    assert_eq!(message.signals()[0].start_bit(), 80);
    let mut bytes = [0; 16];
    bytes[10..12].copy_from_slice(&[0xa5, 0x02]);
    let frame = CanFrame::fd_data(
        CanIdentifier::standard(0x321).unwrap(),
        &bytes,
        CanFdFlags::new(true, ErrorStateIndicator::ErrorPassive),
    )
    .unwrap();
    let FrameDecodeOutcome::Decoded(decoded) = definition.decode(&frame) else {
        panic!()
    };
    let value = &decoded.samples()[0];
    assert_eq!(value.raw_value(), 677);
    assert_eq!(value.physical_value().unwrap().display(), "67.7");
    assert_eq!(value.physical_value().unwrap().unit(), Some("probe units"));
    assert_eq!(frame.payload().unwrap(), &bytes);
}

#[test]
fn frame_form_length_and_identifier_are_not_confused() {
    let d = import_arxml(FD).unwrap();
    let id = CanIdentifier::standard(0x321).unwrap();
    let classic = CanFrame::classic_data(id, &[0; 8]).unwrap();
    assert_eq!(
        d.decode(&classic).structural_rejection(),
        Some(&StructuralRejection::WrongFrameForm {
            expected: CanFrameForm::FdData,
            actual: CanFrameForm::ClassicData
        })
    );
    let fd12 = CanFrame::fd_data(
        id,
        &[0; 12],
        CanFdFlags::new(false, ErrorStateIndicator::ErrorActive),
    )
    .unwrap();
    assert_eq!(
        d.decode(&fd12).structural_rejection(),
        Some(&StructuralRejection::WrongPayloadLength {
            expected: 16,
            actual: 12
        })
    );
    let extended = CanFrame::fd_data(
        CanIdentifier::extended(0x321).unwrap(),
        &[0; 16],
        CanFdFlags::new(false, ErrorStateIndicator::ErrorActive),
    )
    .unwrap();
    assert!(matches!(
        d.decode(&extended),
        FrameDecodeOutcome::NoMatchingMessage
    ));
    let classic_d = import_arxml(CLASSIC).unwrap();
    assert_eq!(
        classic_d.channels()[0].messages()[0].frame_form(),
        CanFrameForm::ClassicData
    );
    let fd_classic_id = CanFrame::fd_data(
        CanIdentifier::standard(0x100).unwrap(),
        &[0; 3],
        CanFdFlags::new(false, ErrorStateIndicator::ErrorActive),
    )
    .unwrap();
    assert_eq!(
        classic_d.decode(&fd_classic_id).structural_rejection(),
        Some(&StructuralRejection::WrongFrameForm {
            expected: CanFrameForm::ClassicData,
            actual: CanFrameForm::FdData
        })
    );
}

#[test]
fn incomplete_conflicting_or_unbounded_fd_definitions_are_refused() {
    let rx = "<CAN-FRAME-RX-BEHAVIOR>CAN-FD</CAN-FRAME-RX-BEHAVIOR>";
    let tx = "<CAN-FRAME-TX-BEHAVIOR>CAN-FD</CAN-FRAME-TX-BEHAVIOR>";
    for bad in [
        FD.replace(rx, ""),
        FD.replace(tx, ""),
        FD.replace(rx, "").replace(tx, ""),
        FD.replace(tx, "<CAN-FRAME-TX-BEHAVIOR>CAN-20</CAN-FRAME-TX-BEHAVIOR>"),
        FD.replace(rx, &format!("{rx}{rx}")),
        FD.replace(
            "<FRAME-LENGTH>16</FRAME-LENGTH>",
            "<FRAME-LENGTH>12</FRAME-LENGTH>",
        ),
        FD.replace(
            "<FRAME-LENGTH>16</FRAME-LENGTH>",
            "<FRAME-LENGTH>9</FRAME-LENGTH>",
        ),
        FD.replace(
            "<FRAME-LENGTH>16</FRAME-LENGTH>",
            "<FRAME-LENGTH>17</FRAME-LENGTH>",
        ),
        FD.replace(
            "<START-POSITION>80</START-POSITION>",
            "<START-POSITION>113</START-POSITION>",
        ),
        FD.replace(
            "<START-POSITION>80</START-POSITION>",
            "<START-POSITION>128</START-POSITION>",
        ),
    ] {
        assert!(import_arxml(&bad).is_err());
    }
    assert!(
        import_arxml(&FD.replace(
            "<START-POSITION>80</START-POSITION>",
            "<START-POSITION>112</START-POSITION>"
        ))
        .is_ok()
    );
}

#[test]
fn fd_pdu_offset_and_signal_overlap_are_validated_in_full_frame_coordinates() {
    // Move the whole PDU by two bytes while keeping the same signal's full
    // frame position. This catches treating a PDU-relative offset as absolute.
    let shifted = FD
        .replacen(
            "<START-POSITION>0</START-POSITION>",
            "<START-POSITION>16</START-POSITION>",
            1,
        )
        .replacen(
            "<SHORT-NAME>ProbePdu</SHORT-NAME><LENGTH>16</LENGTH>",
            "<SHORT-NAME>ProbePdu</SHORT-NAME><LENGTH>14</LENGTH>",
            1,
        )
        .replacen(
            "<START-POSITION>80</START-POSITION>",
            "<START-POSITION>64</START-POSITION>",
            1,
        );
    let d = import_arxml(&shifted).unwrap();
    assert_eq!(d.channels()[0].messages()[0].signals()[0].start_bit(), 80);
    let mut bytes = [0; 16];
    bytes[10..12].copy_from_slice(&[0xa5, 0x02]);
    let frame = CanFrame::fd_data(
        CanIdentifier::standard(0x321).unwrap(),
        &bytes,
        CanFdFlags::new(false, ErrorStateIndicator::ErrorActive),
    )
    .unwrap();
    let FrameDecodeOutcome::Decoded(decoded) = d.decode(&frame) else {
        panic!()
    };
    assert_eq!(decoded.samples()[0].raw_value(), 677);

    let mapping = "<I-SIGNAL-TO-I-PDU-MAPPING><SHORT-NAME>OverlapMapping</SHORT-NAME><I-SIGNAL-REF DEST=\"I-SIGNAL\">/Signals/Overlap</I-SIGNAL-REF><PACKING-BYTE-ORDER>MOST-SIGNIFICANT-BYTE-LAST</PACKING-BYTE-ORDER><START-POSITION>81</START-POSITION></I-SIGNAL-TO-I-PDU-MAPPING>";
    let overlap_signal = "<I-SIGNAL><SHORT-NAME>Overlap</SHORT-NAME><LENGTH>16</LENGTH><NETWORK-REPRESENTATION-PROPS><SW-DATA-DEF-PROPS-VARIANTS><SW-DATA-DEF-PROPS-CONDITIONAL><BASE-TYPE-REF DEST=\"SW-BASE-TYPE\">/Types/U16</BASE-TYPE-REF></SW-DATA-DEF-PROPS-CONDITIONAL></SW-DATA-DEF-PROPS-VARIANTS></NETWORK-REPRESENTATION-PROPS><SYSTEM-SIGNAL-REF DEST=\"SYSTEM-SIGNAL\">/SystemSignals/ProbeValue</SYSTEM-SIGNAL-REF></I-SIGNAL>";
    let overlap = FD
        .replacen(
            "</I-SIGNAL-TO-PDU-MAPPINGS>",
            &format!("{mapping}</I-SIGNAL-TO-PDU-MAPPINGS>"),
            1,
        )
        .replacen(
            "<SHORT-NAME>Signals</SHORT-NAME><ELEMENTS>",
            &format!("<SHORT-NAME>Signals</SHORT-NAME><ELEMENTS>{overlap_signal}"),
            1,
        );
    assert!(
        import_arxml(&overlap)
            .unwrap_err()
            .reason
            .contains("overlapping")
    );
}

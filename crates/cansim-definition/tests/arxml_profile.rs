use cansim_core::{CanFdFlags, CanFrame, CanIdentifier, ClassicDlc, ErrorStateIndicator};
use cansim_definition::{FrameDecodeOutcome, arxml::import_arxml};

const SOURCE: &str = include_str!("../../../examples/arxml/virtual-servo.arxml");

#[test]
fn fixture_decodes_actual_status_and_offset_probe() {
    let definition = import_arxml(SOURCE).unwrap();
    assert_eq!(
        definition.channels()[0].path(),
        "/Clusters/VirtualServo/VirtualCAN"
    );
    let frame = CanFrame::classic_data(
        CanIdentifier::standard(0x101).unwrap(),
        &[10, 0, 88, 2, 3, 0, 100, 0],
    )
    .unwrap();
    let FrameDecodeOutcome::Decoded(message) = definition.decode(&frame) else {
        panic!("status not decoded")
    };
    assert_eq!(
        message
            .samples()
            .iter()
            .map(|s| s.raw_value())
            .collect::<Vec<_>>(),
        [10, 600, 3, 0, 100]
    );
    let frame =
        CanFrame::classic_data(CanIdentifier::standard(0x103).unwrap(), &[0, 0xa0, 0x15]).unwrap();
    let FrameDecodeOutcome::Decoded(message) = definition.decode(&frame) else {
        panic!("probe not decoded")
    };
    assert_eq!(message.samples()[0].raw_value(), 173);
}

#[test]
fn identity_form_and_length_are_distinct() {
    let d = import_arxml(SOURCE).unwrap();
    let extended =
        CanFrame::classic_data(CanIdentifier::extended(0x101).unwrap(), &[0; 8]).unwrap();
    assert!(matches!(
        d.decode(&extended),
        FrameDecodeOutcome::NoMatchingMessage
    ));
    let remote = CanFrame::classic_remote(
        CanIdentifier::standard(0x101).unwrap(),
        ClassicDlc::new(8).unwrap(),
    );
    assert!(matches!(
        d.decode(&remote),
        FrameDecodeOutcome::Rejected { .. }
    ));
    let fd = CanFrame::fd_data(
        CanIdentifier::standard(0x101).unwrap(),
        &[0; 8],
        CanFdFlags::new(false, ErrorStateIndicator::ErrorActive),
    )
    .unwrap();
    assert!(matches!(d.decode(&fd), FrameDecodeOutcome::Rejected { .. }));
    let short = CanFrame::classic_data(CanIdentifier::standard(0x101).unwrap(), &[0; 7]).unwrap();
    assert!(matches!(
        d.decode(&short),
        FrameDecodeOutcome::Rejected { .. }
    ));
}

#[test]
fn unsupported_or_invalid_content_fails_closed() {
    for bad in [
        SOURCE.replace("<AUTOSAR ", "<!DOCTYPE AUTOSAR [<!ENTITY x 'x'>]><AUTOSAR "),
        SOURCE.replace("encoding=\"UTF-8\"", "encoding=\"ISO-8859-1\""),
        SOURCE.replace("AUTOSAR_00046.xsd", "other.xsd"),
        SOURCE.replace("DEST=\"CAN-FRAME\"", "DEST=\"I-SIGNAL\""),
        SOURCE.replace("/Frames/ServoCommand", "/Frames/Missing"),
        SOURCE.replace("<BASE-TYPE-ENCODING>NONE", "<BASE-TYPE-ENCODING>2C"),
        SOURCE.replace("<CATEGORY>FIXED_LENGTH", "<CATEGORY>FLOAT"),
        SOURCE
            .replace("<SYSTEM-SIGNAL>", "<SYSTEM-SIGNAL><COMPU-METHOD/>")
            .to_string(),
        SOURCE.replace("<IDENTIFIER>259", "<IDENTIFIER>257"),
        SOURCE.replace("<START-POSITION>5", "<START-POSITION>15"),
        SOURCE.replace("<START-POSITION>8", "<START-POSITION>16"),
    ] {
        assert!(import_arxml(&bad).is_err());
    }
    assert!(import_arxml(&" ".repeat(32769)).is_err());
}

#[test]
fn xml_escapes_work_but_unknown_entities_and_unused_references_fail() {
    assert!(
        import_arxml(&SOURCE.replace("<SHORT-NAME>Clusters", "<SHORT-NAME>Clust&#101;rs")).is_ok()
    );
    assert!(
        import_arxml(&SOURCE.replace("<SHORT-NAME>Clusters", "<SHORT-NAME>Clust&unknown;rs"))
            .is_err()
    );
    let dangling_unused = SOURCE.replace(
        "<SYSTEM-SIGNAL-REF DEST=\"SYSTEM-SIGNAL\">/SystemSignals/Counter",
        "<SYSTEM-SIGNAL-REF DEST=\"SYSTEM-SIGNAL\">/SystemSignals/Missing",
    );
    assert!(import_arxml(&dangling_unused).is_err());
}

#[test]
fn names_are_bounded() {
    let long_name = "a".repeat(65);
    assert!(import_arxml(&SOURCE.replace("Clusters", &long_name)).is_err());
}

#[test]
fn rejects_forbidden_xml_characters() {
    let illegal_char = SOURCE.replace("<IDENTIFIER>256", "<IDENTIFIER>&#xB;256");
    assert!(
        import_arxml(&illegal_char).is_err(),
        "XML 1.0 forbids vertical tab"
    );
}

#[test]
fn rejects_unused_invalid_objects() {
    let extra_frame = "<CAN-FRAME><SHORT-NAME>Unused</SHORT-NAME><FRAME-LENGTH>9</FRAME-LENGTH><PDU-TO-FRAME-MAPPINGS><PDU-TO-FRAME-MAPPING><SHORT-NAME>UnusedMapping</SHORT-NAME><PACKING-BYTE-ORDER>MOST-SIGNIFICANT-BYTE-LAST</PACKING-BYTE-ORDER><PDU-REF DEST=\"I-SIGNAL-I-PDU\">/Pdus/ServoCommandPdu</PDU-REF><START-POSITION>0</START-POSITION></PDU-TO-FRAME-MAPPING></PDU-TO-FRAME-MAPPINGS></CAN-FRAME>";
    let unused = SOURCE.replace(
        "<CAN-FRAME>\n          <SHORT-NAME>ServoCommand",
        &format!("{extra_frame}<CAN-FRAME>\n          <SHORT-NAME>ServoCommand"),
    );
    assert!(
        import_arxml(&unused).is_err(),
        "unused frames must obey the profile"
    );
}

#[test]
fn rejects_adversarial_structure_and_bounds() {
    let overlap = SOURCE.replace(
        "<START-POSITION>16</START-POSITION>
            </I-SIGNAL-TO-I-PDU-MAPPING>",
        "<START-POSITION>8</START-POSITION>
            </I-SIGNAL-TO-I-PDU-MAPPING>",
    );
    let duplicate = SOURCE.replace(
        "<SHORT-NAME>U16</SHORT-NAME>",
        "<SHORT-NAME>U8</SHORT-NAME>",
    );
    let wrong_kind = SOURCE.replace("/Types/U8", "/SystemSignals/Counter");
    let pdu_outside = SOURCE.replace(
        "<START-POSITION>8</START-POSITION>
            </PDU-TO-FRAME-MAPPING>",
        "<START-POSITION>16</START-POSITION>
            </PDU-TO-FRAME-MAPPING>",
    );
    let signal_outside = SOURCE.replace(
        "<START-POSITION>5</START-POSITION>",
        "<START-POSITION>8</START-POSITION>",
    );
    let malformed = SOURCE.replace("</CAN-FRAME>", "</I-SIGNAL>");
    let content = SOURCE.replace("<ELEMENTS>", "<ELEMENTS>unexpected");
    let deep = format!(
        "{}{}",
        "<AR-PACKAGES>".repeat(49),
        "</AR-PACKAGES>".repeat(49)
    );
    let nodes = SOURCE.replace(
        "<SHORT-NAME>Clusters</SHORT-NAME>",
        &format!(
            "<SHORT-NAME>Clusters</SHORT-NAME>{}",
            "<AR-PACKAGES/>".repeat(2049)
        ),
    );
    for (name, value) in [
        ("overlap", overlap),
        ("duplicate", duplicate),
        ("wrong kind", wrong_kind),
        ("pdu outside", pdu_outside),
        ("signal outside", signal_outside),
        ("malformed", malformed),
        ("content", content),
        ("depth", deep),
        ("nodes", nodes),
    ] {
        assert!(import_arxml(&value).is_err(), "accepted {name}");
    }
}

#[test]
fn xml_depth_and_element_limits_are_enforced_before_semantic_validation() {
    let root = "<AUTOSAR xmlns=\"http://autosar.org/schema/r4.0\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xsi:schemaLocation=\"http://autosar.org/schema/r4.0 AUTOSAR_00046.xsd\">";
    // Each nested package has a distinct path and uses the supported grammar.
    let mut deep = format!("{root}<AR-PACKAGES>");
    for i in 0..24 {
        deep.push_str(&format!(
            "<AR-PACKAGE><SHORT-NAME>P{i}</SHORT-NAME><AR-PACKAGES>"
        ));
    }
    for _ in 0..24 {
        deep.push_str("</AR-PACKAGES></AR-PACKAGE>");
    }
    deep.push_str("</AR-PACKAGES></AUTOSAR>");
    assert!(deep.len() < 32768);
    assert_eq!(
        import_arxml(&deep).unwrap_err().reason,
        "XML element/depth limit exceeded"
    );

    // Empty AR-PACKAGE elements are grammar-legal at this parse stage; semantic
    // required-name validation happens only after the bounded tree is built.
    let nodes = format!(
        "{root}<AR-PACKAGES>{}</AR-PACKAGES></AUTOSAR>",
        "<AR-PACKAGE/>".repeat(2047)
    );
    assert!(nodes.len() < 32768);
    assert_eq!(
        import_arxml(&nodes).unwrap_err().reason,
        "XML element/depth limit exceeded"
    );
}

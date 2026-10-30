use cansim_core::{CanFrame, CanIdentifier};
use cansim_definition::{FrameDecodeOutcome, arxml::import_arxml};

const SOURCE: &str = include_str!("../../../examples/arxml/virtual-servo.arxml");

fn modified(from: &str, to: &str) -> String {
    assert!(
        SOURCE.contains(from),
        "fixture is missing replacement anchor: {from}"
    );
    SOURCE.replacen(from, to, 1)
}

/// Eight signals reuse one eight-entry method: 64 entries and 2048 label bytes.
fn maximum_projection() -> String {
    let mut doc = SOURCE.to_owned();
    // This test deliberately assigns every signal to the same TEXTTABLE.
    // Remove the fixture's independent LINEAR graph before rebinding it.
    let start = doc.find("          <PHYSICAL-PROPS>\n            <SW-DATA-DEF-PROPS-VARIANTS>\n              <SW-DATA-DEF-PROPS-CONDITIONAL>\n                <COMPU-METHOD-REF DEST=\"COMPU-METHOD\">/LinearMethods/ModelStrokePercent").unwrap();
    let end = start
        + doc[start..].find("          </PHYSICAL-PROPS>\n").unwrap()
        + "          </PHYSICAL-PROPS>\n".len();
    doc.replace_range(start..end, "");
    for package in ["LinearMethods", "Units"] {
        let start = doc
            .find(&format!(
                "    <AR-PACKAGE>\n      <SHORT-NAME>{package}</SHORT-NAME>"
            ))
            .unwrap();
        let end =
            start + doc[start..].find("    </AR-PACKAGE>\n").unwrap() + "    </AR-PACKAGE>\n".len();
        doc.replace_range(start..end, "");
    }
    let method_ref = "<PHYSICAL-PROPS><SW-DATA-DEF-PROPS-VARIANTS><SW-DATA-DEF-PROPS-CONDITIONAL><COMPU-METHOD-REF DEST=\"COMPU-METHOD\">/CompuMethods/CommandState</COMPU-METHOD-REF></SW-DATA-DEF-PROPS-CONDITIONAL></SW-DATA-DEF-PROPS-VARIANTS></PHYSICAL-PROPS>";
    for name in [
        "CommandTarget",
        "ModelPosition",
        "ReportedTarget",
        "StatusFlags",
        "Counter",
        "MovementRateTicksPerSecond",
        "CrossByteValue",
    ] {
        let anchor = format!("<SYSTEM-SIGNAL>\n          <SHORT-NAME>{name}</SHORT-NAME>");
        assert!(doc.contains(&anchor));
        doc = doc.replacen(&anchor, &format!("{anchor}{method_ref}"), 1);
    }
    let scales = (0..8).map(|i| format!("<COMPU-SCALE><LOWER-LIMIT INTERVAL-TYPE=\"CLOSED\">{i}</LOWER-LIMIT><UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">{i}</UPPER-LIMIT><COMPU-CONST><VT>{i}{}</VT></COMPU-CONST></COMPU-SCALE>", "x".repeat(31))).collect::<String>();
    let start = doc.find("<COMPU-SCALES>").unwrap() + "<COMPU-SCALES>".len();
    let end = doc.find("</COMPU-SCALES>").unwrap();
    doc.replace_range(start..end, &scales);
    doc
}

#[test]
fn shared_method_obeys_aggregate_output_and_entry_limits() {
    let doc = maximum_projection();
    let definition = import_arxml(&doc).unwrap();
    let signals = definition.channels()[0]
        .messages()
        .iter()
        .flat_map(|m| m.signals());
    let labels = signals.flat_map(|s| s.labels().values());
    assert_eq!(labels.clone().count(), 64);
    assert_eq!(labels.map(String::len).sum::<usize>(), 2048);
    let too_many_bytes = doc.replacen(
        &format!("<VT>0{}</VT>", "x".repeat(31)),
        &format!("<VT>0{}</VT>", "x".repeat(32)),
        1,
    );
    assert!(
        import_arxml(&too_many_bytes)
            .unwrap_err()
            .reason
            .contains("size")
    );
    let ninth = "<COMPU-SCALE><LOWER-LIMIT INTERVAL-TYPE=\"CLOSED\">8</LOWER-LIMIT><UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">8</UPPER-LIMIT><COMPU-CONST><VT>Ninth</VT></COMPU-CONST></COMPU-SCALE>";
    assert!(
        import_arxml(&doc.replace("</COMPU-SCALES>", &format!("{ninth}</COMPU-SCALES>")))
            .unwrap_err()
            .reason
            .contains("1..=8")
    );
    let narrow = doc.replacen(
        "<SHORT-NAME>CommandFlags</SHORT-NAME>\n          <LENGTH>8</LENGTH>",
        "<SHORT-NAME>CommandFlags</SHORT-NAME>\n          <LENGTH>1</LENGTH>",
        1,
    );
    assert_ne!(narrow, doc);
    assert!(
        import_arxml(&narrow)
            .unwrap_err()
            .reason
            .contains("not representable")
    );
    let mut too_many_entries = doc;
    for i in 0..8 {
        too_many_entries = too_many_entries.replace(
            &format!("<VT>{i}{}</VT>", "x".repeat(31)),
            &format!("<VT>{i}</VT>"),
        );
    }
    let mapping_anchor = "<SHORT-NAME>MovementRateTicksPerSecondMapping</SHORT-NAME>";
    let mapping_at = too_many_entries.find(mapping_anchor).unwrap();
    let mapping_end = too_many_entries[mapping_at..]
        .find("</I-SIGNAL-TO-I-PDU-MAPPING>")
        .unwrap()
        + mapping_at
        + "</I-SIGNAL-TO-I-PDU-MAPPING>".len();
    too_many_entries.insert_str(mapping_end, "<I-SIGNAL-TO-I-PDU-MAPPING><SHORT-NAME>ExtraMapping</SHORT-NAME><I-SIGNAL-REF DEST=\"I-SIGNAL\">/Signals/Extra</I-SIGNAL-REF><PACKING-BYTE-ORDER>MOST-SIGNIFICANT-BYTE-LAST</PACKING-BYTE-ORDER><START-POSITION>56</START-POSITION></I-SIGNAL-TO-I-PDU-MAPPING>");
    let signal_anchor = "<I-SIGNAL>\n          <SHORT-NAME>CrossByteValue</SHORT-NAME>";
    assert!(too_many_entries.contains(signal_anchor));
    too_many_entries = too_many_entries.replacen(signal_anchor, &format!("<I-SIGNAL><SHORT-NAME>Extra</SHORT-NAME><LENGTH>8</LENGTH><NETWORK-REPRESENTATION-PROPS><SW-DATA-DEF-PROPS-VARIANTS><SW-DATA-DEF-PROPS-CONDITIONAL><BASE-TYPE-REF DEST=\"SW-BASE-TYPE\">/Types/U8</BASE-TYPE-REF></SW-DATA-DEF-PROPS-CONDITIONAL></SW-DATA-DEF-PROPS-VARIANTS></NETWORK-REPRESENTATION-PROPS><SYSTEM-SIGNAL-REF DEST=\"SYSTEM-SIGNAL\">/SystemSignals/CommandFlags</SYSTEM-SIGNAL-REF></I-SIGNAL>{signal_anchor}"), 1);
    assert!(
        import_arxml(&too_many_entries)
            .unwrap_err()
            .reason
            .contains("size")
    );
}

#[test]
fn owned_command_flags_map_values_without_changing_raw_samples() {
    let d = import_arxml(SOURCE).unwrap();
    let flags = d.channels()[0]
        .messages()
        .iter()
        .find(|m| m.name() == "ServoCommand")
        .unwrap()
        .signals()
        .iter()
        .find(|s| s.name() == "CommandFlags")
        .unwrap();
    assert_eq!(
        flags
            .labels()
            .iter()
            .map(|(k, v)| (*k, v.as_str()))
            .collect::<Vec<_>>(),
        [(0, "Disabled command"), (1, "Enable command")]
    );
    for (raw, label) in [
        (0, Some("Disabled command")),
        (1, Some("Enable command")),
        (2, None),
    ] {
        let f =
            CanFrame::classic_data(CanIdentifier::standard(0x100).unwrap(), &[0, 0, raw]).unwrap();
        let FrameDecodeOutcome::Decoded(m) = d.decode(&f) else {
            panic!("not decoded")
        };
        assert_eq!(m.samples()[1].raw_value(), u64::from(raw));
        assert_eq!(m.samples()[1].enum_label(), label);
        assert!(
            m.samples()[1].warnings().is_empty(),
            "unlisted values are not declared invalid"
        );
    }
}

#[test]
fn original_no_method_profile_retains_raw_values_and_warnings() {
    let props_start = SOURCE.find("          <PHYSICAL-PROPS>").unwrap();
    let props_end = SOURCE[props_start..]
        .find("          </PHYSICAL-PROPS>")
        .unwrap()
        + props_start
        + "          </PHYSICAL-PROPS>\n".len();
    let method_start = SOURCE
        .find("    <AR-PACKAGE>\n      <SHORT-NAME>CompuMethods</SHORT-NAME>")
        .unwrap();
    let method_end = SOURCE[method_start..].find("    </AR-PACKAGE>").unwrap()
        + method_start
        + "    </AR-PACKAGE>\n".len();
    let unreferenced_method = format!("{}{}", &SOURCE[..props_start], &SOURCE[props_end..]);
    assert!(
        import_arxml(&unreferenced_method)
            .unwrap_err()
            .reason
            .contains("unreferenced COMPU-METHOD")
    );
    let original = format!(
        "{}{}{}",
        &SOURCE[..props_start],
        &SOURCE[props_end..method_start],
        &SOURCE[method_end..]
    );
    let original = import_arxml(&original).unwrap();
    let updated = import_arxml(SOURCE).unwrap();
    for raw in [0, 1, 2, 255] {
        let f =
            CanFrame::classic_data(CanIdentifier::standard(0x100).unwrap(), &[0, 0, raw]).unwrap();
        let FrameDecodeOutcome::Decoded(before) = original.decode(&f) else {
            panic!()
        };
        let FrameDecodeOutcome::Decoded(after) = updated.decode(&f) else {
            panic!()
        };
        for (a, b) in before.samples().iter().zip(after.samples()) {
            assert_eq!(a.raw_value(), b.raw_value());
            assert_eq!(a.warnings(), b.warnings());
        }
    }
}

#[test]
fn label_length_is_counted_in_utf8_bytes() {
    let exact = modified(
        "<VT>Enable command</VT>",
        &format!("<VT>{}</VT>", "é".repeat(32)),
    );
    assert!(import_arxml(&exact).is_ok());
    let above = modified(
        "<VT>Enable command</VT>",
        &format!("<VT>{}</VT>", "é".repeat(33)),
    );
    assert!(import_arxml(&above).is_err());
}

#[test]
fn invalid_references_and_unrepresentable_or_ambiguous_points_fail() {
    for bad in [
        modified("DEST=\"COMPU-METHOD\"", "DEST=\"SYSTEM-SIGNAL\""),
        modified("/CompuMethods/CommandState", "/CompuMethods/Missing"),
        modified(
            "<CATEGORY>TEXTTABLE</CATEGORY>",
            "<CATEGORY>BITFIELD_TEXTTABLE</CATEGORY>",
        ),
        modified(
            "<LOWER-LIMIT INTERVAL-TYPE=\"CLOSED\">1</LOWER-LIMIT>",
            "<LOWER-LIMIT INTERVAL-TYPE=\"OPEN\">1</LOWER-LIMIT>",
        ),
        modified(
            "<UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">1</UPPER-LIMIT>",
            "<UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">2</UPPER-LIMIT>",
        ),
        SOURCE
            .replace(
                "<LOWER-LIMIT INTERVAL-TYPE=\"CLOSED\">1</LOWER-LIMIT>",
                "<LOWER-LIMIT INTERVAL-TYPE=\"CLOSED\">0</LOWER-LIMIT>",
            )
            .replace(
                "<UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">1</UPPER-LIMIT>",
                "<UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">0</UPPER-LIMIT>",
            ),
        SOURCE
            .replace(
                "<LOWER-LIMIT INTERVAL-TYPE=\"CLOSED\">1</LOWER-LIMIT>",
                "<LOWER-LIMIT INTERVAL-TYPE=\"CLOSED\">256</LOWER-LIMIT>",
            )
            .replace(
                "<UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">1</UPPER-LIMIT>",
                "<UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">256</UPPER-LIMIT>",
            ),
        modified("<VT>Enable command</VT>", "<VT></VT>"),
        modified("<VT>Enable command</VT>", "<VT> leading space</VT>"),
        modified(
            "<VT>Enable command</VT>",
            &format!("<VT>{}</VT>", "é".repeat(33)),
        ),
        modified("<VT>Enable command</VT>", "<VT>line&#10;break</VT>"),
        modified(
            "<VT>Enable command</VT>",
            "<VT>Enable command</VT><MASK>1</MASK>",
        ),
    ] {
        assert!(import_arxml(&bad).is_err());
    }
    let orphan = modified(
        "<COMPU-METHOD-REF DEST=\"COMPU-METHOD\">/CompuMethods/CommandState</COMPU-METHOD-REF>",
        "<COMPU-METHOD-REF DEST=\"COMPU-METHOD\">/SystemSignals/Counter</COMPU-METHOD-REF>",
    );
    assert!(import_arxml(&orphan).is_err());
}

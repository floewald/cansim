use cansim_core::{CanFrame, CanIdentifier};
use cansim_definition::{FrameDecodeOutcome, arxml::import_arxml};

const SOURCE: &str = include_str!("../../../examples/arxml/virtual-servo.arxml");

fn document(offset: &str, factor: &str, denominator: &str) -> String {
    SOURCE
        .replace(
            "<COMPU-NUMERATOR><V>0</V><V>1</V></COMPU-NUMERATOR>",
            &format!("<COMPU-NUMERATOR><V>{offset}</V><V>{factor}</V></COMPU-NUMERATOR>"),
        )
        .replace(
            "<COMPU-DENOMINATOR><V>10</V></COMPU-DENOMINATOR>",
            &format!("<COMPU-DENOMINATOR><V>{denominator}</V></COMPU-DENOMINATOR>"),
        )
}

#[test]
fn exact_linear_conversion_preserves_raw_and_reduces_values() {
    for (a, b, d, raw, numer, denom, display) in [
        ("0", "1", "10", 10, 1, 1, "1"),
        ("0", "1", "10", 725, 145, 2, "72.5"),
        ("-40", "2", "10", 10, -2, 1, "-2"),
        ("0", "1", "3", 1, 1, 3, "1/3"),
        ("-1", "1", "3", 0, -1, 3, "-1/3"),
        ("-1", "1", "3", 1, 0, 1, "0"),
        (
            "1000000",
            "1000000",
            "1",
            65535,
            65536000000,
            1,
            "65536000000",
        ),
        ("0", "1", "524288", 1, 1, 524288, "0.0000019073486328125"),
        ("0", "1", "10", 1500, 150, 1, "150"),
    ] {
        let definition = import_arxml(&document(a, b, d)).unwrap();
        let signal = &definition.channels()[0]
            .messages()
            .iter()
            .find(|m| m.name() == "ServoStatus")
            .unwrap()
            .signals()[0];
        let conversion = signal.conversion().unwrap();
        assert_eq!(conversion.offset_numerator().to_string(), a);
        assert_eq!(conversion.factor_numerator().to_string(), b);
        assert_eq!(conversion.denominator().to_string(), d);
        assert_eq!(conversion.unit(), Some("%"));
        let [lo, hi] = (raw as u16).to_le_bytes();
        let frame = CanFrame::classic_data(
            CanIdentifier::standard(0x101).unwrap(),
            &[lo, hi, 0, 0, 0, 0, 0, 0],
        )
        .unwrap();
        let FrameDecodeOutcome::Decoded(message) = definition.decode(&frame) else {
            panic!()
        };
        let sample = &message.samples()[0];
        assert_eq!(sample.raw_value(), raw);
        assert!(sample.warnings().is_empty());
        let physical = sample.physical_value().unwrap();
        assert_eq!(
            (
                physical.numerator(),
                physical.denominator(),
                physical.display()
            ),
            (numer, denom, display)
        );
    }
}

#[test]
fn malformed_linear_content_is_rejected() {
    let valid = document("-40", "2", "10");
    for bad in [
        valid.replace("<V>-40</V>", "<V>-40.0</V>"),
        valid.replace("<V>-40</V>", "<V>1000001</V>"),
        valid.replace("<V>2</V>", "<V>1e2</V>"),
        valid.replace("<V>10</V>", "<V>0</V>"),
        valid.replace("<V>10</V>", "<V>-1</V>"),
        valid.replace("<V>10</V>", "<V>1000001</V>"),
        valid.replace("<V>2</V>", ""),
        valid.replace("<V>2</V>", "<V>2</V><V>3</V>"),
        valid.replace(
            "<COMPU-RATIONAL-COEFFS>",
            "<LOWER-LIMIT INTERVAL-TYPE=\"CLOSED\">0</LOWER-LIMIT><COMPU-RATIONAL-COEFFS>",
        ),
        valid.replace("/Units/Percent", "/Units/Missing"),
        valid.replace("DEST=\"UNIT\"", "DEST=\"COMPU-METHOD\""),
        valid.replace(
            "<DISPLAY-NAME>%</DISPLAY-NAME>",
            "<DISPLAY-NAME> bad </DISPLAY-NAME>",
        ),
        valid.replace(
            "<DISPLAY-NAME>%</DISPLAY-NAME>",
            "<DISPLAY-NAME>%</DISPLAY-NAME><FACTOR-SI-TO-UNIT>2</FACTOR-SI-TO-UNIT>",
        ),
    ] {
        assert!(import_arxml(&bad).is_err(), "accepted: {bad}");
    }
}

#[test]
fn fixture_scaling_unit_is_optional_and_no_valid_range_is_inferred() {
    let source = document("0", "1", "10");
    let definition = import_arxml(&source).unwrap();
    let frame = CanFrame::classic_data(
        CanIdentifier::standard(0x101).unwrap(),
        &[0xdc, 0x05, 0, 0, 0, 0, 0, 0],
    )
    .unwrap();
    let FrameDecodeOutcome::Decoded(message) = definition.decode(&frame) else {
        panic!()
    };
    assert_eq!(message.samples()[0].raw_value(), 1500);
    assert_eq!(
        message.samples()[0].physical_value().unwrap().display(),
        "150"
    );
    assert_eq!(
        message.samples()[0].physical_value().unwrap().unit(),
        Some("%")
    );
    assert!(message.samples()[0].warnings().is_empty());
    assert!(message.samples()[1].physical_value().is_none());

    let no_ref = source.replace(
        "          <UNIT-REF DEST=\"UNIT\">/Units/Percent</UNIT-REF>\n",
        "",
    );
    assert!(
        import_arxml(&no_ref)
            .unwrap_err()
            .reason
            .contains("unreferenced UNIT")
    );
    let package_start = no_ref
        .find("    <AR-PACKAGE>\n      <SHORT-NAME>Units</SHORT-NAME>")
        .unwrap();
    let package_end = package_start
        + no_ref[package_start..].find("    </AR-PACKAGE>\n").unwrap()
        + "    </AR-PACKAGE>\n".len();
    let mut no_unit = no_ref;
    no_unit.replace_range(package_start..package_end, "");
    let definition = import_arxml(&no_unit).unwrap();
    let FrameDecodeOutcome::Decoded(message) = definition.decode(&frame) else {
        panic!()
    };
    assert_eq!(message.samples()[0].physical_value().unwrap().unit(), None);
}

#[test]
fn unit_and_scale_shape_boundaries_fail_closed() {
    let doc = document("0", "1", "10");
    assert!(
        import_arxml(&doc.replace(
            "<DISPLAY-NAME>%</DISPLAY-NAME>",
            &format!("<DISPLAY-NAME>{}</DISPLAY-NAME>", "é".repeat(16))
        ))
        .is_ok()
    );
    assert!(
        import_arxml(&doc.replace(
            "<DISPLAY-NAME>%</DISPLAY-NAME>",
            &format!("<DISPLAY-NAME>{}</DISPLAY-NAME>", "é".repeat(17))
        ))
        .is_err()
    );
    for bad in [
        doc.replace("<DISPLAY-NAME>%</DISPLAY-NAME>", "<DISPLAY-NAME></DISPLAY-NAME>"),
        doc.replace("<DISPLAY-NAME>%</DISPLAY-NAME>", "<DISPLAY-NAME>%&#10;</DISPLAY-NAME>"),
        doc.replace("<UNIT-REF DEST=\"UNIT\">/Units/Percent</UNIT-REF>", "<UNIT-REF DEST=\"UNIT\">/Units/Percent</UNIT-REF><UNIT-REF DEST=\"UNIT\">/Units/Percent</UNIT-REF>"),
        doc.replace("</COMPU-RATIONAL-COEFFS>", "</COMPU-RATIONAL-COEFFS><COMPU-RATIONAL-COEFFS><COMPU-NUMERATOR><V>0</V><V>1</V></COMPU-NUMERATOR><COMPU-DENOMINATOR><V>1</V></COMPU-DENOMINATOR></COMPU-RATIONAL-COEFFS>"),
        doc.replace("</COMPU-SCALE></COMPU-SCALES>", "</COMPU-SCALE><COMPU-SCALE/></COMPU-SCALES>"),
        doc.replace("<SHORT-NAME>Percent</SHORT-NAME>", "<SHORT-NAME>Percent</SHORT-NAME><SHORT-NAME>Percent</SHORT-NAME>"),
        doc.replace("<V>1</V>", "<V>+1</V>"),
    ] { assert!(import_arxml(&bad).is_err()); }
}

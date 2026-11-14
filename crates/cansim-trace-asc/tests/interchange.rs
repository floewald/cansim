use cansim_application::{export_can_trace, inspect_can_trace};
use cansim_core::{CanFrameForm, CanIdentifierFormat};
use cansim_trace_asc::AscCodec;
const SOURCE: &str = include_str!("fixtures/python-can-4.6.1.asc");

#[test]
fn independent_writer_import_and_native_export_preserve_frame_semantics() {
    let report = inspect_can_trace(&AscCodec, SOURCE).unwrap();
    assert_eq!(report.records.len(), 5);
    assert_eq!(report.records[1].frame.form(), CanFrameForm::ClassicRemote);
    assert_eq!(
        report.records[1].frame.identifier().format(),
        CanIdentifierFormat::Extended
    );
    assert_eq!(report.records[3].at_ns, 1_234_567_000);
    assert_eq!(report.records[3].frame.payload().unwrap().len(), 64);
    assert_eq!(report.records[3].channel, 2);
    assert_eq!(report.records[3].source.text_line(), Some(9));
    assert_eq!(report.source_digest.len(), 64);
    assert!(export_can_trace(&AscCodec, SOURCE, false).is_err());
    let export = export_can_trace(&AscCodec, SOURCE, true).unwrap();
    let reopened = inspect_can_trace(&AscCodec, &export.document).unwrap();
    for (a, b) in report.records.iter().zip(&reopened.records) {
        assert_eq!(
            (a.at_ns, a.channel, a.direction, &a.frame),
            (b.at_ns, b.channel, b.direction, &b.frame)
        );
    }
    assert!(!export.losses.is_empty());
    assert!(export.synthetic_metadata);
}

#[test]
fn malformed_near_misses_never_silently_disappear() {
    for bad in [
        SOURCE.replace("timestamps absolute", "timestamps relative"),
        SOURCE.replace("base hex", "base dec"),
        SOURCE.replace("101             Rx", "801             Rx"),
        SOURCE.replace("d 8 00", "d 7 00"),
        SOURCE.replace("0 1 9 12", "0 1 8 12"),
        SOURCE.replace("5000", "7000"),
        SOURCE.replace("5000", "1000"),
        SOURCE.replace("5000", "D000"),
        SOURCE.replace("0.100000", "-0.100000"),
        SOURCE.replace("0.100000", "0.1000001"),
        SOURCE.replace("0.100000", "9999999999999999999999.1"),
        SOURCE.replace("0.100000", "2.100000"),
        SOURCE.replace("End TriggerBlock", ""),
        SOURCE.replace("End TriggerBlock", "0.2 1 ErrorFrame\nEnd TriggerBlock"),
        SOURCE.replace("End TriggerBlock", "End TriggerBlock\n0.3 1 101 Rx d 0"),
    ] {
        assert!(
            inspect_can_trace(&AscCodec, &bad).is_err(),
            "accepted {bad}"
        );
    }
}

#[test]
fn zero_length_fd_is_data_and_source_limits_are_enforced() {
    let source = "date Thu Jan 01 00:00:00.000 1970\nbase hex timestamps absolute\ninternal events logged\nBegin Triggerblock Thu Jan 01 00:00:00.000 1970\n0.000000 Start of measurement\n0.000000 CANFD 1 Rx 0 0 0 0 0 0 0 1000 0 0 0 0 0\nEnd TriggerBlock\n";
    let report = inspect_can_trace(&AscCodec, source).unwrap();
    assert_eq!(report.records[0].frame.form(), CanFrameForm::FdData);
    assert_eq!(report.records[0].frame.payload(), Some(&[][..]));
    let out = export_can_trace(&AscCodec, source, true).unwrap();
    assert_eq!(
        inspect_can_trace(&AscCodec, &out.document).unwrap().records[0].frame,
        report.records[0].frame
    );
    assert!(inspect_can_trace(&AscCodec, &source.replace("Rx 0", "Rx r")).is_err());
    assert!(inspect_can_trace(&AscCodec, &" ".repeat(32769)).is_err());
    assert!(
        inspect_can_trace(
            &AscCodec,
            &source.replace(
                "End TriggerBlock",
                &format!("{}End TriggerBlock", "0.000000 1 0 Rx d 0\n".repeat(64))
            )
        )
        .is_err()
    );
}

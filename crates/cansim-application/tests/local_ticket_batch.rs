use cansim_application::{TicketComparison, TicketVerdict, compare_local_ticket_named};

const CASES: [&str; 7] = [
    "missing",
    "at_deadline",
    "wrong_bus",
    "extended_id",
    "wrong_form",
    "wrong_length",
    "evidence_gap",
];

#[test]
fn comparison_keeps_order_original_reports_and_unknown_evidence() {
    let report = compare_local_ticket_named("faulty", "corrected", &CASES).unwrap();
    assert_eq!(
        report,
        compare_local_ticket_named("faulty", "corrected", &CASES).unwrap()
    );
    assert_eq!(report.rows.len(), 7);
    for (case, row) in CASES.iter().zip(&report.rows) {
        assert_eq!(
            row.baseline,
            cansim_application::run_local_ticket_named("faulty", case).unwrap()
        );
        assert_eq!(
            row.candidate,
            cansim_application::run_local_ticket_named("corrected", case).unwrap()
        );
    }
    assert_eq!(report.rows[0].comparison, TicketComparison::Improvement);
    assert_eq!(report.rows[1].comparison, TicketComparison::UnchangedPass);
    assert_eq!(report.rows[6].comparison, TicketComparison::Inconclusive);
    assert_eq!(
        report.rows[6].candidate.verdict,
        TicketVerdict::Inconclusive
    );
    let reverse =
        compare_local_ticket_named("corrected", "faulty", &["evidence_gap", "missing"]).unwrap();
    assert_eq!(reverse.rows[0].comparison, TicketComparison::Inconclusive);
    assert_eq!(reverse.rows[1].comparison, TicketComparison::Regression);
    let same = compare_local_ticket_named("faulty", "faulty", &["missing", "at_deadline"]).unwrap();
    assert_eq!(same.rows[0].comparison, TicketComparison::UnchangedFail);
    assert_eq!(same.rows[1].comparison, TicketComparison::UnchangedPass);
}

#[test]
fn invalid_selection_is_refused_as_a_whole() {
    for cases in [
        vec![],
        vec!["missing", "missing"],
        vec!["missing", "unknown"],
        vec!["missing"; 8],
    ] {
        assert!(compare_local_ticket_named("faulty", "corrected", &cases).is_err());
    }
    for (baseline, candidate) in [("unknown", "corrected"), ("faulty", "unknown")] {
        assert!(compare_local_ticket_named(baseline, candidate, &["missing"]).is_err());
    }
}

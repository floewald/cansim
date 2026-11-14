use cansim_application::{TicketCase, TicketModel, TicketVerdict, run_local_ticket};

#[test]
fn faulty_and_corrected_models_have_independent_verdicts_and_preserve_last_value() {
    let failed = run_local_ticket(TicketModel::Faulty, TicketCase::Missing).unwrap();
    let passed = run_local_ticket(TicketModel::Corrected, TicketCase::Missing).unwrap();
    assert_eq!(failed.verdict, TicketVerdict::Fail);
    assert_eq!(passed.verdict, TicketVerdict::Pass);
    let at_deadline = |r: &cansim_application::LocalTicketReport| {
        r.evaluations
            .iter()
            .find(|e| e.at_ns == 500_000_000)
            .unwrap()
            .clone()
    };
    assert!(at_deadline(&failed).healthy);
    assert!(!at_deadline(&passed).healthy);
    assert_eq!(at_deadline(&passed).last_value, Some(10));
    assert_eq!(passed.frames.len(), 8);
    assert_eq!(passed.frames.iter().filter(|f| f.delivered).count(), 3);
    assert_eq!(passed.frames.iter().filter(|f| f.accepted).count(), 3);
    assert_eq!(
        passed,
        run_local_ticket(TicketModel::Corrected, TicketCase::Missing).unwrap()
    );
    assert!(!passed.definition_digest.is_empty());
    assert_eq!(passed.implementation_digest.len(), 64);
    assert!(passed.frames.iter().all(|f| f.sequence > 0));
}

#[test]
fn exact_deadline_arrival_refreshes_but_near_misses_do_not() {
    for case in [
        TicketCase::AtDeadline,
        TicketCase::WrongBus,
        TicketCase::ExtendedId,
        TicketCase::WrongForm,
        TicketCase::WrongLength,
    ] {
        let report = run_local_ticket(TicketModel::Corrected, case).unwrap();
        assert_eq!(report.verdict, TicketVerdict::Pass, "{case:?}");
        let check = report
            .evaluations
            .iter()
            .find(|e| e.at_ns == 500_000_000)
            .unwrap();
        assert_eq!(check.healthy, case == TicketCase::AtDeadline);
        let at = report
            .frames
            .iter()
            .find(|f| f.at_ns == 500_000_000)
            .unwrap();
        assert!(at.delivered);
        assert_eq!(at.accepted, case == TicketCase::AtDeadline);
    }
}

#[test]
fn missing_evidence_cannot_establish_pass_or_failure() {
    for model in [TicketModel::Faulty, TicketModel::Corrected] {
        let report = run_local_ticket(model, TicketCase::EvidenceGap).unwrap();
        assert_eq!(report.verdict, TicketVerdict::Inconclusive);
        assert!(!report.evidence_complete);
        assert!(
            report
                .frames
                .iter()
                .all(|f| f.at_ns < 400_000_000 || f.at_ns > 600_000_000)
        );
    }
}

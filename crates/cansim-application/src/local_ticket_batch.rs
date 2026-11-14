//! Finite comparisons of owned profiles, not historical builds or live sessions.
use crate::local_ticket::{parse_ticket_case, parse_ticket_model};
use crate::{LocalTicketReport, TicketVerdict, run_local_ticket};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketComparison {
    Regression,
    Improvement,
    UnchangedPass,
    UnchangedFail,
    Inconclusive,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketComparisonRow {
    pub baseline: LocalTicketReport,
    pub candidate: LocalTicketReport,
    pub comparison: TicketComparison,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalTicketBatch {
    pub rows: Vec<TicketComparisonRow>,
}

pub fn compare_local_ticket_named(
    baseline: &str,
    candidate: &str,
    cases: &[&str],
) -> Result<LocalTicketBatch, String> {
    let baseline = parse_ticket_model(baseline)?;
    let candidate = parse_ticket_model(candidate)?;
    if cases.is_empty() || cases.len() > 7 {
        return Err("select 1–7 unique LOCAL-001 cases".into());
    }
    // Validate the entire selection before executing either side; no partial
    // batch or silent duplicate/retry can make a comparison look healthier.
    let mut selected = Vec::with_capacity(cases.len());
    for case in cases {
        let case = parse_ticket_case(case)?;
        if selected.contains(&case) {
            return Err("duplicate LOCAL-001 case".into());
        }
        selected.push(case);
    }
    let mut rows = Vec::with_capacity(selected.len());
    for case in selected {
        let baseline = run_local_ticket(baseline, case)?;
        let candidate = run_local_ticket(candidate, case)?;
        let comparison = match (baseline.verdict, candidate.verdict) {
            (TicketVerdict::Inconclusive, _) | (_, TicketVerdict::Inconclusive) => {
                TicketComparison::Inconclusive
            }
            (TicketVerdict::Pass, TicketVerdict::Fail) => TicketComparison::Regression,
            (TicketVerdict::Fail, TicketVerdict::Pass) => TicketComparison::Improvement,
            (TicketVerdict::Pass, TicketVerdict::Pass) => TicketComparison::UnchangedPass,
            (TicketVerdict::Fail, TicketVerdict::Fail) => TicketComparison::UnchangedFail,
        };
        rows.push(TicketComparisonRow {
            baseline,
            candidate,
            comparison,
        });
    }
    Ok(LocalTicketBatch { rows })
}

//! Declarative regression checks on the existing configured virtual engine.
use crate::{
    ConfiguredNodeMeasurement, ConfiguredNodeObservation, ServoNodeBehavior,
    ServoWorkbenchDefinition,
};
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScenarioStep {
    Send(String),
    Advance(u64),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioAssertion {
    pub id: String,
    pub source: String,
    pub can_id: Option<u16>,
    pub data: Option<Vec<u8>>,
    pub from_ms: u64,
    pub to_ms: u64,
    pub expected: usize,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioCheck {
    pub id: String,
    pub verdict: String,
    pub actual: usize,
    pub expected: usize,
    pub first_sequence: Option<u64>,
    pub last_sequence: Option<u64>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioReport {
    pub verdict: String,
    pub completed_operations: usize,
    pub execution_error: Option<String>,
    pub time_ms: u64,
    pub observations: Vec<ConfiguredNodeObservation>,
    pub checks: Vec<ScenarioCheck>,
}
pub fn validate_configured_scenario(
    bench: &ServoWorkbenchDefinition,
    steps: &[ScenarioStep],
    checks: &[ScenarioAssertion],
) -> Result<(), String> {
    if bench.spec().version == 4 {
        return Err("version 4 configured-node scenarios are not supported".into());
    }
    if steps.len() > 256 || checks.is_empty() || checks.len() > 32 {
        return Err("scenario needs at most 256 operations and 1..32 assertions".into());
    }
    let mut duration = 0;
    for step in steps {
        match step {
            ScenarioStep::Send(id)
                if !bench
                    .spec()
                    .nodes
                    .iter()
                    .any(|n| n.id == *id && n.behavior == ServoNodeBehavior::OnDemand) =>
            {
                return Err("stimulus requires an on-demand node".into());
            }
            ScenarioStep::Advance(ms) if *ms > 1000 => return Err("advance exceeds 1000 ms".into()),
            ScenarioStep::Advance(ms) => duration += ms,
            _ => (),
        }
    }
    let mut ids = std::collections::BTreeSet::new();
    for c in checks {
        if c.id.is_empty()
            || c.id.len() > 64
            || !c
                .id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
            || !ids.insert(&c.id)
            || !bench.spec().nodes.iter().any(|n| n.id == c.source)
            || c.from_ms > c.to_ms
            || c.to_ms > duration
            || c.expected > 1024
            || c.can_id.is_some_and(|id| id > 0x7ff)
            || c.data.as_ref().is_some_and(|d| d.len() > 8)
        {
            return Err(
                "invalid assertion identity, source, window, count or Classic frame filter".into(),
            );
        }
    }
    Ok(())
}
pub fn run_configured_scenario(
    bench: &ServoWorkbenchDefinition,
    steps: &[ScenarioStep],
    assertions: &[ScenarioAssertion],
) -> Result<ScenarioReport, String> {
    // Validate the whole recipe first: a late typo must not create a partial run.
    validate_configured_scenario(bench, steps, assertions)?;
    let mut engine = ConfiguredNodeMeasurement::start(bench)?;
    let mut completed = 0;
    let mut error = None;
    for (i, step) in steps.iter().enumerate() {
        let result = match step {
            ScenarioStep::Send(id) => engine.send(id),
            ScenarioStep::Advance(ms) => engine.advance_ms(*ms),
        };
        if let Err(e) = result {
            error = Some(format!("operation {i}: {e}"));
            break;
        }
        completed += 1;
    }
    engine.stop();
    let report = engine.report();
    let checks: Vec<_> = assertions
        .iter()
        .map(|c| {
            let matching: Vec<_> = report
                .observations
                .iter()
                .filter(|o| {
                    o.source == c.source
                        && o.time_ns >= c.from_ms * 1_000_000
                        && o.time_ns <= c.to_ms * 1_000_000
                        && c.can_id.is_none_or(|id| id == o.can_id)
                        && c.data.as_ref().is_none_or(|d| *d == o.data)
                })
                .collect();
            ScenarioCheck {
                id: c.id.clone(),
                verdict: if error.is_some() {
                    "inconclusive"
                } else if matching.len() == c.expected {
                    "pass"
                } else {
                    "fail"
                }
                .into(),
                actual: matching.len(),
                expected: c.expected,
                first_sequence: matching.first().map(|o| o.sequence),
                last_sequence: matching.last().map(|o| o.sequence),
            }
        })
        .collect();
    let verdict = if error.is_some() {
        "inconclusive"
    } else if checks.iter().any(|c| c.verdict == "fail") {
        "fail"
    } else {
        "pass"
    };
    Ok(ScenarioReport {
        verdict: verdict.into(),
        completed_operations: completed,
        execution_error: error,
        time_ms: report.time_ms,
        observations: report.observations,
        checks,
    })
}

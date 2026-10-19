use cansim_physical::recording_size::{
    RecordingAppendDecision as Decision, RecordingByteUsage as Usage,
    RecordingSizePolicy as Policy, RecordingSizePolicyError as Error,
    RecordingSizeStopReason as Stop, TraceByteOverhead as Overhead, TraceLimitBehavior as Behavior,
};

const OVERHEAD: Overhead = Overhead {
    opening_bytes: 10,
    closing_reserve_bytes: 10,
};

fn policy(trace: u64, run: u64, behavior: Behavior) -> Policy {
    Policy::new(trace, run, behavior).unwrap()
}

#[test]
fn explicit_limits_validate_without_imposing_a_production_default() {
    assert_eq!(
        Policy::new(0, 100, Behavior::StopRecording),
        Err(Error::ZeroLimit)
    );
    assert_eq!(
        Policy::new(100, 0, Behavior::StopRecording),
        Err(Error::ZeroLimit)
    );
    // A stricter run budget is useful; max trace size is a ceiling, not a promise.
    let p = policy(100, 40, Behavior::ContinueLinkedTrace);
    assert_eq!(p.max_trace_bytes(), 100);
    assert_eq!(p.max_run_bytes(), 40);
    assert_eq!(p.trace_limit_behavior(), Behavior::ContinueLinkedTrace);
    assert_eq!(
        p.start_usage(OVERHEAD).unwrap(),
        Usage {
            trace_bytes: 10,
            run_bytes: 10
        }
    );
}

#[test]
fn minimum_structure_must_fit_both_budgets_before_opening_storage() {
    assert_eq!(
        policy(19, 100, Behavior::StopRecording).start_usage(OVERHEAD),
        Err(Error::LimitTooSmall)
    );
    assert_eq!(
        policy(100, 19, Behavior::StopRecording).start_usage(OVERHEAD),
        Err(Error::LimitTooSmall)
    );
    assert!(
        policy(20, 20, Behavior::StopRecording)
            .start_usage(OVERHEAD)
            .is_ok()
    );
    for overhead in [
        Overhead {
            opening_bytes: 0,
            ..OVERHEAD
        },
        Overhead {
            closing_reserve_bytes: 0,
            ..OVERHEAD
        },
    ] {
        assert_eq!(
            policy(100, 100, Behavior::StopRecording).start_usage(overhead),
            Err(Error::InvalidOverhead)
        );
    }
}

#[test]
fn exact_fit_includes_the_current_trace_closure_reserve() {
    let p = policy(100, 1000, Behavior::StopRecording);
    let usage = Usage {
        trace_bytes: 20,
        run_bytes: 20,
    };
    assert_eq!(
        p.assess_append(usage, 70, OVERHEAD),
        Ok(Decision::AppendHere)
    );
    assert_eq!(
        p.assess_append(usage, 71, OVERHEAD),
        Ok(Decision::Stop(Stop::TraceSizeLimit))
    );
    assert_eq!(
        usage,
        Usage {
            trace_bytes: 20,
            run_bytes: 20
        }
    );
}

#[test]
fn encoded_append_cost_includes_chunk_and_index_metadata() {
    let p = policy(100, 1000, Behavior::StopRecording);
    let usage = Usage {
        trace_bytes: 20,
        run_bytes: 20,
    };
    let payload = 68;
    assert_eq!(
        p.assess_append(usage, payload + 2, OVERHEAD),
        Ok(Decision::AppendHere)
    );
    assert_eq!(
        p.assess_append(usage, payload + 3, OVERHEAD),
        Ok(Decision::Stop(Stop::TraceSizeLimit))
    );
}

#[test]
fn linked_trace_budget_includes_both_closures_and_new_opening() {
    let usage = Usage {
        trace_bytes: 90,
        run_bytes: 180,
    };
    // 180 already written + old closure10 + new opening10 + entry1 + reserve10.
    assert_eq!(
        policy(100, 211, Behavior::ContinueLinkedTrace).assess_append(usage, 1, OVERHEAD),
        Ok(Decision::ContinueLinkedTrace)
    );
    assert_eq!(
        policy(100, 210, Behavior::ContinueLinkedTrace).assess_append(usage, 1, OVERHEAD),
        Ok(Decision::Stop(Stop::TotalRunBudget))
    );
    assert_eq!(
        policy(100, 1000, Behavior::StopRecording).assess_append(usage, 1, OVERHEAD),
        Ok(Decision::Stop(Stop::TraceSizeLimit))
    );
}

#[test]
fn total_budget_can_stop_before_the_trace_limit() {
    let usage = Usage {
        trace_bytes: 20,
        run_bytes: 70,
    };
    assert_eq!(
        policy(100, 100, Behavior::ContinueLinkedTrace).assess_append(usage, 20, OVERHEAD),
        Ok(Decision::AppendHere)
    );
    assert_eq!(
        policy(100, 99, Behavior::ContinueLinkedTrace).assess_append(usage, 20, OVERHEAD),
        Ok(Decision::Stop(Stop::TotalRunBudget))
    );
}

#[test]
fn oversized_entry_does_not_select_an_endless_empty_rotation() {
    let p = policy(100, 1000, Behavior::ContinueLinkedTrace);
    let usage = p.start_usage(OVERHEAD).unwrap();
    assert_eq!(
        p.assess_append(usage, 80, OVERHEAD),
        Ok(Decision::AppendHere)
    );
    assert_eq!(
        p.assess_append(usage, 81, OVERHEAD),
        Err(Error::EntryTooLarge)
    );
    assert_eq!(p.assess_append(usage, 0, OVERHEAD), Err(Error::EmptyEntry));
}

#[test]
fn invalid_accounting_is_not_a_successful_append_or_clean_stop() {
    let p = policy(100, 200, Behavior::ContinueLinkedTrace);
    for usage in [
        Usage {
            trace_bytes: 9,
            run_bytes: 10,
        },
        Usage {
            trace_bytes: 20,
            run_bytes: 19,
        },
        Usage {
            trace_bytes: 91,
            run_bytes: 91,
        },
        Usage {
            trace_bytes: 20,
            run_bytes: 191,
        },
    ] {
        assert_eq!(
            p.assess_append(usage, 1, OVERHEAD),
            Err(Error::InvalidUsage)
        );
    }
}

#[test]
fn u64_boundary_costs_cannot_wrap_into_an_allowed_append() {
    let p = policy(u64::MAX, u64::MAX, Behavior::ContinueLinkedTrace);
    let usage = Usage {
        trace_bytes: u64::MAX - 10,
        run_bytes: u64::MAX - 10,
    };
    assert_eq!(
        p.assess_append(usage, 1, OVERHEAD),
        Ok(Decision::Stop(Stop::TotalRunBudget))
    );
    assert_eq!(
        p.assess_append(p.start_usage(OVERHEAD).unwrap(), u64::MAX, OVERHEAD),
        Err(Error::EntryTooLarge)
    );
    assert_eq!(
        p.start_usage(Overhead {
            opening_bytes: u64::MAX,
            closing_reserve_bytes: 1
        }),
        Err(Error::LimitTooSmall)
    );
}

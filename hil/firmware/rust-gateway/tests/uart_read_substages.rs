use cansim_rust_gateway_experiment::uart_read_substages::{ReadOutcome, read_one};

#[test]
fn first_pass_success_never_issues_timed_read() {
    let mut calls = vec![];
    let result = read_one(10, |stage, ticks, byte| {
        calls.push((stage, ticks));
        *byte = 0xa5;
        1
    });
    assert_eq!(result, ReadOutcome::Byte(0xa5));
    assert_eq!(calls, vec![(11, 0)]);
}

#[test]
fn empty_or_negative_nonblocking_retries_only_if_timeout_nonzero() {
    for first in [0, -1] {
        let mut calls = vec![];
        let result = read_one(10, |stage, ticks, byte| {
            calls.push((stage, ticks));
            if stage == 11 {
                first
            } else {
                *byte = 0x42;
                1
            }
        });
        assert_eq!(result, ReadOutcome::Byte(0x42));
        assert_eq!(calls, vec![(11, 0), (12, 10)]);
        let mut calls = vec![];
        assert_eq!(
            read_one(0, |stage, ticks, _| {
                calls.push((stage, ticks));
                first
            }),
            ReadOutcome::Timeout
        );
        assert_eq!(calls, vec![(11, 0)]);
    }
}

#[test]
fn timeout_in_second_call_is_not_a_byte_or_an_extra_retry() {
    for timeout in [0, -1] {
        let mut count = 0;
        assert_eq!(
            read_one(10, |_stage, _ticks, _| {
                count += 1;
                timeout
            }),
            ReadOutcome::Timeout
        );
        assert_eq!(count, 2);
    }
}

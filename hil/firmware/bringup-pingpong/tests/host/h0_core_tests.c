#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "h0/command.h"
#include "h0/protocol.h"
#include "h0/runner.h"

static h0_runner_actions_t dispatch(
    h0_runner_t *runner,
    h0_runner_event_kind_t kind,
    uint64_t now_ms,
    const h0_can_frame_t *frame
) {
    const h0_runner_event_t event = {
        .kind = kind,
        .now_ms = now_ms,
        .received_frame = frame,
    };
    h0_runner_actions_t actions;
    h0_runner_handle_event(runner, &event, &actions);
    return actions;
}

static void assert_frame_equals(
    const h0_can_frame_t *frame,
    uint32_t identifier,
    uint8_t marker,
    uint8_t sequence
) {
    assert(frame->identifier == identifier);
    assert(!frame->is_extended);
    assert(!frame->is_remote);
    assert(frame->dlc == H0_FRAME_DLC);
    assert(frame->data[0] == marker);
    assert(frame->data[1] == H0_PROTOCOL_VERSION);
    assert(frame->data[2] == sequence);
    assert(frame->data[3] == (uint8_t)(sequence ^ 0xFFU));
}

static void test_protocol_requires_the_full_can_identity(void) {
    h0_can_frame_t ping;
    h0_make_ping(7, &ping);
    assert_frame_equals(&ping, H0_PING_IDENTIFIER, H0_PING_MARKER, 7);

    uint8_t sequence = 0;
    assert(h0_decode_exact_ping(&ping, &sequence));
    assert(sequence == 7);

    h0_can_frame_t near_miss = ping;
    near_miss.is_extended = true;
    assert(!h0_decode_exact_ping(&near_miss, NULL));
    near_miss = ping;
    near_miss.identifier = H0_PING_IDENTIFIER + 1U;
    assert(!h0_decode_exact_ping(&near_miss, NULL));
    near_miss = ping;
    near_miss.is_remote = true;
    assert(!h0_decode_exact_ping(&near_miss, NULL));
    near_miss = ping;
    near_miss.dlc = 3;
    assert(!h0_decode_exact_ping(&near_miss, NULL));
    near_miss = ping;
    near_miss.data[0] = H0_PONG_MARKER;
    assert(!h0_decode_exact_ping(&near_miss, NULL));
    near_miss = ping;
    near_miss.data[1] = H0_PROTOCOL_VERSION + 1U;
    assert(!h0_decode_exact_ping(&near_miss, NULL));
    near_miss = ping;
    near_miss.data[3] ^= 1U;
    assert(!h0_decode_exact_ping(&near_miss, NULL));
}

static void test_console_accepts_only_start_three(void) {
    assert(h0_parse_console_command("start 3") == H0_CONSOLE_COMMAND_START_THREE);
    assert(h0_parse_console_command("start 3\r\n") == H0_CONSOLE_COMMAND_START_THREE);
    assert(h0_parse_console_command("start 2") == H0_CONSOLE_COMMAND_INVALID);
    assert(h0_parse_console_command(" send 0x7a0") == H0_CONSOLE_COMMAND_INVALID);
    assert(h0_parse_console_command("start 3 extra") == H0_CONSOLE_COMMAND_INVALID);
}

static void test_ping_boots_without_a_send(void) {
    h0_runner_t runner;
    h0_runner_init(&runner, H0_ROLE_BENCH_PING);

    const h0_runner_actions_t time_actions = dispatch(
        &runner,
        H0_RUNNER_EVENT_TIME_ADVANCED,
        10000,
        NULL
    );
    assert(!time_actions.send_frame);
    assert(runner.state == H0_RUNNER_IDLE);
}

static void test_ping_latches_an_early_pong_and_enforces_the_interval(void) {
    h0_runner_t runner;
    h0_runner_init(&runner, H0_ROLE_BENCH_PING);

    h0_runner_actions_t actions = dispatch(
        &runner,
        H0_RUNNER_EVENT_START_THREE,
        0,
        NULL
    );
    assert(actions.send_frame);
    assert_frame_equals(&actions.frame, H0_PING_IDENTIFIER, H0_PING_MARKER, 0);
    assert(runner.state == H0_RUNNER_TX_QUEUED);

    h0_can_frame_t early_pong;
    h0_make_pong(0, &early_pong);
    actions = dispatch(&runner, H0_RUNNER_EVENT_RX_FRAME, 4, &early_pong);
    assert(!actions.send_frame);
    assert(!actions.log_pass);
    assert(runner.early_matching_pong);

    actions = dispatch(&runner, H0_RUNNER_EVENT_TX_SUCCESS, 10, NULL);
    assert(actions.log_pass);
    assert(actions.pass_sequence == 0);
    assert(runner.state == H0_RUNNER_WAITING_FOR_NEXT_PING);

    actions = dispatch(&runner, H0_RUNNER_EVENT_TIME_ADVANCED, 1009, NULL);
    assert(!actions.send_frame);
    actions = dispatch(&runner, H0_RUNNER_EVENT_TIME_ADVANCED, 1010, NULL);
    assert(actions.send_frame);
    assert_frame_equals(&actions.frame, H0_PING_IDENTIFIER, H0_PING_MARKER, 1);
    actions = dispatch(&runner, H0_RUNNER_EVENT_TIME_ADVANCED, 1010, NULL);
    assert(!actions.send_frame);
}

static void test_ping_completes_exactly_three_exchanges(void) {
    h0_runner_t runner;
    h0_runner_init(&runner, H0_ROLE_BENCH_PING);
    h0_runner_actions_t actions = dispatch(&runner, H0_RUNNER_EVENT_START_THREE, 0, NULL);
    assert(actions.send_frame);

    for (uint8_t sequence = 0; sequence < H0_RUN_PING_COUNT; ++sequence) {
        const uint64_t tx_success_ms = (uint64_t)sequence * 1100U;
        actions = dispatch(&runner, H0_RUNNER_EVENT_TX_SUCCESS, tx_success_ms, NULL);
        assert(!actions.send_frame);

        h0_can_frame_t pong;
        h0_make_pong(sequence, &pong);
        actions = dispatch(&runner, H0_RUNNER_EVENT_RX_FRAME, tx_success_ms + 1U, &pong);
        assert(actions.log_pass);
        assert(actions.pass_sequence == sequence);

        if (sequence + 1U < H0_RUN_PING_COUNT) {
            actions = dispatch(
                &runner,
                H0_RUNNER_EVENT_TIME_ADVANCED,
                tx_success_ms + H0_PING_INTERVAL_MS,
                NULL
            );
            assert(actions.send_frame);
            assert_frame_equals(
                &actions.frame,
                H0_PING_IDENTIFIER,
                H0_PING_MARKER,
                (uint8_t)(sequence + 1U)
            );
        }
    }

    assert(runner.state == H0_RUNNER_COMPLETE);
    actions = dispatch(&runner, H0_RUNNER_EVENT_TIME_ADVANCED, 100000, NULL);
    assert(!actions.send_frame);
}

static void test_ping_tx_outcome_has_a_strict_deadline(void) {
    h0_runner_t runner;
    h0_runner_init(&runner, H0_ROLE_BENCH_PING);
    h0_runner_actions_t actions = dispatch(&runner, H0_RUNNER_EVENT_START_THREE, 0, NULL);
    assert(actions.send_frame);

    actions = dispatch(
        &runner,
        H0_RUNNER_EVENT_START_THREE,
        H0_TX_OUTCOME_TIMEOUT_MS - 1U,
        NULL
    );
    assert(actions.log_start_rejected);

    actions = dispatch(
        &runner,
        H0_RUNNER_EVENT_TIME_ADVANCED,
        H0_TX_OUTCOME_TIMEOUT_MS - 1U,
        NULL
    );
    assert(!actions.log_halt);
    actions = dispatch(
        &runner,
        H0_RUNNER_EVENT_TIME_ADVANCED,
        H0_TX_OUTCOME_TIMEOUT_MS,
        NULL
    );
    assert(actions.log_halt);
    assert(actions.halt_reason == H0_HALT_TX_OUTCOME_TIMEOUT);
    assert(runner.state == H0_RUNNER_HALTED);

    actions = dispatch(
        &runner,
        H0_RUNNER_EVENT_START_THREE,
        H0_TX_OUTCOME_TIMEOUT_MS + 1U,
        NULL
    );
    assert(!actions.send_frame);
    assert(actions.log_start_requires_board_reset);
    assert(
        actions.start_requires_board_reset_reason ==
        H0_HALT_TX_OUTCOME_TIMEOUT
    );
}

static void test_ping_reports_tx_outcome_timeout_for_a_pong_at_that_deadline(void) {
    h0_runner_t runner;
    h0_runner_init(&runner, H0_ROLE_BENCH_PING);
    (void)dispatch(&runner, H0_RUNNER_EVENT_START_THREE, 0, NULL);

    h0_can_frame_t pong;
    h0_make_pong(0, &pong);
    const h0_runner_actions_t actions = dispatch(
        &runner,
        H0_RUNNER_EVENT_RX_FRAME,
        H0_TX_OUTCOME_TIMEOUT_MS,
        &pong
    );
    assert(!actions.log_pass);
    assert(actions.log_halt);
    assert(actions.halt_reason == H0_HALT_TX_OUTCOME_TIMEOUT);
}

static void test_ping_rejects_a_pong_at_the_deadline(void) {
    h0_runner_t runner;
    h0_runner_init(&runner, H0_ROLE_BENCH_PING);
    (void)dispatch(&runner, H0_RUNNER_EVENT_START_THREE, 0, NULL);
    (void)dispatch(&runner, H0_RUNNER_EVENT_TX_SUCCESS, 0, NULL);

    h0_can_frame_t pong;
    h0_make_pong(0, &pong);
    const h0_runner_actions_t actions = dispatch(
        &runner,
        H0_RUNNER_EVENT_RX_FRAME,
        H0_PONG_TIMEOUT_MS,
        &pong
    );
    assert(!actions.log_pass);
    assert(actions.log_halt);
    assert(actions.halt_reason == H0_HALT_PONG_TIMEOUT);
}

static void test_ping_errors_and_unexpected_frames_halt_without_retry(void) {
    h0_runner_t runner;
    h0_runner_init(&runner, H0_ROLE_BENCH_PING);
    (void)dispatch(&runner, H0_RUNNER_EVENT_START_THREE, 0, NULL);
    (void)dispatch(&runner, H0_RUNNER_EVENT_TX_SUCCESS, 0, NULL);
    h0_runner_actions_t actions = dispatch(&runner, H0_RUNNER_EVENT_TX_FAILED, 1, NULL);
    assert(actions.log_halt);
    assert(actions.halt_reason == H0_HALT_TX_FAILED);

    h0_runner_init(&runner, H0_ROLE_BENCH_PING);
    (void)dispatch(&runner, H0_RUNNER_EVENT_START_THREE, 0, NULL);
    actions = dispatch(&runner, H0_RUNNER_EVENT_BUS_ERROR, 1, NULL);
    assert(actions.log_halt);
    assert(actions.halt_reason == H0_HALT_BUS_ERROR);

    h0_runner_init(&runner, H0_ROLE_BENCH_PING);
    (void)dispatch(&runner, H0_RUNNER_EVENT_START_THREE, 0, NULL);
    actions = dispatch(&runner, H0_RUNNER_EVENT_BUS_OFF, 1, NULL);
    assert(actions.log_halt);
    assert(actions.halt_reason == H0_HALT_BUS_OFF);

    h0_runner_init(&runner, H0_ROLE_BENCH_PING);
    (void)dispatch(&runner, H0_RUNNER_EVENT_START_THREE, 0, NULL);
    h0_can_frame_t wrong_frame;
    h0_make_ping(0, &wrong_frame);
    actions = dispatch(&runner, H0_RUNNER_EVENT_RX_FRAME, 1, &wrong_frame);
    assert(actions.log_halt);
    assert(actions.halt_reason == H0_HALT_UNEXPECTED_FRAME);
}

static void test_ping_reruns_use_a_new_sequence_range(void) {
    h0_runner_t runner;
    h0_runner_init(&runner, H0_ROLE_BENCH_PING);
    (void)dispatch(&runner, H0_RUNNER_EVENT_START_THREE, 0, NULL);
    (void)dispatch(&runner, H0_RUNNER_EVENT_TX_SUCCESS, 0, NULL);
    (void)dispatch(&runner, H0_RUNNER_EVENT_TIME_ADVANCED, H0_PONG_TIMEOUT_MS, NULL);

    h0_runner_actions_t actions = dispatch(
        &runner,
        H0_RUNNER_EVENT_START_THREE,
        H0_PONG_TIMEOUT_MS + 1U,
        NULL
    );
    assert(actions.send_frame);
    assert_frame_equals(&actions.frame, H0_PING_IDENTIFIER, H0_PING_MARKER, 3);

    h0_can_frame_t late_old_pong;
    h0_make_pong(0, &late_old_pong);
    actions = dispatch(
        &runner,
        H0_RUNNER_EVENT_RX_FRAME,
        H0_PONG_TIMEOUT_MS + 2U,
        &late_old_pong
    );
    assert(actions.log_halt);
    assert(actions.halt_reason == H0_HALT_UNEXPECTED_FRAME);
}

static void test_pong_responds_only_to_an_exact_ping_and_fault_latches(void) {
    h0_runner_t responder;
    h0_runner_init(&responder, H0_ROLE_BENCH_PONG);

    h0_can_frame_t ping;
    h0_make_ping(42, &ping);
    h0_runner_actions_t actions = dispatch(&responder, H0_RUNNER_EVENT_RX_FRAME, 1, &ping);
    assert(actions.send_frame);
    assert_frame_equals(&actions.frame, H0_PONG_IDENTIFIER, H0_PONG_MARKER, 42);
    assert(responder.state == H0_RUNNER_TX_QUEUED);

    actions = dispatch(&responder, H0_RUNNER_EVENT_TX_SUCCESS, 2, NULL);
    assert(!actions.send_frame);
    assert(responder.state == H0_RUNNER_IDLE);

    ping.is_extended = true;
    actions = dispatch(&responder, H0_RUNNER_EVENT_RX_FRAME, 3, &ping);
    assert(!actions.send_frame);

    actions = dispatch(&responder, H0_RUNNER_EVENT_BUS_ERROR, 4, NULL);
    assert(actions.log_halt);
    assert(actions.halt_reason == H0_HALT_BUS_ERROR);
    assert(responder.state == H0_RUNNER_HALTED);

    h0_make_ping(43, &ping);
    actions = dispatch(&responder, H0_RUNNER_EVENT_RX_FRAME, 5, &ping);
    assert(!actions.send_frame);
}

static void test_pong_tx_outcomes_are_bounded_and_fail_closed(void) {
    h0_runner_t responder;
    h0_runner_init(&responder, H0_ROLE_BENCH_PONG);

    h0_can_frame_t ping;
    h0_make_ping(7, &ping);
    (void)dispatch(&responder, H0_RUNNER_EVENT_RX_FRAME, 0, &ping);
    h0_runner_actions_t actions = dispatch(
        &responder,
        H0_RUNNER_EVENT_TIME_ADVANCED,
        H0_TX_OUTCOME_TIMEOUT_MS,
        NULL
    );
    assert(actions.log_halt);
    assert(actions.halt_reason == H0_HALT_TX_OUTCOME_TIMEOUT);

    h0_runner_init(&responder, H0_ROLE_BENCH_PONG);
    (void)dispatch(&responder, H0_RUNNER_EVENT_RX_FRAME, 0, &ping);
    actions = dispatch(&responder, H0_RUNNER_EVENT_TX_FAILED, 1, NULL);
    assert(actions.log_halt);
    assert(actions.halt_reason == H0_HALT_TX_FAILED);
}

int main(void) {
    test_protocol_requires_the_full_can_identity();
    test_console_accepts_only_start_three();
    test_ping_boots_without_a_send();
    test_ping_latches_an_early_pong_and_enforces_the_interval();
    test_ping_completes_exactly_three_exchanges();
    test_ping_tx_outcome_has_a_strict_deadline();
    test_ping_reports_tx_outcome_timeout_for_a_pong_at_that_deadline();
    test_ping_rejects_a_pong_at_the_deadline();
    test_ping_errors_and_unexpected_frames_halt_without_retry();
    test_ping_reruns_use_a_new_sequence_range();
    test_pong_responds_only_to_an_exact_ping_and_fault_latches();
    test_pong_tx_outcomes_are_bounded_and_fail_closed();
    puts("H0 portable core tests passed");
    return 0;
}

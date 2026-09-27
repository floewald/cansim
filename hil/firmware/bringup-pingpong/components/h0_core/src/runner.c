#include "h0/runner.h"

#include <string.h>

#include "h0/protocol.h"

static bool h0_runner_is_ping_active(const h0_runner_t *runner) {
    return runner->state == H0_RUNNER_TX_QUEUED ||
           runner->state == H0_RUNNER_WAITING_FOR_PONG ||
           runner->state == H0_RUNNER_WAITING_FOR_NEXT_PING;
}

static bool h0_halt_requires_board_reset(h0_halt_reason_t reason) {
    return reason == H0_HALT_TX_FAILED ||
           reason == H0_HALT_TX_OUTCOME_TIMEOUT ||
           reason == H0_HALT_BUS_ERROR ||
           reason == H0_HALT_BUS_OFF;
}

static void h0_runner_queue_ping(
    h0_runner_t *runner,
    uint64_t now_ms,
    h0_runner_actions_t *actions
) {
    h0_make_ping(runner->current_sequence, &actions->frame);
    actions->send_frame = true;
    runner->state = H0_RUNNER_TX_QUEUED;
    runner->early_matching_pong = false;
    runner->tx_outcome_deadline_ms = now_ms + H0_TX_OUTCOME_TIMEOUT_MS;
}

static void h0_runner_queue_pong(
    h0_runner_t *runner,
    uint8_t sequence,
    uint64_t now_ms,
    h0_runner_actions_t *actions
) {
    h0_make_pong(sequence, &actions->frame);
    actions->send_frame = true;
    runner->state = H0_RUNNER_TX_QUEUED;
    runner->tx_outcome_deadline_ms = now_ms + H0_TX_OUTCOME_TIMEOUT_MS;
}

static void h0_runner_halt(
    h0_runner_t *runner,
    h0_halt_reason_t reason,
    h0_runner_actions_t *actions
) {
    if (runner->state == H0_RUNNER_HALTED ||
        runner->state == H0_RUNNER_COMPLETE) {
        return;
    }

    runner->state = H0_RUNNER_HALTED;
    runner->halt_reason = reason;
    actions->log_halt = true;
    actions->halt_reason = reason;
}

static void h0_runner_accept_matching_pong(
    h0_runner_t *runner,
    h0_runner_actions_t *actions
) {
    actions->log_pass = true;
    actions->pass_sequence = runner->current_sequence;
    ++runner->successful_pongs;

    if (runner->successful_pongs == H0_RUN_PING_COUNT) {
        runner->state = H0_RUNNER_COMPLETE;
        return;
    }

    ++runner->current_sequence;
    runner->state = H0_RUNNER_WAITING_FOR_NEXT_PING;
    // TX success, rather than receive time, is the conservative lower bound.
    runner->next_ping_earliest_ms = runner->last_tx_success_ms + H0_PING_INTERVAL_MS;
}

static void h0_runner_handle_bench_pong_event(
    h0_runner_t *runner,
    const h0_runner_event_t *event,
    h0_runner_actions_t *actions
) {
    if (runner->state == H0_RUNNER_HALTED) {
        return;
    }

    if (event->kind == H0_RUNNER_EVENT_BUS_OFF) {
        h0_runner_halt(runner, H0_HALT_BUS_OFF, actions);
        return;
    }
    if (event->kind == H0_RUNNER_EVENT_BUS_ERROR) {
        h0_runner_halt(runner, H0_HALT_BUS_ERROR, actions);
        return;
    }
    if (event->kind == H0_RUNNER_EVENT_TX_FAILED) {
        h0_runner_halt(runner, H0_HALT_TX_FAILED, actions);
        return;
    }

    if (event->kind == H0_RUNNER_EVENT_TIME_ADVANCED &&
        runner->state == H0_RUNNER_TX_QUEUED &&
        event->now_ms >= runner->tx_outcome_deadline_ms) {
        h0_runner_halt(runner, H0_HALT_TX_OUTCOME_TIMEOUT, actions);
        return;
    }

    if (event->kind == H0_RUNNER_EVENT_TX_SUCCESS) {
        if (runner->state == H0_RUNNER_TX_QUEUED) {
            if (event->now_ms >= runner->tx_outcome_deadline_ms) {
                h0_runner_halt(runner, H0_HALT_TX_OUTCOME_TIMEOUT, actions);
            } else {
                runner->state = H0_RUNNER_IDLE;
            }
        }
        return;
    }

    if (event->kind != H0_RUNNER_EVENT_RX_FRAME) {
        return;
    }

    uint8_t sequence = 0;
    if (!h0_decode_exact_ping(event->received_frame, &sequence)) {
        return;
    }

    if (runner->state == H0_RUNNER_IDLE) {
        h0_runner_queue_pong(runner, sequence, event->now_ms, actions);
    } else {
        // A second valid ping before the first Pong has a terminal TX result
        // would otherwise turn this fixed low-rate fixture into a queue test.
        h0_runner_halt(runner, H0_HALT_UNEXPECTED_FRAME, actions);
    }
}

void h0_runner_init(h0_runner_t *runner, h0_runner_role_t role) {
    memset(runner, 0, sizeof(*runner));
    runner->role = role;
    runner->state = H0_RUNNER_IDLE;
}

void h0_runner_handle_event(
    h0_runner_t *runner,
    const h0_runner_event_t *event,
    h0_runner_actions_t *out_actions
) {
    memset(out_actions, 0, sizeof(*out_actions));

    if (runner->role == H0_ROLE_BENCH_PONG) {
        h0_runner_handle_bench_pong_event(runner, event, out_actions);
        return;
    }

    if (event->kind == H0_RUNNER_EVENT_START_THREE) {
        if (h0_runner_is_ping_active(runner)) {
            out_actions->log_start_rejected = true;
            return;
        }
        if (runner->state == H0_RUNNER_HALTED &&
            h0_halt_requires_board_reset(runner->halt_reason)) {
            out_actions->log_start_requires_board_reset = true;
            out_actions->start_requires_board_reset_reason = runner->halt_reason;
            return;
        }

        runner->state = H0_RUNNER_IDLE;
        runner->halt_reason = H0_HALT_NONE;
        runner->current_sequence = runner->next_run_sequence;
        runner->next_run_sequence = (uint8_t)(
            runner->next_run_sequence + H0_RUN_PING_COUNT
        );
        runner->successful_pongs = 0;
        h0_runner_queue_ping(runner, event->now_ms, out_actions);
        return;
    }

    if (!h0_runner_is_ping_active(runner)) {
        return;
    }

    if (event->kind == H0_RUNNER_EVENT_BUS_OFF) {
        h0_runner_halt(runner, H0_HALT_BUS_OFF, out_actions);
        return;
    }
    if (event->kind == H0_RUNNER_EVENT_BUS_ERROR) {
        h0_runner_halt(runner, H0_HALT_BUS_ERROR, out_actions);
        return;
    }
    if (event->kind == H0_RUNNER_EVENT_TX_FAILED) {
        // A terminal failure wins even if alerts arrive out of the expected
        // order. H0 has only one outstanding transmission.
        h0_runner_halt(runner, H0_HALT_TX_FAILED, out_actions);
        return;
    }

    if (event->kind == H0_RUNNER_EVENT_RX_FRAME) {
        uint8_t sequence = 0;
        const bool matches = h0_decode_exact_pong(event->received_frame, &sequence) &&
                             sequence == runner->current_sequence;
        if (!matches) {
            h0_runner_halt(runner, H0_HALT_UNEXPECTED_FRAME, out_actions);
            return;
        }

        if (runner->state == H0_RUNNER_TX_QUEUED) {
            if (event->now_ms >= runner->tx_outcome_deadline_ms) {
                h0_runner_halt(runner, H0_HALT_TX_OUTCOME_TIMEOUT, out_actions);
            } else if (runner->early_matching_pong) {
                h0_runner_halt(runner, H0_HALT_UNEXPECTED_FRAME, out_actions);
            } else {
                // Alerts/RX queue ordering may expose the pong before TX success.
                runner->early_matching_pong = true;
            }
            return;
        }
        if (runner->state == H0_RUNNER_WAITING_FOR_PONG) {
            if (event->now_ms >= runner->pong_deadline_ms) {
                h0_runner_halt(runner, H0_HALT_PONG_TIMEOUT, out_actions);
            } else {
                h0_runner_accept_matching_pong(runner, out_actions);
            }
            return;
        }

        h0_runner_halt(runner, H0_HALT_UNEXPECTED_FRAME, out_actions);
        return;
    }

    if (event->kind == H0_RUNNER_EVENT_TX_SUCCESS) {
        if (runner->state != H0_RUNNER_TX_QUEUED) {
            return;
        }
        if (event->now_ms >= runner->tx_outcome_deadline_ms) {
            h0_runner_halt(runner, H0_HALT_TX_OUTCOME_TIMEOUT, out_actions);
            return;
        }

        runner->last_tx_success_ms = event->now_ms;
        if (runner->early_matching_pong) {
            h0_runner_accept_matching_pong(runner, out_actions);
        } else {
            runner->state = H0_RUNNER_WAITING_FOR_PONG;
            runner->pong_deadline_ms = event->now_ms + H0_PONG_TIMEOUT_MS;
        }
        return;
    }

    if (event->kind == H0_RUNNER_EVENT_TIME_ADVANCED) {
        if (runner->state == H0_RUNNER_TX_QUEUED &&
            event->now_ms >= runner->tx_outcome_deadline_ms) {
            h0_runner_halt(runner, H0_HALT_TX_OUTCOME_TIMEOUT, out_actions);
            return;
        }
        if (runner->state == H0_RUNNER_WAITING_FOR_PONG &&
            event->now_ms >= runner->pong_deadline_ms) {
            h0_runner_halt(runner, H0_HALT_PONG_TIMEOUT, out_actions);
            return;
        }
        if (runner->state == H0_RUNNER_WAITING_FOR_NEXT_PING &&
            event->now_ms >= runner->next_ping_earliest_ms) {
            h0_runner_queue_ping(runner, event->now_ms, out_actions);
        }
    }
}

const char *h0_halt_reason_name(h0_halt_reason_t reason) {
    switch (reason) {
    case H0_HALT_TX_FAILED:
        return "TX_FAILED";
    case H0_HALT_TX_OUTCOME_TIMEOUT:
        return "TX_OUTCOME_TIMEOUT";
    case H0_HALT_PONG_TIMEOUT:
        return "PONG_TIMEOUT";
    case H0_HALT_UNEXPECTED_FRAME:
        return "UNEXPECTED_FRAME";
    case H0_HALT_BUS_ERROR:
        return "BUS_ERROR";
    case H0_HALT_BUS_OFF:
        return "BUS_OFF";
    case H0_HALT_NONE:
    default:
        return "NONE";
    }
}

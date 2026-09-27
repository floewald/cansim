#ifndef CANSIM_H0_RUNNER_H
#define CANSIM_H0_RUNNER_H

#include <stdbool.h>
#include <stdint.h>

#include "h0/frame.h"

enum {
    H0_RUN_PING_COUNT = 3,
    H0_PING_INTERVAL_MS = 1000,
    // A controller queue acceptance is not proof of a terminal TX result.
    H0_TX_OUTCOME_TIMEOUT_MS = 1000,
    H0_PONG_TIMEOUT_MS = 1000,
};

typedef enum {
    H0_ROLE_BENCH_PING = 0,
    H0_ROLE_BENCH_PONG,
} h0_runner_role_t;

typedef enum {
    H0_RUNNER_IDLE = 0,
    H0_RUNNER_TX_QUEUED,
    H0_RUNNER_WAITING_FOR_PONG,
    H0_RUNNER_WAITING_FOR_NEXT_PING,
    H0_RUNNER_COMPLETE,
    H0_RUNNER_HALTED,
} h0_runner_state_t;

typedef enum {
    H0_HALT_NONE = 0,
    H0_HALT_TX_FAILED,
    H0_HALT_TX_OUTCOME_TIMEOUT,
    H0_HALT_PONG_TIMEOUT,
    H0_HALT_UNEXPECTED_FRAME,
    H0_HALT_BUS_ERROR,
    H0_HALT_BUS_OFF,
} h0_halt_reason_t;

typedef struct {
    h0_runner_role_t role;
    h0_runner_state_t state;
    uint8_t current_sequence;
    uint8_t next_run_sequence;
    uint8_t successful_pongs;
    bool early_matching_pong;
    uint64_t tx_outcome_deadline_ms;
    uint64_t last_tx_success_ms;
    uint64_t next_ping_earliest_ms;
    uint64_t pong_deadline_ms;
    h0_halt_reason_t halt_reason;
} h0_runner_t;

typedef enum {
    H0_RUNNER_EVENT_START_THREE = 0,
    H0_RUNNER_EVENT_TX_SUCCESS,
    H0_RUNNER_EVENT_TX_FAILED,
    H0_RUNNER_EVENT_RX_FRAME,
    H0_RUNNER_EVENT_TIME_ADVANCED,
    H0_RUNNER_EVENT_BUS_ERROR,
    H0_RUNNER_EVENT_BUS_OFF,
} h0_runner_event_kind_t;

typedef struct {
    h0_runner_event_kind_t kind;
    uint64_t now_ms;
    const h0_can_frame_t *received_frame;
} h0_runner_event_t;

typedef struct {
    bool send_frame;
    h0_can_frame_t frame;
    bool log_pass;
    uint8_t pass_sequence;
    bool log_start_rejected;
    bool log_start_requires_board_reset;
    h0_halt_reason_t start_requires_board_reset_reason;
    bool log_halt;
    h0_halt_reason_t halt_reason;
} h0_runner_actions_t;

void h0_runner_init(h0_runner_t *runner, h0_runner_role_t role);
void h0_runner_handle_event(
    h0_runner_t *runner,
    const h0_runner_event_t *event,
    h0_runner_actions_t *out_actions
);
const char *h0_halt_reason_name(h0_halt_reason_t reason);

#endif

#ifndef CANSIM_H1_GATEWAY_TX_SESSION_H
#define CANSIM_H1_GATEWAY_TX_SESSION_H

#include <stdbool.h>
#include <stdint.h>

#include "h1/can_frame.h"
#include "h1/gateway_payload.h"

/*
 * H2 keeps the authority deliberately smaller than a generic CAN sender: one
 * nonzero grant can admit one enabled motor target before its exact expiry.
 * This core has no controller dependency; a platform adapter must perform the
 * final check immediately before enqueueing the admitted target frame.
 */
typedef struct {
    bool armed;
    bool target_pending_enqueue;
    bool target_already_enqueued;
    uint8_t grant_id[16];
    uint64_t expires_at_us;
} h1_gateway_tx_session_t;

typedef enum {
    H1_GATEWAY_TX_SESSION_ARMED = 0,
    H1_GATEWAY_TX_SESSION_MOVE_TO_ADMITTED,
    H1_GATEWAY_TX_SESSION_MOVE_TO_ENQUEUE_AUTHORIZED,
    H1_GATEWAY_TX_SESSION_DISARMED,
    H1_GATEWAY_TX_SESSION_REJECTED_INACTIVE,
    H1_GATEWAY_TX_SESSION_REJECTED_GRANT_MISMATCH,
    H1_GATEWAY_TX_SESSION_REJECTED_EXPIRED,
    H1_GATEWAY_TX_SESSION_REJECTED_ALREADY_ADMITTED,
    H1_GATEWAY_TX_SESSION_REJECTED_INVALID_CONTROL,
    H1_GATEWAY_TX_SESSION_REJECTED_CONTROLLER_QUEUE,
} h1_gateway_tx_session_result_t;

/* A platform-owned single synchronous controller-enqueue attempt. */
typedef bool (*h1_gateway_tx_enqueue_fn)(void *context, const h1_can_frame_t *frame);

void h1_gateway_tx_session_init(h1_gateway_tx_session_t *session);

/* Arms only from a disarmed state; expiry must be strictly in the future. */
h1_gateway_tx_session_result_t h1_gateway_tx_session_arm(
    h1_gateway_tx_session_t *session,
    const uint8_t grant_id[16],
    uint64_t now_us,
    uint64_t expires_at_us
);

/*
 * Validates one parsed MoveTo or Disarm control. An admitted target is only a
 * typed queue intent, not evidence of a controller enqueue or CAN result.
 */
h1_gateway_tx_session_result_t h1_gateway_tx_session_apply(
    h1_gateway_tx_session_t *session,
    const h1_gateway_tx_control_t *control,
    uint64_t now_us
);

/*
 * The platform calls this immediately before it asks the CAN controller to
 * queue the one admitted target. It repeats expiry validation so a queued
 * intent cannot survive a later disarm or lease timeout.
 */
h1_gateway_tx_session_result_t h1_gateway_tx_session_authorize_enqueue(
    h1_gateway_tx_session_t *session,
    uint64_t now_us
);

/*
 * Creates only the fixed, enabled `motor-target-v1` Classic frame and offers
 * it once to the controller callback after `authorize_enqueue` succeeds.
 * A queue failure consumes this tracer command: no automatic retry occurs.
 */
h1_gateway_tx_session_result_t h1_gateway_tx_session_enqueue_motor_target(
    h1_gateway_tx_session_t *session,
    uint16_t target_ticks,
    uint64_t now_us,
    h1_gateway_tx_enqueue_fn enqueue,
    void *enqueue_context
);

/* Invalidates the active grant; future controls cannot inherit it. */
void h1_gateway_tx_session_invalidate(h1_gateway_tx_session_t *session);

#endif

#include "h1/gateway_tx_session.h"

#include "h1/motor_ecu.h"

#include <string.h>

static bool h1_grant_is_nonzero(const uint8_t grant_id[16]) {
    uint8_t index;
    for (index = 0U; index < 16U; ++index) {
        if (grant_id[index] != 0U) {
            return true;
        }
    }
    return false;
}

void h1_gateway_tx_session_init(h1_gateway_tx_session_t *session) {
    if (session != NULL) {
        memset(session, 0, sizeof(*session));
    }
}

h1_gateway_tx_session_result_t h1_gateway_tx_session_arm(
    h1_gateway_tx_session_t *session,
    const uint8_t grant_id[16],
    uint64_t now_us,
    uint64_t expires_at_us
) {
    if (session == NULL || grant_id == NULL || !h1_grant_is_nonzero(grant_id) ||
        expires_at_us <= now_us) {
        return H1_GATEWAY_TX_SESSION_REJECTED_INVALID_CONTROL;
    }
    if (session->armed) {
        return H1_GATEWAY_TX_SESSION_REJECTED_INACTIVE;
    }
    session->armed = true;
    session->target_pending_enqueue = false;
    session->target_already_enqueued = false;
    memcpy(session->grant_id, grant_id, sizeof(session->grant_id));
    session->expires_at_us = expires_at_us;
    return H1_GATEWAY_TX_SESSION_ARMED;
}

h1_gateway_tx_session_result_t h1_gateway_tx_session_apply(
    h1_gateway_tx_session_t *session,
    const h1_gateway_tx_control_t *control,
    uint64_t now_us
) {
    if (session == NULL || control == NULL || !session->armed) {
        return H1_GATEWAY_TX_SESSION_REJECTED_INACTIVE;
    }
    if (now_us >= session->expires_at_us) {
        h1_gateway_tx_session_invalidate(session);
        return H1_GATEWAY_TX_SESSION_REJECTED_EXPIRED;
    }
    if (memcmp(session->grant_id, control->grant_id, sizeof(session->grant_id)) != 0) {
        return H1_GATEWAY_TX_SESSION_REJECTED_GRANT_MISMATCH;
    }
    if (control->kind == H1_GATEWAY_TX_CONTROL_DISARM) {
        h1_gateway_tx_session_invalidate(session);
        return H1_GATEWAY_TX_SESSION_DISARMED;
    }
    if (control->kind != H1_GATEWAY_TX_CONTROL_MOVE_TO) {
        return H1_GATEWAY_TX_SESSION_REJECTED_INVALID_CONTROL;
    }
    if (session->target_pending_enqueue || session->target_already_enqueued) {
        return H1_GATEWAY_TX_SESSION_REJECTED_ALREADY_ADMITTED;
    }
    session->target_pending_enqueue = true;
    return H1_GATEWAY_TX_SESSION_MOVE_TO_ADMITTED;
}

h1_gateway_tx_session_result_t h1_gateway_tx_session_authorize_enqueue(
    h1_gateway_tx_session_t *session,
    uint64_t now_us
) {
    if (session == NULL || !session->armed || !session->target_pending_enqueue) {
        return H1_GATEWAY_TX_SESSION_REJECTED_INACTIVE;
    }
    if (now_us >= session->expires_at_us) {
        h1_gateway_tx_session_invalidate(session);
        return H1_GATEWAY_TX_SESSION_REJECTED_EXPIRED;
    }
    session->target_pending_enqueue = false;
    session->target_already_enqueued = true;
    return H1_GATEWAY_TX_SESSION_MOVE_TO_ENQUEUE_AUTHORIZED;
}

h1_gateway_tx_session_result_t h1_gateway_tx_session_enqueue_motor_target(
    h1_gateway_tx_session_t *session,
    uint16_t target_ticks,
    uint64_t now_us,
    h1_gateway_tx_enqueue_fn enqueue,
    void *enqueue_context
) {
    h1_can_frame_t frame;
    h1_gateway_tx_session_result_t result;
    if (target_ticks > H1_MOTOR_MAX_POSITION_TICKS || enqueue == NULL) {
        return H1_GATEWAY_TX_SESSION_REJECTED_INVALID_CONTROL;
    }
    result = h1_gateway_tx_session_authorize_enqueue(session, now_us);
    if (result != H1_GATEWAY_TX_SESSION_MOVE_TO_ENQUEUE_AUTHORIZED) {
        return result;
    }
    memset(&frame, 0, sizeof(frame));
    frame.identifier = H1_MOTOR_COMMAND_ID;
    frame.dlc = 3U;
    frame.data[0] = (uint8_t)(target_ticks & UINT16_C(0xFF));
    frame.data[1] = (uint8_t)(target_ticks >> 8U);
    frame.data[2] = 1U;
    if (!enqueue(enqueue_context, &frame)) {
        return H1_GATEWAY_TX_SESSION_REJECTED_CONTROLLER_QUEUE;
    }
    return H1_GATEWAY_TX_SESSION_MOVE_TO_ENQUEUE_AUTHORIZED;
}

void h1_gateway_tx_session_invalidate(h1_gateway_tx_session_t *session) {
    if (session != NULL) {
        memset(session, 0, sizeof(*session));
    }
}

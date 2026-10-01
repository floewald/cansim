#ifndef CANSIM_H1_GATEWAY_SESSION_H
#define CANSIM_H1_GATEWAY_SESSION_H

#include <stdbool.h>

#include "h1/gateway_payload.h"

typedef enum {
    H1_GATEWAY_SESSION_DISCONNECTED = 0,
    H1_GATEWAY_SESSION_NEGOTIATING,
    H1_GATEWAY_SESSION_ACTIVE,
} h1_gateway_session_state_t;

typedef struct {
    h1_gateway_session_state_t state;
    bool prior_session_evidence_unavailable;
} h1_gateway_session_t;

typedef enum {
    H1_GATEWAY_SESSION_CAPABILITY_RESPONSE_READY = 0,
    H1_GATEWAY_SESSION_PACKET_REJECTED,
} h1_gateway_session_receive_result_t;

void h1_gateway_session_init(h1_gateway_session_t *session);

/*
 * Accepts only the exact H1.4a capability request and constructs its matching
 * report. The caller owns byte transport and must call write completion next.
 */
h1_gateway_session_receive_result_t h1_gateway_session_receive_packet(
    h1_gateway_session_t *session,
    const h1_gateway_packet_t *packet,
    const h1_gateway_event_metadata_t *metadata,
    h1_gateway_packet_t *out_response
);

/* Records the terminal outcome of the correlated capability-report write. */
void h1_gateway_session_capability_write_complete(
    h1_gateway_session_t *session,
    bool write_succeeded
);

/* Records a later transport write failure without authorizing any CAN action. */
void h1_gateway_session_write_failed(h1_gateway_session_t *session);

/* Builds the one required unknown-loss event after recovery, if any. */
bool h1_gateway_session_take_reconnect_loss(
    h1_gateway_session_t *session,
    const h1_gateway_event_metadata_t *metadata,
    h1_gateway_packet_t *out_packet
);

bool h1_gateway_session_is_active(const h1_gateway_session_t *session);

#endif

#ifndef CANSIM_H1_GATEWAY_RUNTIME_H
#define CANSIM_H1_GATEWAY_RUNTIME_H

#include <stdbool.h>
#include <stdint.h>

#include "h1/gateway_evidence_queue.h"
#include "h1/gateway_session.h"

/*
 * Portable receive-only composition root. Platform code supplies UART bytes,
 * receive-time-stamped Classic frames, and the terminal outcome of UART writes.
 */
typedef struct {
    h1_gateway_packet_stream_t stream;
    h1_gateway_session_t session;
    h1_gateway_metadata_source_t metadata_source;
    h1_gateway_evidence_queue_t evidence_queue;
    h1_gateway_packet_t pending_capability_response;
    bool capability_response_pending;
    bool h2_control_enabled;
    bool h2_tx_request_pending;
    h1_gateway_packet_t pending_h2_tx_request;
} h1_gateway_runtime_t;

typedef enum {
    H1_GATEWAY_RUNTIME_UART_NO_PACKET = 0,
    H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY,
    H1_GATEWAY_RUNTIME_H2_TX_REQUEST_READY,
    H1_GATEWAY_RUNTIME_UART_PACKET_REJECTED,
} h1_gateway_runtime_uart_result_t;

typedef enum {
    H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED = 0,
    H1_GATEWAY_RUNTIME_EVIDENCE_IGNORED_SESSION_NOT_ACTIVE,
    H1_GATEWAY_RUNTIME_EVIDENCE_DROPPED_QUEUE_FULL,
    H1_GATEWAY_RUNTIME_EVIDENCE_REJECTED_FRAME,
} h1_gateway_runtime_evidence_result_t;

void h1_gateway_runtime_init(
    h1_gateway_runtime_t *runtime,
    uint64_t boot_id,
    uint64_t configuration_epoch
);

/*
 * Opens only the parsed H2 control-request handoff after an explicit platform
 * decision. The default receive-only runtime continues rejecting `TxRequest`.
 * This function cannot arm, queue, or send CAN.
 */
void h1_gateway_runtime_enable_h2_control(h1_gateway_runtime_t *runtime);

/* Feeds one arbitrary UART byte; only an exact capability request can respond. */
h1_gateway_runtime_uart_result_t h1_gateway_runtime_receive_uart_byte(
    h1_gateway_runtime_t *runtime,
    uint8_t byte,
    uint64_t software_receive_time_us
);

/* Returns the one report awaiting a UART write outcome, without consuming it. */
bool h1_gateway_runtime_peek_capability_response(
    const h1_gateway_runtime_t *runtime,
    h1_gateway_packet_t *out_packet
);

/* Takes one exact decoded H2 request for a separately guarded control layer. */
bool h1_gateway_runtime_take_h2_tx_request(
    h1_gateway_runtime_t *runtime,
    h1_gateway_packet_t *out_packet
);

/* Releases the report slot and transitions to active only on a successful write. */
void h1_gateway_runtime_capability_write_complete(
    h1_gateway_runtime_t *runtime,
    bool write_succeeded
);

/* Clears egress state at a confirmed transport failure; never performs CAN TX. */
void h1_gateway_runtime_write_failed(h1_gateway_runtime_t *runtime);

/* Marks a controller-side gap whose count cannot be known by the protocol lane. */
void h1_gateway_runtime_note_unknown_loss(h1_gateway_runtime_t *runtime);

/* Accepts only frames observed after a successful capability-report write. */
h1_gateway_runtime_evidence_result_t h1_gateway_runtime_observe_classic(
    h1_gateway_runtime_t *runtime,
    const h1_can_frame_t *frame,
    uint64_t software_receive_time_us
);

bool h1_gateway_runtime_pop_evidence(
    h1_gateway_runtime_t *runtime,
    h1_gateway_packet_t *out_packet
);

#endif

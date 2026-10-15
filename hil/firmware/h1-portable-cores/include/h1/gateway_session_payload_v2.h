#ifndef CANSIM_GATEWAY_SESSION_PAYLOAD_V2_H
#define CANSIM_GATEWAY_SESSION_PAYLOAD_V2_H
#include "h1/gateway_packet_v2.h"

/* Pure P1-P5 grammar: docs/architecture/gateway-session-payload-v2.md.
 * Public C fields are revalidated by encode; parsing is never live admission. */
typedef struct {
    uint64_t boot, predecessor_epoch;
    uint8_t nonce[16];
} h1_v2_proposal_t;
typedef struct {
    uint64_t boot, capture_epoch;
    uint8_t nonce[16];
} h1_v2_identity_t;
typedef enum {
    H1_V2_IDLE = 0,
    H1_V2_STARTING = 1,
    H1_V2_CAPTURING = 2,
    H1_V2_STOPPING = 3,
    H1_V2_STOPPED = 4,
    H1_V2_FAILED = 5,
} h1_v2_capture_state_t;
typedef struct {
    uint64_t boot, configuration, capture_epoch;
    h1_v2_capture_state_t state;
    uint32_t nominal_bitrate_bps;
} h1_v2_report_t;
typedef struct {
    h1_v2_proposal_t proposal;
    uint64_t capture_epoch, configuration, next_sequence, device_time_us;
    uint32_t nominal_bitrate_bps;
} h1_v2_ready_t;
typedef enum { H1_V2_TX_NONE = 0, H1_V2_TX_TERMINAL = 1, H1_V2_TX_UNKNOWN = 2 } h1_v2_disposition_t;
typedef struct {
    h1_v2_identity_t identity;
    uint64_t next_sequence, device_time_us;
    h1_v2_disposition_t disposition;
    /* References are meaningful only for Terminal/Unknown. Unknown cannot
     * authorize a new session or imply that controller work cannot execute. */
    uint64_t tx_id;
    uint8_t terminal_outcome; /* 0..4, meaningful only for Terminal. */
} h1_v2_stopped_t;
typedef enum {
    H1_V2_REFUSAL_MALFORMED = 1,
    H1_V2_REFUSAL_STALE = 2,
    H1_V2_REFUSAL_BUSY = 3,
    H1_V2_REFUSAL_CAPACITY = 4,
    H1_V2_REFUSAL_UNSUPPORTED = 5,
    H1_V2_REFUSAL_EXHAUSTED = 6,
} h1_v2_refusal_reason_t;
typedef enum {
    H1_V2_CONTEXT_NONE = 0,
    H1_V2_CONTEXT_PROPOSAL = 1,
    H1_V2_CONTEXT_IDENTITY = 2
} h1_v2_context_t;
typedef struct {
    h1_gateway_v2_type_t operation;
    h1_v2_refusal_reason_t reason;
    h1_v2_context_t context;
    union {
        h1_v2_proposal_t proposal;
        h1_v2_identity_t identity;
    } value;
} h1_v2_refused_t;
typedef struct {
    h1_gateway_v2_type_t type;
    uint32_t request_id;
    union {
        h1_v2_report_t report;
        h1_v2_proposal_t proposal;
        h1_v2_ready_t ready;
        h1_v2_identity_t identity;
        h1_v2_stopped_t stopped;
        h1_v2_refused_t refused;
    } body;
} h1_v2_session_message_t;
typedef enum {
    H1_V2_PAYLOAD_OK = 0,
    H1_V2_PAYLOAD_INVALID,
    H1_V2_PAYLOAD_INVALID_REQUEST_ID,
    H1_V2_PAYLOAD_UNSUPPORTED_OPERATION,
} h1_v2_payload_result_t;

/* Only seven control operations. Failure leaves the output object unchanged.
 * No I/O, sequence advancement, retry, fault reset, grant or controller action. */
h1_v2_payload_result_t h1_gateway_v2_payload_encode(const h1_v2_session_message_t *message,
                                                    h1_gateway_packet_v2_t *out_packet);
h1_v2_payload_result_t h1_gateway_v2_payload_decode(const h1_gateway_packet_v2_t *packet,
                                                    h1_v2_session_message_t *out_message);
#endif

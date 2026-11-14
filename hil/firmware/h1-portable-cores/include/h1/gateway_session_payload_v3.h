#ifndef CANSIM_GATEWAY_SESSION_PAYLOAD_V3_H
#define CANSIM_GATEWAY_SESSION_PAYLOAD_V3_H
#include "h1/gateway_packet_v3.h"
#include "h1/gateway_session_payload_v2.h"
#include "h1/gateway_capabilities_v3.h"

typedef struct {
    uint64_t boot, configuration, capture_epoch;
    h1_v2_capture_state_t state;
    h1_v3_capabilities_t capabilities;
} h1_v3_report_t;
typedef struct {
    h1_v2_proposal_t proposal;
    uint64_t capture_epoch, configuration, next_sequence, device_time_us;
    h1_v3_capabilities_t capabilities;
} h1_v3_ready_t;
typedef struct {
    h1_v2_identity_t identity;
    uint64_t next_sequence,device_time_us;
} h1_v3_stopped_t;
typedef struct {
    h1_gateway_v3_type_t operation;
    h1_v2_refusal_reason_t reason;
    h1_v2_context_t context;
    union {
        h1_v2_proposal_t proposal;
        h1_v2_identity_t identity;
    } value;
} h1_v3_refused_t;
typedef struct {
    h1_gateway_v3_type_t type;
    uint32_t request_id;
    union {
        h1_v3_report_t report;
        h1_v2_proposal_t proposal;
        h1_v3_ready_t ready;
        h1_v2_identity_t identity;
        h1_v3_stopped_t stopped;
        h1_v3_refused_t refused;
    } body;
} h1_v3_session_message_t;
/* Only seven control operations. Failure leaves the output object unchanged.
 * No I/O, sequence advancement, retry, fault reset, grant or controller action. */
h1_v2_payload_result_t h1_gateway_v3_payload_encode(const h1_v3_session_message_t *message,
                                                    h1_gateway_packet_v3_t *out_packet);
h1_v2_payload_result_t h1_gateway_v3_payload_decode(const h1_gateway_packet_v3_t *packet,
                                                    h1_v3_session_message_t *out_message);
#endif

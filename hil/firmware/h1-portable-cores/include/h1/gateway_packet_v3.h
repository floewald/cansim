#ifndef CANSIM_GATEWAY_PACKET_V3_H
#define CANSIM_GATEWAY_PACKET_V3_H
#include "h1/gateway_packet.h"

#define H1_GATEWAY_V3_MAX_DECODED_BYTES 256U
#define H1_GATEWAY_V3_MAX_ENCODED_BYTES 258U
#define H1_GATEWAY_V3_MAX_FRAMED_BYTES 259U
#define H1_GATEWAY_V3_MAX_PAYLOAD_BYTES 242U

/* Envelope-only vocabulary: none of these types admits a session or CAN TX. */
typedef enum {
    H1_GATEWAY_V3_DISCOVER = 0x01,
    H1_GATEWAY_V3_DISCOVERY_REPORT = 0x02,
    H1_GATEWAY_V3_EVIDENCE = 0x03,
    H1_GATEWAY_V3_START = 0x20,
    H1_GATEWAY_V3_READY = 0x21,
    H1_GATEWAY_V3_STOP = 0x22,
    H1_GATEWAY_V3_STOPPED = 0x23,
    H1_GATEWAY_V3_REFUSED = 0x24,
} h1_gateway_v3_type_t;

/* Deliberately not a typedef of the v1 packet accepted by the current runtime. */
typedef struct {
    h1_gateway_v3_type_t type;
    uint32_t request_id;
    uint16_t payload_length;
    uint8_t payload[H1_GATEWAY_V3_MAX_PAYLOAD_BYTES];
} h1_gateway_packet_v3_t;

typedef struct {
    uint8_t encoded[H1_GATEWAY_V3_MAX_ENCODED_BYTES];
    size_t encoded_length;
    bool discarding_until_delimiter;
} h1_gateway_v3_stream_t;

/* Pure, strictly selected 3.0 envelopes; opaque payload, no I/O or fallback.
 * On refusal output bytes/object/length are unchanged. */
h1_gateway_packet_result_t h1_gateway_v3_encode(const h1_gateway_packet_v3_t *packet,
                                                uint8_t *out_framed, size_t out_capacity,
                                                size_t *out_length);
h1_gateway_packet_result_t h1_gateway_v3_decode(const uint8_t *framed, size_t framed_length,
                                                h1_gateway_packet_v3_t *out_packet);
void h1_gateway_v3_stream_init(h1_gateway_v3_stream_t *stream);
/* Explicit parser reset only, never an authority/fault-latch reset. */
void h1_gateway_v3_stream_reset(h1_gateway_v3_stream_t *stream);
h1_gateway_packet_stream_result_t
h1_gateway_v3_stream_push(h1_gateway_v3_stream_t *stream, uint8_t byte,
                          h1_gateway_packet_v3_t *out_packet,
                          h1_gateway_packet_result_t *out_packet_result);
#endif

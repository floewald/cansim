#ifndef CANSIM_H1_GATEWAY_PACKET_H
#define CANSIM_H1_GATEWAY_PACKET_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

enum {
    H1_GATEWAY_PROTOCOL_MAJOR = 1,
    H1_GATEWAY_PROTOCOL_MINOR = 0,
    H1_GATEWAY_HEADER_BYTES = 10,
    H1_GATEWAY_CRC_BYTES = 4,
    H1_GATEWAY_MAX_DECODED_BYTES = 128,
    H1_GATEWAY_MAX_PAYLOAD_BYTES =
        H1_GATEWAY_MAX_DECODED_BYTES - H1_GATEWAY_HEADER_BYTES - H1_GATEWAY_CRC_BYTES,
    H1_GATEWAY_MAX_ENCODED_BYTES = 129,
    H1_GATEWAY_MAX_FRAMED_BYTES = H1_GATEWAY_MAX_ENCODED_BYTES + 1,
};

typedef enum {
    H1_GATEWAY_PACKET_CAPABILITY_REQUEST = 0x01,
    H1_GATEWAY_PACKET_CAPABILITIES = 0x02,
    H1_GATEWAY_PACKET_EVENT = 0x03,
    H1_GATEWAY_PACKET_TX_REQUEST = 0x10,
    H1_GATEWAY_PACKET_TX_RESULT = 0x11,
} h1_gateway_packet_type_t;

typedef struct {
    h1_gateway_packet_type_t type;
    uint32_t request_id;
    uint16_t payload_length;
    uint8_t payload[H1_GATEWAY_MAX_PAYLOAD_BYTES];
} h1_gateway_packet_t;

typedef enum {
    H1_GATEWAY_PACKET_OK = 0,
    H1_GATEWAY_PACKET_EMPTY,
    H1_GATEWAY_PACKET_MISSING_DELIMITER,
    H1_GATEWAY_PACKET_ENCODED_TOO_LARGE,
    H1_GATEWAY_PACKET_COBS_MALFORMED,
    H1_GATEWAY_PACKET_DECODED_TOO_LARGE,
    H1_GATEWAY_PACKET_TOO_SHORT,
    H1_GATEWAY_PACKET_CRC_MISMATCH,
    H1_GATEWAY_PACKET_UNSUPPORTED_VERSION,
    H1_GATEWAY_PACKET_UNKNOWN_TYPE,
    H1_GATEWAY_PACKET_UNSUPPORTED_FLAGS,
    H1_GATEWAY_PACKET_LENGTH_MISMATCH,
    H1_GATEWAY_PACKET_INVALID_PACKET,
    H1_GATEWAY_PACKET_OUTPUT_TOO_SMALL,
} h1_gateway_packet_result_t;

typedef struct {
    uint8_t encoded[H1_GATEWAY_MAX_ENCODED_BYTES];
    size_t encoded_length;
    bool discarding_until_delimiter;
} h1_gateway_packet_stream_t;

typedef enum {
    H1_GATEWAY_STREAM_NO_PACKET = 0,
    H1_GATEWAY_STREAM_PACKET,
    H1_GATEWAY_STREAM_PACKET_REJECTED,
    H1_GATEWAY_STREAM_ENCODED_TOO_LARGE,
} h1_gateway_packet_stream_result_t;

/* Standard Castagnoli CRC-32C, including initial/final XOR. */
uint32_t h1_gateway_crc32c(const uint8_t *bytes, size_t length);

/*
 * Encodes exactly one validated v1 envelope, including the COBS delimiter.
 * This performs no transport operation and has no CAN side effect.
 */
h1_gateway_packet_result_t h1_gateway_packet_encode(
    const h1_gateway_packet_t *packet,
    uint8_t *out_framed,
    size_t out_capacity,
    size_t *out_length
);

/*
 * Decodes exactly one COBS-framed v1 envelope. A successful decode remains an
 * opaque envelope; payload meaning, lease checks, and CAN actions are outside
 * this module.
 */
h1_gateway_packet_result_t h1_gateway_packet_decode(
    const uint8_t *framed,
    size_t framed_length,
    h1_gateway_packet_t *out_packet
);

/* Initializes a bounded delimiter scanner for arbitrary UART/USB byte chunks. */
void h1_gateway_packet_stream_init(h1_gateway_packet_stream_t *stream);

/* Drops partial state at a confirmed serial disconnect/reconnect boundary. */
void h1_gateway_packet_stream_reset(h1_gateway_packet_stream_t *stream);

/*
 * Accepts one byte. Empty delimiters are ignored. A malformed packet or
 * oversize fragment is discarded only through its next delimiter, then normal
 * parsing resumes. `out_packet_result` is set only for a completed/rejected
 * packet; it is never a physical CAN action.
 */
h1_gateway_packet_stream_result_t h1_gateway_packet_stream_push(
    h1_gateway_packet_stream_t *stream,
    uint8_t byte,
    h1_gateway_packet_t *out_packet,
    h1_gateway_packet_result_t *out_packet_result
);

bool h1_gateway_packet_type_is_known(uint8_t value);

#endif

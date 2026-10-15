#include "h1/gateway_packet_v2.h"
#include "gateway_framing.h"
#include <string.h>

static bool type_is_known(h1_gateway_v2_type_t type) {
    switch (type) {
    case H1_GATEWAY_V2_DISCOVER:
    case H1_GATEWAY_V2_DISCOVERY_REPORT:
    case H1_GATEWAY_V2_EVIDENCE:
    case H1_GATEWAY_V2_TX_REQUEST:
    case H1_GATEWAY_V2_TX_RESULT:
    case H1_GATEWAY_V2_START:
    case H1_GATEWAY_V2_READY:
    case H1_GATEWAY_V2_STOP:
    case H1_GATEWAY_V2_STOPPED:
    case H1_GATEWAY_V2_REFUSED:
        return true;
    default:
        return false;
    }
}
static uint32_t read_u32(const uint8_t *p) {
    return (uint32_t)p[0] | ((uint32_t)p[1] << 8U) | ((uint32_t)p[2] << 16U) |
           ((uint32_t)p[3] << 24U);
}
static void write_u32(uint8_t *p, uint32_t value) {
    size_t index;
    for (index = 0U; index < 4U; ++index) {
        p[index] = (uint8_t)(value >> (index * 8U));
    }
}

h1_gateway_packet_result_t h1_gateway_v2_encode(const h1_gateway_packet_v2_t *packet,
                                                uint8_t *out_framed, size_t out_capacity,
                                                size_t *out_length) {
    uint8_t decoded[H1_GATEWAY_MAX_DECODED_BYTES] = {2U, 0U, 0U, 0U};
    uint8_t encoded[H1_GATEWAY_MAX_ENCODED_BYTES];
    size_t length, encoded_length;
    h1_gateway_packet_result_t result;
    if (packet == NULL || !type_is_known(packet->type) ||
        packet->payload_length > H1_GATEWAY_MAX_PAYLOAD_BYTES) {
        return H1_GATEWAY_PACKET_INVALID_PACKET;
    }
    if (out_framed == NULL || out_length == NULL) {
        return H1_GATEWAY_PACKET_OUTPUT_TOO_SMALL;
    }
    decoded[2] = (uint8_t)packet->type;
    write_u32(&decoded[4], packet->request_id);
    decoded[8] = (uint8_t)packet->payload_length;
    decoded[9] = (uint8_t)(packet->payload_length >> 8U);
    memcpy(&decoded[10], packet->payload, packet->payload_length);
    length = 10U + packet->payload_length;
    write_u32(&decoded[length], h1_gateway_crc32c(decoded, length));
    result = h1_cobs_encode(decoded, length + 4U, encoded, sizeof(encoded), &encoded_length);
    if (result != H1_GATEWAY_PACKET_OK) {
        return result;
    }
    if (out_capacity < encoded_length + 1U) {
        return H1_GATEWAY_PACKET_OUTPUT_TOO_SMALL;
    }
    /* Publish only after validation and capacity checks, never a partial frame. */
    memcpy(out_framed, encoded, encoded_length);
    out_framed[encoded_length] = 0U;
    *out_length = encoded_length + 1U;
    return H1_GATEWAY_PACKET_OK;
}

h1_gateway_packet_result_t h1_gateway_v2_decode(const uint8_t *framed, size_t framed_length,
                                                h1_gateway_packet_v2_t *out_packet) {
    uint8_t decoded[H1_GATEWAY_MAX_DECODED_BYTES];
    size_t length, payload_length;
    h1_gateway_packet_result_t result;
    h1_gateway_packet_v2_t candidate = {0};
    if (framed == NULL || out_packet == NULL || framed_length == 0U) {
        return H1_GATEWAY_PACKET_EMPTY;
    }
    if (framed[framed_length - 1U] != 0U) {
        return H1_GATEWAY_PACKET_MISSING_DELIMITER;
    }
    if (framed_length == 1U) {
        return H1_GATEWAY_PACKET_EMPTY;
    }
    if (framed_length - 1U > H1_GATEWAY_MAX_ENCODED_BYTES) {
        return H1_GATEWAY_PACKET_ENCODED_TOO_LARGE;
    }
    if (memchr(framed, 0, framed_length - 1U) != NULL) {
        return H1_GATEWAY_PACKET_COBS_MALFORMED;
    }
    result = h1_cobs_decode(framed, framed_length - 1U, decoded, sizeof(decoded), &length);
    if (result != H1_GATEWAY_PACKET_OK) {
        return result;
    }
    if (length < 14U) {
        return H1_GATEWAY_PACKET_TOO_SHORT;
    }
    if (decoded[0] != 2U || decoded[1] != 0U) {
        return H1_GATEWAY_PACKET_UNSUPPORTED_VERSION;
    }
    if (!type_is_known((h1_gateway_v2_type_t)decoded[2])) {
        return H1_GATEWAY_PACKET_UNKNOWN_TYPE;
    }
    if (decoded[3] != 0U) {
        return H1_GATEWAY_PACKET_UNSUPPORTED_FLAGS;
    }
    payload_length = (size_t)decoded[8] | ((size_t)decoded[9] << 8U);
    if (payload_length > H1_GATEWAY_MAX_PAYLOAD_BYTES || payload_length + 14U != length) {
        return H1_GATEWAY_PACKET_LENGTH_MISMATCH;
    }
    if (read_u32(&decoded[length - 4U]) != h1_gateway_crc32c(decoded, length - 4U)) {
        return H1_GATEWAY_PACKET_CRC_MISMATCH;
    }
    candidate.type = (h1_gateway_v2_type_t)decoded[2];
    candidate.request_id = read_u32(&decoded[4]);
    candidate.payload_length = (uint16_t)payload_length;
    memcpy(candidate.payload, &decoded[10], payload_length);
    *out_packet = candidate;
    return H1_GATEWAY_PACKET_OK;
}

void h1_gateway_v2_stream_init(h1_gateway_v2_stream_t *stream) {
    h1_gateway_v2_stream_reset(stream);
}
void h1_gateway_v2_stream_reset(h1_gateway_v2_stream_t *stream) {
    if (stream == NULL) {
        return;
    }
    stream->encoded_length = 0U;
    stream->discarding_until_delimiter = false;
}
h1_gateway_packet_stream_result_t
h1_gateway_v2_stream_push(h1_gateway_v2_stream_t *stream, uint8_t byte,
                          h1_gateway_packet_v2_t *out_packet,
                          h1_gateway_packet_result_t *out_packet_result) {
    uint8_t framed[H1_GATEWAY_MAX_FRAMED_BYTES];
    h1_gateway_packet_result_t result;
    if (stream == NULL) {
        return H1_GATEWAY_STREAM_PACKET_REJECTED;
    }
    if (stream->discarding_until_delimiter) {
        if (byte == 0U) {
            stream->discarding_until_delimiter = false;
        }
        return H1_GATEWAY_STREAM_NO_PACKET;
    }
    if (byte == 0U) {
        if (stream->encoded_length == 0U) {
            return H1_GATEWAY_STREAM_NO_PACKET;
        }
        if (out_packet == NULL || out_packet_result == NULL) {
            stream->encoded_length = 0U;
            return H1_GATEWAY_STREAM_PACKET_REJECTED;
        }
        memcpy(framed, stream->encoded, stream->encoded_length);
        framed[stream->encoded_length] = 0U;
        result = h1_gateway_v2_decode(framed, stream->encoded_length + 1U, out_packet);
        stream->encoded_length = 0U;
        *out_packet_result = result;
        return result == H1_GATEWAY_PACKET_OK ? H1_GATEWAY_STREAM_PACKET
                                              : H1_GATEWAY_STREAM_PACKET_REJECTED;
    }
    if (stream->encoded_length == H1_GATEWAY_MAX_ENCODED_BYTES) {
        stream->encoded_length = 0U;
        stream->discarding_until_delimiter = true;
        if (out_packet_result != NULL) {
            *out_packet_result = H1_GATEWAY_PACKET_ENCODED_TOO_LARGE;
        }
        return H1_GATEWAY_STREAM_ENCODED_TOO_LARGE;
    }
    stream->encoded[stream->encoded_length++] = byte;
    return H1_GATEWAY_STREAM_NO_PACKET;
}

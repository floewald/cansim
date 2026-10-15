#include "h1/gateway_packet.h"
#include "gateway_framing.h"

#include <string.h>

static bool h1_packet_shape_is_valid(const h1_gateway_packet_t *packet) {
    return packet != NULL && h1_gateway_packet_type_is_known((uint8_t)packet->type) &&
           packet->payload_length <= H1_GATEWAY_MAX_PAYLOAD_BYTES;
}

bool h1_gateway_packet_type_is_known(uint8_t value) {
    switch (value) {
        case H1_GATEWAY_PACKET_CAPABILITY_REQUEST:
        case H1_GATEWAY_PACKET_CAPABILITIES:
        case H1_GATEWAY_PACKET_EVENT:
        case H1_GATEWAY_PACKET_TX_REQUEST:
        case H1_GATEWAY_PACKET_TX_RESULT:
            return true;
        default:
            return false;
    }
}

uint32_t h1_gateway_crc32c(const uint8_t *bytes, size_t length) {
    uint32_t crc = UINT32_C(0xFFFFFFFF);
    size_t index;
    if (bytes == NULL && length != 0U) {
        return 0U;
    }
    for (index = 0U; index < length; ++index) {
        uint8_t bit;
        crc ^= bytes[index];
        for (bit = 0U; bit < 8U; ++bit) {
            crc = (crc & 1U) != 0U ? (crc >> 1U) ^ UINT32_C(0x82F63B78) : crc >> 1U;
        }
    }
    return crc ^ UINT32_C(0xFFFFFFFF);
}

h1_gateway_packet_result_t h1_cobs_encode(
    const uint8_t *input,
    size_t input_length,
    uint8_t *output,
    size_t output_capacity,
    size_t *out_length
) {
    size_t read_index = 0U;
    size_t write_index = 1U;
    size_t code_index = 0U;
    uint8_t code = 1U;

    if (input == NULL || output == NULL || out_length == NULL || output_capacity == 0U) {
        return H1_GATEWAY_PACKET_OUTPUT_TOO_SMALL;
    }
    while (read_index < input_length) {
        if (input[read_index] == 0U) {
            output[code_index] = code;
            if (write_index >= output_capacity) {
                return H1_GATEWAY_PACKET_OUTPUT_TOO_SMALL;
            }
            code_index = write_index;
            ++write_index;
            code = 1U;
        } else {
            if (write_index >= output_capacity) {
                return H1_GATEWAY_PACKET_OUTPUT_TOO_SMALL;
            }
            output[write_index] = input[read_index];
            ++write_index;
            ++code;
            if (code == UINT8_MAX) {
                output[code_index] = code;
                if (write_index >= output_capacity) {
                    return H1_GATEWAY_PACKET_OUTPUT_TOO_SMALL;
                }
                code_index = write_index;
                ++write_index;
                code = 1U;
            }
        }
        ++read_index;
    }
    output[code_index] = code;
    *out_length = write_index;
    return H1_GATEWAY_PACKET_OK;
}

h1_gateway_packet_result_t h1_cobs_decode(
    const uint8_t *input,
    size_t input_length,
    uint8_t *output,
    size_t output_capacity,
    size_t *out_length
) {
    size_t read_index = 0U;
    size_t write_index = 0U;
    if (input == NULL || output == NULL || out_length == NULL) {
        return H1_GATEWAY_PACKET_COBS_MALFORMED;
    }
    while (read_index < input_length) {
        const uint8_t code = input[read_index++];
        const size_t copy_length = (size_t)code - 1U;
        if (code == 0U || copy_length > input_length - read_index) {
            return H1_GATEWAY_PACKET_COBS_MALFORMED;
        }
        if (copy_length > output_capacity - write_index) {
            return H1_GATEWAY_PACKET_DECODED_TOO_LARGE;
        }
        if (copy_length != 0U) {
            memcpy(&output[write_index], &input[read_index], copy_length);
            read_index += copy_length;
            write_index += copy_length;
        }
        if (code != UINT8_MAX && read_index < input_length) {
            if (write_index >= output_capacity) {
                return H1_GATEWAY_PACKET_DECODED_TOO_LARGE;
            }
            output[write_index++] = 0U;
        }
    }
    *out_length = write_index;
    return H1_GATEWAY_PACKET_OK;
}

h1_gateway_packet_result_t h1_gateway_packet_encode(
    const h1_gateway_packet_t *packet,
    uint8_t *out_framed,
    size_t out_capacity,
    size_t *out_length
) {
    uint8_t decoded[H1_GATEWAY_MAX_DECODED_BYTES];
    uint8_t encoded[H1_GATEWAY_MAX_ENCODED_BYTES];
    size_t decoded_length;
    size_t encoded_length;
    h1_gateway_packet_result_t result;
    uint32_t crc;

    if (!h1_packet_shape_is_valid(packet)) {
        return H1_GATEWAY_PACKET_INVALID_PACKET;
    }
    if (out_framed == NULL || out_length == NULL) {
        return H1_GATEWAY_PACKET_OUTPUT_TOO_SMALL;
    }
    decoded[0] = H1_GATEWAY_PROTOCOL_MAJOR;
    decoded[1] = H1_GATEWAY_PROTOCOL_MINOR;
    decoded[2] = (uint8_t)packet->type;
    decoded[3] = 0U;
    decoded[4] = (uint8_t)(packet->request_id & UINT32_C(0xFF));
    decoded[5] = (uint8_t)((packet->request_id >> 8U) & UINT32_C(0xFF));
    decoded[6] = (uint8_t)((packet->request_id >> 16U) & UINT32_C(0xFF));
    decoded[7] = (uint8_t)((packet->request_id >> 24U) & UINT32_C(0xFF));
    decoded[8] = (uint8_t)(packet->payload_length & UINT16_C(0xFF));
    decoded[9] = (uint8_t)((packet->payload_length >> 8U) & UINT16_C(0xFF));
    memcpy(&decoded[H1_GATEWAY_HEADER_BYTES], packet->payload, packet->payload_length);
    decoded_length = H1_GATEWAY_HEADER_BYTES + packet->payload_length;
    crc = h1_gateway_crc32c(decoded, decoded_length);
    decoded[decoded_length++] = (uint8_t)(crc & UINT32_C(0xFF));
    decoded[decoded_length++] = (uint8_t)((crc >> 8U) & UINT32_C(0xFF));
    decoded[decoded_length++] = (uint8_t)((crc >> 16U) & UINT32_C(0xFF));
    decoded[decoded_length++] = (uint8_t)((crc >> 24U) & UINT32_C(0xFF));

    result = h1_cobs_encode(decoded, decoded_length, encoded, sizeof(encoded), &encoded_length);
    if (result != H1_GATEWAY_PACKET_OK) {
        return result;
    }
    if (out_capacity < encoded_length + 1U) {
        return H1_GATEWAY_PACKET_OUTPUT_TOO_SMALL;
    }
    memcpy(out_framed, encoded, encoded_length);
    out_framed[encoded_length] = 0U;
    *out_length = encoded_length + 1U;
    return H1_GATEWAY_PACKET_OK;
}

h1_gateway_packet_result_t h1_gateway_packet_decode(
    const uint8_t *framed,
    size_t framed_length,
    h1_gateway_packet_t *out_packet
) {
    uint8_t decoded[H1_GATEWAY_MAX_DECODED_BYTES];
    size_t decoded_length;
    size_t payload_length;
    size_t expected_packet_length;
    uint32_t actual_crc;
    uint32_t expected_crc;
    h1_gateway_packet_result_t result;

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
    result = h1_cobs_decode(framed, framed_length - 1U, decoded, sizeof(decoded), &decoded_length);
    if (result != H1_GATEWAY_PACKET_OK) {
        return result;
    }
    if (decoded_length < H1_GATEWAY_HEADER_BYTES + H1_GATEWAY_CRC_BYTES) {
        return H1_GATEWAY_PACKET_TOO_SHORT;
    }
    if (decoded[0] != H1_GATEWAY_PROTOCOL_MAJOR || decoded[1] != H1_GATEWAY_PROTOCOL_MINOR) {
        return H1_GATEWAY_PACKET_UNSUPPORTED_VERSION;
    }
    if (!h1_gateway_packet_type_is_known(decoded[2])) {
        return H1_GATEWAY_PACKET_UNKNOWN_TYPE;
    }
    if (decoded[3] != 0U) {
        return H1_GATEWAY_PACKET_UNSUPPORTED_FLAGS;
    }
    payload_length = (size_t)decoded[8] | ((size_t)decoded[9] << 8U);
    expected_packet_length = H1_GATEWAY_HEADER_BYTES + payload_length + H1_GATEWAY_CRC_BYTES;
    if (payload_length > H1_GATEWAY_MAX_PAYLOAD_BYTES || expected_packet_length != decoded_length) {
        return H1_GATEWAY_PACKET_LENGTH_MISMATCH;
    }
    expected_crc = (uint32_t)decoded[decoded_length - 4U] |
                   ((uint32_t)decoded[decoded_length - 3U] << 8U) |
                   ((uint32_t)decoded[decoded_length - 2U] << 16U) |
                   ((uint32_t)decoded[decoded_length - 1U] << 24U);
    actual_crc = h1_gateway_crc32c(decoded, decoded_length - H1_GATEWAY_CRC_BYTES);
    if (expected_crc != actual_crc) {
        return H1_GATEWAY_PACKET_CRC_MISMATCH;
    }
    out_packet->type = (h1_gateway_packet_type_t)decoded[2];
    out_packet->request_id = (uint32_t)decoded[4] |
                             ((uint32_t)decoded[5] << 8U) |
                             ((uint32_t)decoded[6] << 16U) |
                             ((uint32_t)decoded[7] << 24U);
    out_packet->payload_length = (uint16_t)payload_length;
    memcpy(out_packet->payload, &decoded[H1_GATEWAY_HEADER_BYTES], payload_length);
    return H1_GATEWAY_PACKET_OK;
}

void h1_gateway_packet_stream_init(h1_gateway_packet_stream_t *stream) {
    h1_gateway_packet_stream_reset(stream);
}

void h1_gateway_packet_stream_reset(h1_gateway_packet_stream_t *stream) {
    if (stream == NULL) {
        return;
    }
    stream->encoded_length = 0U;
    stream->discarding_until_delimiter = false;
}

h1_gateway_packet_stream_result_t h1_gateway_packet_stream_push(
    h1_gateway_packet_stream_t *stream,
    uint8_t byte,
    h1_gateway_packet_t *out_packet,
    h1_gateway_packet_result_t *out_packet_result
) {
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
        result = h1_gateway_packet_decode(
            framed, stream->encoded_length + 1U, out_packet
        );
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

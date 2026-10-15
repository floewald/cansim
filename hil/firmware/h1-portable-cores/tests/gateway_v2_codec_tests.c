/* Synthetic envelopes, not executable session payloads. Checks stay enabled
 * under NDEBUG so Release cannot bless untested producer output. */
#include "../src/gateway_framing.h"
#include "h1/gateway_packet_v2.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define CHECK(condition)                                                                           \
    do {                                                                                           \
        if (!(condition)) {                                                                        \
            fprintf(stderr, "v2 codec check failed at line %d: %s\n", __LINE__, #condition);       \
            exit(EXIT_FAILURE);                                                                    \
        }                                                                                          \
    } while (0)

static void print_vector(const char *name, const h1_gateway_packet_v2_t *packet) {
    uint8_t framed[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t length = 0U, index;
    h1_gateway_packet_v2_t decoded;
    h1_gateway_packet_t legacy;
    CHECK(h1_gateway_v2_encode(packet, framed, sizeof(framed), &length) == H1_GATEWAY_PACKET_OK);
    CHECK(h1_gateway_v2_decode(framed, length, &decoded) == H1_GATEWAY_PACKET_OK);
    CHECK(decoded.type == packet->type && decoded.request_id == packet->request_id);
    CHECK(decoded.payload_length == packet->payload_length);
    CHECK(memcmp(decoded.payload, packet->payload, packet->payload_length) == 0);
    CHECK(h1_gateway_packet_decode(framed, length, &legacy) ==
          H1_GATEWAY_PACKET_UNSUPPORTED_VERSION);
    printf("%s ", name);
    for (index = 0U; index < length; ++index) {
        printf("%02x", framed[index]);
    }
    putchar('\n');
}

static void invalid_headers_leave_output_unchanged(void) {
    static const size_t offsets[] = {0U, 1U, 2U, 3U, 8U, 9U};
    static const uint8_t values[] = {1U, 1U, 0x7fU, 1U, 1U, 1U};
    size_t index;
    h1_gateway_packet_v2_t sentinel, output;
    memset(&sentinel, 0x5a, sizeof(sentinel));
    for (index = 0U; index < sizeof(offsets) / sizeof(offsets[0]); ++index) {
        uint8_t decoded[14] = {2U, 0U, 0x20U, 0U, 1U};
        uint8_t framed[H1_GATEWAY_MAX_FRAMED_BYTES];
        uint32_t crc;
        size_t length, byte;
        decoded[offsets[index]] = values[index];
        crc = h1_gateway_crc32c(decoded, 10U);
        for (byte = 0U; byte < 4U; ++byte) {
            decoded[10U + byte] = (uint8_t)(crc >> (byte * 8U));
        }
        CHECK(h1_cobs_encode(decoded, sizeof(decoded), framed, sizeof(framed) - 1U, &length) ==
              H1_GATEWAY_PACKET_OK);
        framed[length++] = 0U;
        memcpy(&output, &sentinel, sizeof(output));
        CHECK(h1_gateway_v2_decode(framed, length, &output) != H1_GATEWAY_PACKET_OK);
        CHECK(memcmp(&output, &sentinel, sizeof(output)) == 0);
    }
}

static void negative_and_stream_checks(void) {
    h1_gateway_packet_v2_t packet = {
        H1_GATEWAY_V2_START, UINT32_C(0x01020304), 3U, {0xaaU, 0U, 0x55U}};
    h1_gateway_packet_v2_t output, sentinel;
    h1_gateway_packet_t legacy = {H1_GATEWAY_PACKET_CAPABILITY_REQUEST, 1U, 0U, {0U}};
    uint8_t framed[H1_GATEWAY_MAX_FRAMED_BYTES], damaged[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t length, position, split;
    h1_gateway_v2_stream_t stream;
    h1_gateway_packet_result_t detail = H1_GATEWAY_PACKET_OK;
    memset(&sentinel, 0x5a, sizeof(sentinel));
    CHECK(h1_gateway_packet_encode(&legacy, framed, sizeof(framed), &length) ==
          H1_GATEWAY_PACKET_OK);
    memcpy(&output, &sentinel, sizeof(output));
    CHECK(h1_gateway_v2_decode(framed, length, &output) == H1_GATEWAY_PACKET_UNSUPPORTED_VERSION);
    CHECK(memcmp(&output, &sentinel, sizeof(output)) == 0);
    CHECK(h1_gateway_v2_encode(&packet, framed, sizeof(framed), &length) == H1_GATEWAY_PACKET_OK);
    for (position = 0U; position + 1U < length; ++position) {
        unsigned bit;
        for (bit = 0U; bit < 8U; ++bit) {
            memcpy(damaged, framed, length);
            damaged[position] ^= (uint8_t)(1U << bit);
            memcpy(&output, &sentinel, sizeof(output));
            CHECK(h1_gateway_v2_decode(damaged, length, &output) != H1_GATEWAY_PACKET_OK);
            CHECK(memcmp(&output, &sentinel, sizeof(output)) == 0);
        }
    }
    /* The scanner is byte-oriented; splitting caller batches must not reset it. */
    for (split = 0U; split <= length; ++split) {
        h1_gateway_v2_stream_init(&stream);
        for (position = 0U; position < split; ++position) {
            CHECK(
                h1_gateway_v2_stream_push(&stream, framed[position], &output, &detail) ==
                (position + 1U == length ? H1_GATEWAY_STREAM_PACKET : H1_GATEWAY_STREAM_NO_PACKET));
        }
        for (; position < length; ++position) {
            CHECK(
                h1_gateway_v2_stream_push(&stream, framed[position], &output, &detail) ==
                (position + 1U == length ? H1_GATEWAY_STREAM_PACKET : H1_GATEWAY_STREAM_NO_PACKET));
        }
        CHECK(output.type == packet.type && output.request_id == packet.request_id);
    }
    h1_gateway_v2_stream_reset(&stream);
    CHECK(h1_gateway_v2_stream_push(&stream, 0U, &output, &detail) == H1_GATEWAY_STREAM_NO_PACKET);
    CHECK(h1_gateway_v2_stream_push(&stream, 0xffU, &output, &detail) ==
          H1_GATEWAY_STREAM_NO_PACKET);
    CHECK(h1_gateway_v2_stream_push(&stream, 0U, &output, &detail) ==
          H1_GATEWAY_STREAM_PACKET_REJECTED);
    CHECK(detail == H1_GATEWAY_PACKET_COBS_MALFORMED);
    for (position = 0U; position < length; ++position) {
        CHECK(h1_gateway_v2_stream_push(&stream, framed[position], &output, &detail) ==
              (position + 1U == length ? H1_GATEWAY_STREAM_PACKET : H1_GATEWAY_STREAM_NO_PACKET));
    }
    CHECK(h1_gateway_v2_stream_push(&stream, framed[0], &output, &detail) ==
          H1_GATEWAY_STREAM_NO_PACKET);
    h1_gateway_v2_stream_reset(&stream);
    for (position = 0U; position < 129U; ++position) {
        CHECK(h1_gateway_v2_stream_push(&stream, 1U, &output, &detail) ==
              H1_GATEWAY_STREAM_NO_PACKET);
    }
    CHECK(h1_gateway_v2_stream_push(&stream, 1U, &output, &detail) ==
          H1_GATEWAY_STREAM_ENCODED_TOO_LARGE);
    CHECK(h1_gateway_v2_stream_push(&stream, 0U, &output, &detail) == H1_GATEWAY_STREAM_NO_PACKET);
    for (position = 0U; position < length; ++position) {
        CHECK(h1_gateway_v2_stream_push(&stream, framed[position], &output, &detail) ==
              (position + 1U == length ? H1_GATEWAY_STREAM_PACKET : H1_GATEWAY_STREAM_NO_PACKET));
    }
    memset(damaged, 0x5a, sizeof(damaged));
    position = 123U;
    CHECK(h1_gateway_v2_encode(&packet, damaged, 1U, &position) ==
          H1_GATEWAY_PACKET_OUTPUT_TOO_SMALL);
    CHECK(position == 123U && damaged[0] == 0x5aU);
    packet.payload_length = 115U;
    CHECK(h1_gateway_v2_encode(&packet, damaged, sizeof(damaged), &position) ==
          H1_GATEWAY_PACKET_INVALID_PACKET);
    CHECK(position == 123U && damaged[0] == 0x5aU);
    packet.payload_length = 0U;
    packet.type = (h1_gateway_v2_type_t)0x7f;
    CHECK(h1_gateway_v2_encode(&packet, damaged, sizeof(damaged), &position) ==
          H1_GATEWAY_PACKET_INVALID_PACKET);
}

int main(void) {
    static const h1_gateway_v2_type_t types[] = {
        H1_GATEWAY_V2_DISCOVER,  H1_GATEWAY_V2_DISCOVERY_REPORT,
        H1_GATEWAY_V2_EVIDENCE,  H1_GATEWAY_V2_TX_REQUEST,
        H1_GATEWAY_V2_TX_RESULT, H1_GATEWAY_V2_START,
        H1_GATEWAY_V2_READY,     H1_GATEWAY_V2_STOP,
        H1_GATEWAY_V2_STOPPED,   H1_GATEWAY_V2_REFUSED};
    static const char *names[] = {"discover", "report", "evidence", "tx_request", "tx_result",
                                  "start",    "ready",  "stop",     "stopped",    "refused"};
    h1_gateway_packet_v2_t packet = {
        H1_GATEWAY_V2_START, UINT32_C(0x01020304), 3U, {0xaaU, 0U, 0x55U}};
    size_t index;
    invalid_headers_leave_output_unchanged();
    negative_and_stream_checks();
    puts("# cansim-gateway-envelope-v2");
    for (index = 0U; index < sizeof(types) / sizeof(types[0]); ++index) {
        packet.type = types[index];
        print_vector(names[index], &packet);
    }
    packet.payload_length = H1_GATEWAY_MAX_PAYLOAD_BYTES;
    memset(packet.payload, 0xaa, sizeof(packet.payload));
    print_vector("maximum", &packet);
    packet.type = H1_GATEWAY_V2_DISCOVER;
    packet.payload_length = 0U;
    print_vector("empty", &packet);
    return EXIT_SUCCESS;
}

#include <assert.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "h1/gateway_core.h"
#include "h1/gateway_evidence_queue.h"
#include "h1/gateway_payload.h"
#include "h1/gateway_runtime.h"
#include "h1/gateway_session.h"
#include "h1/gateway_tx_session.h"
#include "h1/motor_ecu.h"
#include "h1/servo_actuator.h"

/* Test-only COBS construction permits valid-CRC invalid-header cases. */
static size_t cobs_encode_for_test(
    const uint8_t *input,
    size_t input_length,
    uint8_t *output
) {
    size_t read_index = 0U;
    size_t write_index = 1U;
    size_t code_index = 0U;
    uint8_t code = 1U;
    while (read_index < input_length) {
        if (input[read_index] == 0U) {
            output[code_index] = code;
            code_index = write_index++;
            code = 1U;
        } else {
            output[write_index++] = input[read_index];
            ++code;
            if (code == UINT8_MAX) {
                output[code_index] = code;
                code_index = write_index++;
                code = 1U;
            }
        }
        ++read_index;
    }
    output[code_index] = code;
    output[write_index++] = 0U;
    return write_index;
}

static size_t make_framed_envelope_for_test(
    uint8_t major,
    uint8_t minor,
    uint8_t type,
    uint8_t flags,
    uint32_t request_id,
    uint16_t declared_payload_length,
    const uint8_t *actual_payload,
    size_t actual_payload_length,
    uint8_t *out_framed
) {
    uint8_t decoded[H1_GATEWAY_MAX_DECODED_BYTES];
    size_t decoded_length = H1_GATEWAY_HEADER_BYTES + actual_payload_length;
    uint32_t crc;
    assert(actual_payload_length <= H1_GATEWAY_MAX_PAYLOAD_BYTES);
    decoded[0] = major;
    decoded[1] = minor;
    decoded[2] = type;
    decoded[3] = flags;
    decoded[4] = (uint8_t)(request_id & UINT32_C(0xFF));
    decoded[5] = (uint8_t)((request_id >> 8U) & UINT32_C(0xFF));
    decoded[6] = (uint8_t)((request_id >> 16U) & UINT32_C(0xFF));
    decoded[7] = (uint8_t)((request_id >> 24U) & UINT32_C(0xFF));
    decoded[8] = (uint8_t)(declared_payload_length & UINT16_C(0xFF));
    decoded[9] = (uint8_t)(declared_payload_length >> 8U);
    if (actual_payload_length != 0U) {
        memcpy(&decoded[H1_GATEWAY_HEADER_BYTES], actual_payload, actual_payload_length);
    }
    crc = h1_gateway_crc32c(decoded, decoded_length);
    decoded[decoded_length++] = (uint8_t)(crc & UINT32_C(0xFF));
    decoded[decoded_length++] = (uint8_t)((crc >> 8U) & UINT32_C(0xFF));
    decoded[decoded_length++] = (uint8_t)((crc >> 16U) & UINT32_C(0xFF));
    decoded[decoded_length++] = (uint8_t)((crc >> 24U) & UINT32_C(0xFF));
    return cobs_encode_for_test(decoded, decoded_length, out_framed);
}

static h1_gateway_runtime_uart_result_t feed_runtime_packet(
    h1_gateway_runtime_t *runtime,
    const h1_gateway_packet_t *packet,
    uint64_t software_receive_time_us
) {
    uint8_t framed[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t framed_length = 0U;
    size_t index;
    h1_gateway_runtime_uart_result_t result = H1_GATEWAY_RUNTIME_UART_NO_PACKET;

    assert(h1_gateway_packet_encode(packet, framed, sizeof(framed), &framed_length) ==
           H1_GATEWAY_PACKET_OK);
    for (index = 0U; index < framed_length; ++index) {
        result = h1_gateway_runtime_receive_uart_byte(runtime, framed[index], software_receive_time_us);
        if (index + 1U != framed_length) {
            assert(result == H1_GATEWAY_RUNTIME_UART_NO_PACKET);
        }
    }
    return result;
}

typedef struct {
    bool called;
    h1_can_frame_t frame;
    bool accept;
} test_enqueue_capture_t;

static bool capture_enqueue(void *context, const h1_can_frame_t *frame) {
    test_enqueue_capture_t *capture = context;
    assert(capture != NULL && frame != NULL);
    capture->called = true;
    capture->frame = *frame;
    return capture->accept;
}

typedef struct {
    h1_gateway_packet_t packets[16];
    size_t count;
    size_t fail_at;
} test_wire_capture_t;

static bool capture_wire_write(void *context, const h1_gateway_packet_t *packet) {
    test_wire_capture_t *capture = context;
    assert(capture != NULL && packet != NULL);
    if (capture->count == capture->fail_at) {
        return false;
    }
    assert(capture->count < sizeof(capture->packets) / sizeof(capture->packets[0]));
    capture->packets[capture->count++] = *packet;
    return true;
}

static void test_gateway_packet_matches_shared_rust_golden_vector(void) {
    static const uint8_t expected[] = {
        0x02U, 0x01U, 0x02U, 0x01U, 0x06U, 0x04U, 0x03U, 0x02U, 0x01U, 0x03U,
        0x02U, 0xAAU, 0x06U, 0x55U, 0x37U, 0x83U, 0xFFU, 0x10U, 0x00U,
    };
    const h1_gateway_packet_t packet = {
        .type = H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        .request_id = UINT32_C(0x01020304),
        .payload_length = 3U,
        .payload = {0xAAU, 0x00U, 0x55U},
    };
    h1_gateway_packet_t decoded;
    uint8_t actual[sizeof(expected)];
    size_t actual_length = 0U;

    assert(h1_gateway_crc32c((const uint8_t *)"123456789", 9U) == UINT32_C(0xE3069283));
    assert(h1_gateway_packet_encode(&packet, actual, sizeof(actual), &actual_length) ==
           H1_GATEWAY_PACKET_OK);
    assert(actual_length == sizeof(expected));
    assert(memcmp(actual, expected, sizeof(expected)) == 0);
    assert(h1_gateway_packet_decode(expected, sizeof(expected), &decoded) == H1_GATEWAY_PACKET_OK);
    assert(decoded.type == H1_GATEWAY_PACKET_CAPABILITY_REQUEST);
    assert(decoded.request_id == UINT32_C(0x01020304));
    assert(decoded.payload_length == 3U);
    assert(memcmp(decoded.payload, packet.payload, packet.payload_length) == 0);
}

static void test_gateway_stays_disarmed_and_never_turns_valid_tx_into_can_activity(void) {
    const h1_gateway_packet_t tx_request = {
        .type = H1_GATEWAY_PACKET_TX_REQUEST,
        .request_id = 7U,
        .payload_length = 1U,
        .payload = {0x42U},
    };
    h1_gateway_core_t gateway;
    h1_gateway_capabilities_t capabilities;
    h1_gateway_packet_t decoded;
    h1_gateway_packet_result_t packet_result;
    uint8_t framed[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t framed_length = 0U;

    h1_gateway_core_init(&gateway);
    assert(!gateway.application_tx_armed);
    capabilities = h1_gateway_core_capabilities();
    assert(capabilities.supports_classic_can);
    assert(!capabilities.supports_can_fd);
    assert(capabilities.nominal_bitrate == 500000U);

    assert(h1_gateway_packet_encode(&tx_request, framed, sizeof(framed), &framed_length) ==
           H1_GATEWAY_PACKET_OK);
    assert(h1_gateway_core_receive_framed(
               &gateway,
               framed,
               framed_length,
               &decoded,
               &packet_result
           ) == H1_GATEWAY_RX_TX_REJECTED_DISARMED);
    assert(packet_result == H1_GATEWAY_PACKET_OK);
    assert(decoded.type == H1_GATEWAY_PACKET_TX_REQUEST);
    assert(!gateway.application_tx_armed);

    framed[framed_length - 2U] ^= 1U;
    assert(h1_gateway_core_receive_framed(
               &gateway,
               framed,
               framed_length,
               NULL,
               &packet_result
           ) == H1_GATEWAY_RX_PACKET_REJECTED);
    assert(packet_result == H1_GATEWAY_PACKET_CRC_MISMATCH);
    assert(gateway.rejected_packet_count == 1U);
}

static void test_gateway_payloads_match_the_h1_4a_capability_and_observation_bodies(void) {
    const h1_gateway_event_metadata_t metadata = {
        .boot_id = 1U,
        .configuration_epoch = 2U,
        .stream_sequence = 3U,
        .device_time_us = 4U,
        .timestamp_provenance = H1_GATEWAY_TIMESTAMP_SOFTWARE_RECEIVE,
    };
    static const uint8_t expected_capabilities[] = {
        0x01U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U,
        0x02U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U,
        0x03U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U,
        0x04U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U,
        0x00U, 0x20U, 0xA1U, 0x07U, 0x00U, 0x01U,
    };
    static const uint8_t expected_observation[] = {
        0x01U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U,
        0x02U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U,
        0x03U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U,
        0x04U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U, 0x00U,
        0x00U, 0x01U, 0x00U, 0x01U, 0x01U, 0x03U, 0xD5U, 0x02U, 0x01U,
    };
    const h1_can_frame_t frame = {
        .identifier = 0x101U,
        .is_extended = false,
        .is_remote = false,
        .dlc = 3U,
        .data = {0xD5U, 0x02U, 0x01U},
    };
    h1_gateway_packet_t packet;

    assert(h1_gateway_payload_build_capabilities(9U, &metadata, &packet) ==
           H1_GATEWAY_PAYLOAD_OK);
    assert(packet.type == H1_GATEWAY_PACKET_CAPABILITIES && packet.request_id == 9U);
    assert(packet.payload_length == sizeof(expected_capabilities));
    assert(memcmp(packet.payload, expected_capabilities, sizeof(expected_capabilities)) == 0);

    assert(h1_gateway_payload_build_observed_classic(
               &metadata, H1_GATEWAY_CAPTURE_BUS, &frame, &packet
           ) == H1_GATEWAY_PAYLOAD_OK);
    assert(packet.type == H1_GATEWAY_PACKET_EVENT && packet.request_id == 0U);
    assert(packet.payload_length == sizeof(expected_observation));
    assert(memcmp(packet.payload, expected_observation, sizeof(expected_observation)) == 0);
}

static void test_gateway_payloads_encode_typed_health_controller_and_loss(void) {
    const h1_gateway_event_metadata_t metadata = {
        .boot_id = 1U,
        .configuration_epoch = 2U,
        .stream_sequence = 3U,
        .device_time_us = 4U,
        .timestamp_provenance = H1_GATEWAY_TIMESTAMP_SOFTWARE_RECEIVE,
    };
    h1_gateway_packet_t packet;

    assert(h1_gateway_payload_build_health(
               &metadata, H1_GATEWAY_HEALTH_DEGRADED, &packet
           ) == H1_GATEWAY_PAYLOAD_OK);
    assert(packet.type == H1_GATEWAY_PACKET_EVENT && packet.request_id == 0U);
    assert(packet.payload_length == H1_GATEWAY_METADATA_BYTES + 2U);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_HEALTH);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 1U] == H1_GATEWAY_HEALTH_DEGRADED);

    assert(h1_gateway_payload_build_controller_state(
               &metadata, H1_GATEWAY_CONTROLLER_BUS_OFF, &packet
           ) == H1_GATEWAY_PAYLOAD_OK);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_CONTROLLER_STATE);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 1U] == H1_GATEWAY_CONTROLLER_BUS_OFF);

    assert(h1_gateway_payload_build_loss(&metadata, true, 2U, &packet) ==
           H1_GATEWAY_PAYLOAD_OK);
    assert(packet.payload_length == H1_GATEWAY_METADATA_BYTES + 6U);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_LOSS);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 1U] == 0U);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 2U] == 2U);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 3U] == 0U);

    assert(h1_gateway_payload_build_loss(&metadata, false, 0U, &packet) ==
           H1_GATEWAY_PAYLOAD_OK);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 1U] == 1U);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 2U] == 0U);
    assert(h1_gateway_payload_build_loss(&metadata, true, 0U, &packet) ==
           H1_GATEWAY_PAYLOAD_INVALID_FRAME);
}

static void test_gateway_parses_only_h2_fixture_tx_controls(void) {
    h1_gateway_packet_t packet = {
        .type = H1_GATEWAY_PACKET_TX_REQUEST,
        .request_id = 7U,
    };
    h1_gateway_tx_control_t control;

    packet.payload_length = 1U;
    packet.payload[0] = H1_GATEWAY_TX_CONTROL_ARM;
    assert(h1_gateway_payload_parse_tx_control(&packet, &control) == H1_GATEWAY_PAYLOAD_OK);
    assert(control.kind == H1_GATEWAY_TX_CONTROL_ARM);

    packet.payload_length = 20U;
    packet.payload[0] = H1_GATEWAY_TX_CONTROL_MOVE_TO;
    packet.payload[1] = 1U;
    packet.payload[17] = 0xD5U;
    packet.payload[18] = 0x02U;
    packet.payload[19] = 1U;
    assert(h1_gateway_payload_parse_tx_control(&packet, &control) == H1_GATEWAY_PAYLOAD_OK);
    assert(control.kind == H1_GATEWAY_TX_CONTROL_MOVE_TO);
    assert(control.grant_id[0] == 1U);
    assert(control.target_ticks == 725U);

    packet.payload[19] = 0U;
    assert(h1_gateway_payload_parse_tx_control(&packet, &control) ==
           H1_GATEWAY_PAYLOAD_INVALID_REQUEST);
    packet.payload[19] = 1U;
    packet.payload[17] = 0xE9U;
    packet.payload[18] = 0x03U;
    assert(h1_gateway_payload_parse_tx_control(&packet, &control) ==
           H1_GATEWAY_PAYLOAD_INVALID_REQUEST);

    packet.payload_length = 17U;
    packet.payload[0] = H1_GATEWAY_TX_CONTROL_DISARM;
    assert(h1_gateway_payload_parse_tx_control(&packet, &control) == H1_GATEWAY_PAYLOAD_OK);
    assert(control.kind == H1_GATEWAY_TX_CONTROL_DISARM);
    packet.payload[1] = 0U;
    assert(h1_gateway_payload_parse_tx_control(&packet, &control) ==
           H1_GATEWAY_PAYLOAD_INVALID_REQUEST);
}

static void test_gateway_h2_result_packets_keep_grant_and_controller_facts_distinct(void) {
    const h1_gateway_event_metadata_t metadata = {
        .boot_id = 11U,
        .configuration_epoch = 12U,
        .stream_sequence = 13U,
        .device_time_us = 14U,
        .timestamp_provenance = H1_GATEWAY_TIMESTAMP_SOFTWARE_RECEIVE,
    };
    const uint8_t grant_id[16] = {7U};
    h1_gateway_packet_t packet;

    assert(h1_gateway_payload_build_arm_grant(4U, &metadata, grant_id, 99U, &packet) ==
           H1_GATEWAY_PAYLOAD_OK);
    assert(packet.type == H1_GATEWAY_PACKET_TX_RESULT && packet.request_id == 4U);
    assert(packet.payload_length == H1_GATEWAY_METADATA_BYTES + 25U);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_TX_RESULT_ARM_GRANT);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 1U] == 7U);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 17U] == 99U);

    assert(h1_gateway_payload_build_tx_accepted(8U, &metadata, 99U, &packet) ==
           H1_GATEWAY_PAYLOAD_OK);
    assert(packet.payload_length == H1_GATEWAY_METADATA_BYTES + 9U);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_TX_RESULT_ACCEPTED);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 1U] == 99U);
    assert(h1_gateway_payload_build_tx_terminal(
               8U, &metadata, 99U, H1_GATEWAY_TX_TERMINAL_SUCCESS, &packet
           ) == H1_GATEWAY_PAYLOAD_OK);
    assert(packet.payload_length == H1_GATEWAY_METADATA_BYTES + 10U);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_TX_RESULT_TERMINAL);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 1U] == 99U);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 9U] == H1_GATEWAY_TX_TERMINAL_SUCCESS);

    assert(h1_gateway_payload_build_disarmed(9U, &metadata, &packet) ==
           H1_GATEWAY_PAYLOAD_OK);
    assert(packet.payload_length == H1_GATEWAY_METADATA_BYTES + 1U);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_TX_RESULT_DISARMED);
    assert(h1_gateway_payload_build_tx_rejected(
               10U,
               &metadata,
               H1_GATEWAY_TX_REJECTION_CONTROLLER_QUEUE_UNAVAILABLE,
               &packet
           ) == H1_GATEWAY_PAYLOAD_OK);
    assert(packet.payload_length == H1_GATEWAY_METADATA_BYTES + 2U);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_TX_RESULT_REJECTED);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 1U] ==
           H1_GATEWAY_TX_REJECTION_CONTROLLER_QUEUE_UNAVAILABLE);

    assert(h1_gateway_payload_build_arm_grant(4U, &metadata, grant_id, 14U, &packet) ==
           H1_GATEWAY_PAYLOAD_INVALID_REQUEST);
    assert(h1_gateway_payload_build_tx_terminal(
               8U, &metadata, 99U, (h1_gateway_tx_terminal_outcome_t)6, &packet
           ) == H1_GATEWAY_PAYLOAD_INVALID_FRAME);
    assert(h1_gateway_payload_build_tx_rejected(
               8U, &metadata, (h1_gateway_tx_rejection_reason_t)8, &packet
           ) == H1_GATEWAY_PAYLOAD_INVALID_FRAME);
}

static void test_gateway_h2_grant_admits_one_target_only_before_expiry(void) {
    const uint8_t grant_id[16] = {1U};
    h1_gateway_tx_session_t session;
    test_enqueue_capture_t capture = {.accept = true};
    h1_gateway_tx_control_t control = {
        .kind = H1_GATEWAY_TX_CONTROL_MOVE_TO,
        .grant_id = {1U},
        .target_ticks = 725U,
    };

    h1_gateway_tx_session_init(&session);
    assert(h1_gateway_tx_session_apply(&session, &control, 10U) ==
           H1_GATEWAY_TX_SESSION_REJECTED_INACTIVE);
    assert(h1_gateway_tx_session_arm(&session, grant_id, 10U, 20U) ==
           H1_GATEWAY_TX_SESSION_ARMED);
    control.grant_id[0] = 2U;
    assert(h1_gateway_tx_session_apply(&session, &control, 11U) ==
           H1_GATEWAY_TX_SESSION_REJECTED_GRANT_MISMATCH);
    control.grant_id[0] = 1U;
    assert(h1_gateway_tx_session_apply(&session, &control, 11U) ==
           H1_GATEWAY_TX_SESSION_MOVE_TO_ADMITTED);
    assert(h1_gateway_tx_session_enqueue_motor_target(
               &session, control.target_ticks, 11U, capture_enqueue, &capture
           ) ==
           H1_GATEWAY_TX_SESSION_MOVE_TO_ENQUEUE_AUTHORIZED);
    assert(capture.called);
    assert(capture.frame.identifier == H1_MOTOR_COMMAND_ID && capture.frame.dlc == 3U);
    assert(capture.frame.data[0] == 0xD5U && capture.frame.data[1] == 0x02U &&
           capture.frame.data[2] == 1U);
    assert(h1_gateway_tx_session_apply(&session, &control, 12U) ==
           H1_GATEWAY_TX_SESSION_REJECTED_ALREADY_ADMITTED);
    control.kind = H1_GATEWAY_TX_CONTROL_DISARM;
    assert(h1_gateway_tx_session_apply(&session, &control, 13U) ==
           H1_GATEWAY_TX_SESSION_DISARMED);
    assert(h1_gateway_tx_session_apply(&session, &control, 14U) ==
           H1_GATEWAY_TX_SESSION_REJECTED_INACTIVE);

    assert(h1_gateway_tx_session_arm(&session, grant_id, 30U, 40U) ==
           H1_GATEWAY_TX_SESSION_ARMED);
    control.kind = H1_GATEWAY_TX_CONTROL_MOVE_TO;
    assert(h1_gateway_tx_session_apply(&session, &control, 40U) ==
           H1_GATEWAY_TX_SESSION_REJECTED_EXPIRED);
    assert(!session.armed);

    assert(h1_gateway_tx_session_arm(&session, grant_id, 50U, 60U) ==
           H1_GATEWAY_TX_SESSION_ARMED);
    assert(h1_gateway_tx_session_apply(&session, &control, 51U) ==
           H1_GATEWAY_TX_SESSION_MOVE_TO_ADMITTED);
    capture.called = false;
    assert(h1_gateway_tx_session_enqueue_motor_target(
               &session, control.target_ticks, 60U, capture_enqueue, &capture
           ) ==
           H1_GATEWAY_TX_SESSION_REJECTED_EXPIRED);
    assert(!capture.called);
    assert(!session.armed);
}

static void test_gateway_rejects_nonempty_or_zero_id_capability_requests(void) {
    h1_gateway_core_t gateway;
    h1_gateway_packet_t request = {
        .type = H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        .request_id = 0U,
        .payload_length = 0U,
    };
    h1_gateway_packet_result_t packet_result;
    uint8_t framed[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t framed_length = 0U;

    h1_gateway_core_init(&gateway);
    assert(h1_gateway_packet_encode(&request, framed, sizeof(framed), &framed_length) ==
           H1_GATEWAY_PACKET_OK);
    assert(h1_gateway_core_receive_framed(
               &gateway, framed, framed_length, NULL, &packet_result
           ) == H1_GATEWAY_RX_PACKET_REJECTED);
    request.request_id = 1U;
    request.payload_length = 1U;
    request.payload[0] = 0x42U;
    assert(h1_gateway_packet_encode(&request, framed, sizeof(framed), &framed_length) ==
           H1_GATEWAY_PACKET_OK);
    assert(h1_gateway_core_receive_framed(
               &gateway, framed, framed_length, NULL, &packet_result
           ) == H1_GATEWAY_RX_PACKET_REJECTED);
    assert(gateway.rejected_packet_count == 2U);
}

static void test_gateway_stream_recovers_after_fragmentation_and_bad_packet(void) {
    const h1_gateway_packet_t request = {
        .type = H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        .request_id = 9U,
        .payload_length = 0U,
    };
    h1_gateway_packet_stream_t stream;
    h1_gateway_packet_t decoded;
    h1_gateway_packet_result_t packet_result;
    uint8_t framed[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t framed_length = 0U;
    size_t index;

    assert(h1_gateway_packet_encode(&request, framed, sizeof(framed), &framed_length) ==
           H1_GATEWAY_PACKET_OK);
    h1_gateway_packet_stream_init(&stream);
    for (index = 0U; index < framed_length - 1U; ++index) {
        assert(h1_gateway_packet_stream_push(
                   &stream, framed[index], &decoded, &packet_result
               ) == H1_GATEWAY_STREAM_NO_PACKET);
    }
    assert(h1_gateway_packet_stream_push(
               &stream, framed[framed_length - 1U], &decoded, &packet_result
           ) == H1_GATEWAY_STREAM_PACKET);
    assert(packet_result == H1_GATEWAY_PACKET_OK && decoded.request_id == request.request_id);

    /* Keep the delimiter intact: this is one corrupt packet, not two packets. */
    framed[1] = framed[1] == UINT8_MAX ? UINT8_C(0xFE) : UINT8_MAX;
    for (index = 0U; index < framed_length - 1U; ++index) {
        assert(h1_gateway_packet_stream_push(
                   &stream, framed[index], &decoded, &packet_result
               ) == H1_GATEWAY_STREAM_NO_PACKET);
    }
    assert(h1_gateway_packet_stream_push(
               &stream, framed[framed_length - 1U], &decoded, &packet_result
           ) == H1_GATEWAY_STREAM_PACKET_REJECTED);
    assert(packet_result != H1_GATEWAY_PACKET_OK);

    assert(h1_gateway_packet_encode(&request, framed, sizeof(framed), &framed_length) ==
           H1_GATEWAY_PACKET_OK);
    for (index = 0U; index < framed_length; ++index) {
        const h1_gateway_packet_stream_result_t result = h1_gateway_packet_stream_push(
            &stream, framed[index], &decoded, &packet_result
        );
        if (index + 1U == framed_length) {
            assert(result == H1_GATEWAY_STREAM_PACKET);
        } else {
            assert(result == H1_GATEWAY_STREAM_NO_PACKET);
        }
    }
    assert(packet_result == H1_GATEWAY_PACKET_OK && decoded.request_id == request.request_id);
}

static void test_gateway_session_requires_report_write_before_evidence_and_marks_recovery_loss(void) {
    const h1_gateway_packet_t request = {
        .type = H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        .request_id = 9U,
        .payload_length = 0U,
    };
    h1_gateway_session_t session;
    h1_gateway_metadata_source_t metadata_source;
    h1_gateway_evidence_queue_t queue;
    h1_gateway_packet_t packet;
    const h1_can_frame_t frame = {
        .identifier = 0x101U,
        .is_extended = false,
        .is_remote = false,
        .dlc = 0U,
    };

    h1_gateway_session_init(&session);
    h1_gateway_metadata_source_init(&metadata_source, 1U, 2U);
    assert(!h1_gateway_session_is_active(&session));
    assert(h1_gateway_session_receive_packet(&session, &request, &metadata_source, 4U, &packet) ==
           H1_GATEWAY_SESSION_CAPABILITY_RESPONSE_READY);
    assert(packet.type == H1_GATEWAY_PACKET_CAPABILITIES && packet.request_id == request.request_id);
    assert(packet.payload[16] == 0U);
    assert(!h1_gateway_session_is_active(&session));
    assert(h1_gateway_session_receive_packet(&session, &request, &metadata_source, 4U, &packet) ==
           H1_GATEWAY_SESSION_PACKET_REJECTED);
    assert(metadata_source.next_stream_sequence == 1U);
    h1_gateway_session_capability_write_complete(&session, false);
    assert(!h1_gateway_session_is_active(&session));

    assert(h1_gateway_session_receive_packet(&session, &request, &metadata_source, 5U, &packet) ==
           H1_GATEWAY_SESSION_CAPABILITY_RESPONSE_READY);
    assert(packet.payload[16] == 1U);
    h1_gateway_session_capability_write_complete(&session, true);
    assert(h1_gateway_session_is_active(&session));
    assert(h1_gateway_session_receive_packet(&session, &request, &metadata_source, 6U, &packet) ==
           H1_GATEWAY_SESSION_CAPABILITY_RESPONSE_READY);
    assert(packet.payload[16] == 2U);
    assert(h1_gateway_session_is_active(&session));
    assert(h1_gateway_session_receive_packet(&session, &request, &metadata_source, 6U, &packet) ==
           H1_GATEWAY_SESSION_PACKET_REJECTED);
    assert(metadata_source.next_stream_sequence == 3U);
    h1_gateway_session_capability_write_complete(&session, true);
    assert(h1_gateway_session_is_active(&session));
    assert(h1_gateway_session_take_reconnect_loss(&session));
    assert(!h1_gateway_session_take_reconnect_loss(&session));

    h1_gateway_evidence_queue_init(&queue, &metadata_source);
    h1_gateway_evidence_queue_note_unknown_loss(&queue);
    assert(h1_gateway_evidence_queue_push_observation(&queue, &frame, 7U) ==
           H1_GATEWAY_EVIDENCE_RETAINED);
    assert(h1_gateway_evidence_queue_pop(&queue, &packet));
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_LOSS);
    assert(packet.payload[16] == 3U);
    assert(h1_gateway_evidence_queue_pop(&queue, &packet));
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_OBSERVED_CLASSIC);
    assert(packet.payload[16] == 4U);
}

static void test_evidence_queue_surfaces_loss_before_a_later_observation(void) {
    const h1_can_frame_t frame = {
        .identifier = 0x101U,
        .is_extended = false,
        .is_remote = false,
        .dlc = 1U,
        .data = {0x42U},
    };
    h1_gateway_evidence_queue_t queue;
    h1_gateway_metadata_source_t metadata_source;
    h1_gateway_packet_t packet;
    unsigned int index;

    h1_gateway_metadata_source_init(&metadata_source, 1U, 2U);
    h1_gateway_evidence_queue_init(&queue, &metadata_source);
    for (index = 0U; index < H1_GATEWAY_EVIDENCE_QUEUE_CAPACITY; ++index) {
        assert(h1_gateway_evidence_queue_push_observation(&queue, &frame, index) ==
               H1_GATEWAY_EVIDENCE_RETAINED);
    }
    assert(h1_gateway_evidence_queue_push_observation(&queue, &frame, 10U) ==
           H1_GATEWAY_EVIDENCE_DROPPED_QUEUE_FULL);
    assert(h1_gateway_evidence_queue_pop(&queue, &packet));
    assert(h1_gateway_evidence_queue_push_observation(&queue, &frame, 11U) ==
           H1_GATEWAY_EVIDENCE_DROPPED_QUEUE_FULL);
    assert(h1_gateway_evidence_queue_pop(&queue, &packet));
    assert(h1_gateway_evidence_queue_push_observation(&queue, &frame, 12U) ==
           H1_GATEWAY_EVIDENCE_RETAINED);

    assert(h1_gateway_evidence_queue_pop(&queue, &packet));
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_OBSERVED_CLASSIC);
    assert(packet.payload[16] == 2U);
    assert(h1_gateway_evidence_queue_pop(&queue, &packet));
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_OBSERVED_CLASSIC);
    assert(packet.payload[16] == 3U);
    assert(h1_gateway_evidence_queue_pop(&queue, &packet));
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_LOSS);
    assert(packet.payload[16] == 4U);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 1U] == 0U);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES + 2U] == 2U);
    assert(h1_gateway_evidence_queue_pop(&queue, &packet));
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_OBSERVED_CLASSIC);
    assert(packet.payload[16] == 5U);
}

static void test_evidence_queue_owns_reconnect_loss_sequence(void) {
    const h1_can_frame_t frame = {
        .identifier = 0x101U,
        .is_extended = false,
        .is_remote = false,
        .dlc = 0U,
    };
    h1_gateway_evidence_queue_t queue;
    h1_gateway_metadata_source_t metadata_source;
    h1_gateway_packet_t packet;

    h1_gateway_metadata_source_init(&metadata_source, 1U, 2U);
    h1_gateway_evidence_queue_init(&queue, &metadata_source);
    h1_gateway_evidence_queue_note_unknown_loss(&queue);
    assert(h1_gateway_evidence_queue_push_observation(&queue, &frame, 10U) ==
           H1_GATEWAY_EVIDENCE_RETAINED);
    assert(h1_gateway_evidence_queue_pop(&queue, &packet));
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_LOSS);
    assert(packet.payload[16] == 0U);
    assert(h1_gateway_evidence_queue_pop(&queue, &packet));
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_OBSERVED_CLASSIC);
    assert(packet.payload[16] == 1U);
}

static void test_gateway_runtime_gates_evidence_on_report_write_and_discloses_recovery(void) {
    const h1_gateway_packet_t capability_request = {
        .type = H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        .request_id = 7U,
        .payload_length = 0U,
    };
    const h1_gateway_packet_t tx_request = {
        .type = H1_GATEWAY_PACKET_TX_REQUEST,
        .request_id = 8U,
        .payload_length = 0U,
    };
    const h1_can_frame_t frame = {
        .identifier = 0x123U,
        .is_extended = false,
        .is_remote = false,
        .dlc = 1U,
        .data = {0x5AU},
    };
    h1_gateway_runtime_t runtime;
    h1_gateway_packet_t packet;

    h1_gateway_runtime_init(&runtime, 7U, 11U);
    assert(h1_gateway_runtime_observe_classic(&runtime, &frame, 10U) ==
           H1_GATEWAY_RUNTIME_EVIDENCE_IGNORED_SESSION_NOT_ACTIVE);

    assert(feed_runtime_packet(&runtime, &capability_request, 20U) ==
           H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    assert(h1_gateway_runtime_peek_capability_response(&runtime, &packet));
    assert(packet.type == H1_GATEWAY_PACKET_CAPABILITIES && packet.payload[16] == 0U);
    h1_gateway_runtime_capability_write_complete(&runtime, false);

    assert(feed_runtime_packet(&runtime, &capability_request, 30U) ==
           H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    assert(h1_gateway_runtime_peek_capability_response(&runtime, &packet));
    assert(packet.payload[16] == 1U);
    h1_gateway_runtime_capability_write_complete(&runtime, true);
    assert(feed_runtime_packet(&runtime, &tx_request, 35U) ==
           H1_GATEWAY_RUNTIME_UART_PACKET_REJECTED);
    h1_gateway_runtime_note_unknown_loss(&runtime);
    assert(h1_gateway_runtime_observe_classic(&runtime, &frame, 40U) ==
           H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);

    assert(h1_gateway_runtime_pop_evidence(&runtime, &packet));
    assert(packet.type == H1_GATEWAY_PACKET_EVENT);
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_LOSS);
    assert(packet.payload[16] == 2U);
    assert(h1_gateway_runtime_pop_evidence(&runtime, &packet));
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_OBSERVED_CLASSIC);
    assert(packet.payload[16] == 3U);
    assert(!h1_gateway_runtime_pop_evidence(&runtime, &packet));
}

static void test_gateway_runtime_exposes_h2_requests_only_after_explicit_enablement(void) {
    const h1_gateway_packet_t capability_request = {
        .type = H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        .request_id = 7U,
        .payload_length = 0U,
    };
    const h1_gateway_packet_t arm_request = {
        .type = H1_GATEWAY_PACKET_TX_REQUEST,
        .request_id = 8U,
        .payload_length = 1U,
        .payload = {H1_GATEWAY_TX_CONTROL_ARM},
    };
    h1_gateway_runtime_t runtime;
    h1_gateway_packet_t taken;

    h1_gateway_runtime_init(&runtime, 7U, 11U);
    assert(feed_runtime_packet(&runtime, &capability_request, 20U) ==
           H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    h1_gateway_runtime_capability_write_complete(&runtime, true);
    assert(feed_runtime_packet(&runtime, &arm_request, 21U) ==
           H1_GATEWAY_RUNTIME_UART_PACKET_REJECTED);
    assert(!h1_gateway_runtime_take_h2_tx_request(&runtime, &taken));

    h1_gateway_runtime_enable_h2_control(&runtime);
    assert(feed_runtime_packet(&runtime, &arm_request, 22U) ==
           H1_GATEWAY_RUNTIME_H2_TX_REQUEST_READY);
    assert(h1_gateway_runtime_take_h2_tx_request(&runtime, &taken));
    assert(taken.type == H1_GATEWAY_PACKET_TX_REQUEST && taken.request_id == 8U);
    assert(taken.payload_length == 1U && taken.payload[0] == H1_GATEWAY_TX_CONTROL_ARM);
    assert(!h1_gateway_runtime_take_h2_tx_request(&runtime, &taken));
}

static void test_gateway_runtime_refresh_preserves_capture_and_fails_closed_on_write_failure(void) {
    h1_gateway_packet_t request = {
        .type = H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        .request_id = 1U,
        .payload_length = 0U,
    };
    const h1_can_frame_t frame = {.identifier = 0x101U, .dlc = 0U};
    const uint8_t grant_id[16] = {7U};
    h1_gateway_runtime_t runtime;
    h1_gateway_packet_t response;

    h1_gateway_runtime_init(&runtime, 7U, 11U);
    assert(feed_runtime_packet(&runtime, &request, 10U) ==
           H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    assert(h1_gateway_runtime_observe_classic(&runtime, &frame, 11U) ==
           H1_GATEWAY_RUNTIME_EVIDENCE_IGNORED_SESSION_NOT_ACTIVE);
    assert(h1_gateway_runtime_receive_uart_byte(&runtime, 0U, 11U) ==
           H1_GATEWAY_RUNTIME_UART_PACKET_REJECTED);
    h1_gateway_runtime_capability_write_complete(&runtime, true);
    assert(h1_gateway_runtime_observe_classic(&runtime, &frame, 12U) ==
           H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);

    /* A new host reopens serial while this boot's capture remains active. */
    request.request_id = 99U;
    assert(feed_runtime_packet(&runtime, &request, 13U) ==
           H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    assert(h1_gateway_runtime_peek_capability_response(&runtime, &response));
    assert(response.type == H1_GATEWAY_PACKET_CAPABILITIES && response.request_id == 99U);
    assert(response.payload[16] == 2U);
    assert(h1_gateway_session_is_active(&runtime.session));
    assert(h1_gateway_runtime_observe_classic(&runtime, &frame, 14U) ==
           H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);
    assert(h1_gateway_runtime_receive_uart_byte(&runtime, 0U, 14U) ==
           H1_GATEWAY_RUNTIME_UART_PACKET_REJECTED);
    h1_gateway_runtime_capability_write_complete(&runtime, true);
    assert(h1_gateway_session_is_active(&runtime.session));
    assert(!runtime.h2_control_enabled && !runtime.h2_motor_enqueue_pending);
    assert(h1_gateway_runtime_pop_evidence(&runtime, &response));
    assert(response.payload[16] == 1U);
    assert(response.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_OBSERVED_CLASSIC);
    assert(h1_gateway_runtime_pop_evidence(&runtime, &response));
    assert(response.payload[16] == 3U);
    assert(response.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_OBSERVED_CLASSIC);
    assert(!h1_gateway_runtime_pop_evidence(&runtime, &response));

    h1_gateway_runtime_enable_h2_control(&runtime);
    assert(h1_gateway_tx_session_arm(&runtime.h2_tx_session, grant_id, 15U, 100U) ==
           H1_GATEWAY_TX_SESSION_ARMED);
    assert(h1_gateway_runtime_observe_classic(&runtime, &frame, 16U) ==
           H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);
    request.request_id = 100U;
    assert(feed_runtime_packet(&runtime, &request, 17U) ==
           H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    h1_gateway_runtime_capability_write_complete(&runtime, false);
    assert(!h1_gateway_session_is_active(&runtime.session));
    assert(!runtime.h2_control_enabled && !runtime.h2_tx_session.armed);
    assert(!h1_gateway_runtime_pop_evidence(&runtime, &response));
    assert(h1_gateway_runtime_observe_classic(&runtime, &frame, 18U) ==
           H1_GATEWAY_RUNTIME_EVIDENCE_IGNORED_SESSION_NOT_ACTIVE);
    assert(feed_runtime_packet(&runtime, &request, 19U) ==
           H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    h1_gateway_runtime_capability_write_complete(&runtime, true);
    assert(h1_gateway_runtime_observe_classic(&runtime, &frame, 20U) ==
           H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);
    assert(h1_gateway_runtime_pop_evidence(&runtime, &response));
    assert(response.payload[16] == 7U);
    assert(response.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_LOSS);
    assert(h1_gateway_runtime_pop_evidence(&runtime, &response));
    assert(response.payload[16] == 8U);
    assert(response.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_OBSERVED_CLASSIC);
}

static void test_gateway_runtime_h2_retains_arm_enqueue_terminal_and_disarm_evidence(void) {
    const h1_gateway_packet_t capability_request = {
        .type = H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        .request_id = 1U,
        .payload_length = 0U,
    };
    const h1_gateway_packet_t arm_request = {
        .type = H1_GATEWAY_PACKET_TX_REQUEST,
        .request_id = 2U,
        .payload_length = 1U,
        .payload = {H1_GATEWAY_TX_CONTROL_ARM},
    };
    const h1_gateway_packet_t move_request = {
        .type = H1_GATEWAY_PACKET_TX_REQUEST,
        .request_id = 3U,
        .payload_length = 20U,
        .payload = {H1_GATEWAY_TX_CONTROL_MOVE_TO, 7U, 0U, 0U, 0U, 0U, 0U, 0U,
                    0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0xD5U, 0x02U, 1U},
    };
    const h1_gateway_packet_t disarm_request = {
        .type = H1_GATEWAY_PACKET_TX_REQUEST,
        .request_id = 4U,
        .payload_length = 17U,
        .payload = {H1_GATEWAY_TX_CONTROL_DISARM, 7U},
    };
    const h1_gateway_packet_t fresh_host_request = {
        .type = H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        .request_id = 99U,
        .payload_length = 0U,
    };
    const uint8_t grant_id[16] = {7U};
    h1_gateway_runtime_t runtime;
    h1_gateway_packet_t response;
    test_enqueue_capture_t capture = {.accept = true};
    uint64_t pending_tx_id = 0U;
    test_wire_capture_t wire = {.fail_at = SIZE_MAX};
    const h1_can_frame_t observed = {.identifier = 0x101U, .dlc = 0U};

    h1_gateway_runtime_init(&runtime, 7U, 11U);
    assert(feed_runtime_packet(&runtime, &capability_request, 10U) ==
           H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    h1_gateway_runtime_capability_write_complete(&runtime, true);
    h1_gateway_runtime_enable_h2_control(&runtime);

    assert(feed_runtime_packet(&runtime, &arm_request, 20U) ==
           H1_GATEWAY_RUNTIME_H2_TX_REQUEST_READY);
    assert(h1_gateway_runtime_receive_uart_byte(&runtime, 0U, 20U) ==
           H1_GATEWAY_RUNTIME_UART_PACKET_REJECTED);
    assert(h1_gateway_runtime_process_h2_tx_request(
               &runtime, 20U, grant_id, 100U, &response
           ) == H1_GATEWAY_RUNTIME_H2_RESPONSE_READY);
    assert(response.type == H1_GATEWAY_PACKET_TX_RESULT && response.request_id == 2U);
    assert(response.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_TX_RESULT_ARM_GRANT);

    assert(feed_runtime_packet(&runtime, &fresh_host_request, 21U) ==
           H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    assert(h1_gateway_runtime_peek_capability_response(&runtime, &response));
    assert(response.request_id == 99U && response.payload[16] == 2U);
    assert(h1_gateway_runtime_write_response(&runtime, &response, capture_wire_write, &wire));
    h1_gateway_runtime_capability_write_complete(&runtime, true);
    assert(h1_gateway_session_is_active(&runtime.session));
    assert(runtime.h2_control_enabled && runtime.h2_tx_session.armed);
    assert(memcmp(runtime.h2_tx_session.grant_id, grant_id, sizeof(grant_id)) == 0);
    assert(runtime.h2_tx_session.expires_at_us == 100U);
    assert(!runtime.h2_motor_enqueue_pending && !capture.called);

    assert(feed_runtime_packet(&runtime, &move_request, 30U) ==
           H1_GATEWAY_RUNTIME_H2_TX_REQUEST_READY);
    assert(h1_gateway_runtime_process_h2_tx_request(
               &runtime, 30U, grant_id, 100U, &response
           ) == H1_GATEWAY_RUNTIME_H2_MOTOR_ENQUEUE_READY);
    assert(h1_gateway_runtime_enqueue_pending_motor_target(
               &runtime, 31U, capture_enqueue, &capture, &response
           ) == H1_GATEWAY_RUNTIME_H2_RESPONSE_READY);
    assert(capture.called && capture.frame.identifier == H1_MOTOR_COMMAND_ID);
    assert(response.request_id == 3U &&
           response.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_TX_RESULT_ACCEPTED);
    assert(response.payload[H1_GATEWAY_METADATA_BYTES + 1U] == 1U);
    assert(h1_gateway_runtime_h2_pending_tx_id(&runtime, &pending_tx_id));
    assert(pending_tx_id == 1U);
    capture.called = false;
    assert(feed_runtime_packet(&runtime, &fresh_host_request, 32U) ==
           H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    assert(h1_gateway_runtime_peek_capability_response(&runtime, &response));
    assert(response.request_id == 99U && response.payload[16] == 4U);
    assert(h1_gateway_runtime_write_response(&runtime, &response, capture_wire_write, &wire));
    h1_gateway_runtime_capability_write_complete(&runtime, true);
    assert(h1_gateway_session_is_active(&runtime.session));
    assert(runtime.h2_control_enabled && runtime.h2_tx_session.armed);
    assert(runtime.h2_tx_session.target_already_enqueued);
    assert(h1_gateway_runtime_h2_pending_tx_id(&runtime, &pending_tx_id));
    assert(pending_tx_id == 1U && !capture.called);
    h1_gateway_runtime_note_unknown_loss(&runtime);
    assert(h1_gateway_runtime_observe_classic(&runtime, &observed, 33U) ==
           H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);
    assert(h1_gateway_runtime_h2_report_terminal(
        &runtime, 34U, 1U, H1_GATEWAY_TX_TERMINAL_SUCCESS, &response
    ));
    assert(response.payload[16] == 7U);
    wire.count = 0U;
    assert(h1_gateway_runtime_write_response(&runtime, &response, capture_wire_write, &wire));
    assert(wire.count == 3U);
    assert(wire.packets[0].payload[16] == 5U &&
           wire.packets[0].payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_LOSS);
    assert(wire.packets[1].payload[16] == 6U &&
           wire.packets[1].payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_OBSERVED_CLASSIC);
    assert(wire.packets[2].payload[16] == 7U && wire.packets[2].request_id == 3U &&
           wire.packets[2].payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_TX_RESULT_TERMINAL);
    assert(!h1_gateway_runtime_h2_pending_tx_id(&runtime, &pending_tx_id));
    assert(response.request_id == 3U &&
           response.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_TX_RESULT_TERMINAL);

    assert(feed_runtime_packet(&runtime, &disarm_request, 40U) ==
           H1_GATEWAY_RUNTIME_H2_TX_REQUEST_READY);
    assert(h1_gateway_runtime_process_h2_tx_request(
               &runtime, 40U, grant_id, 100U, &response
           ) == H1_GATEWAY_RUNTIME_H2_RESPONSE_READY);
    assert(response.request_id == 4U &&
           response.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_TX_RESULT_DISARMED);
}

static void test_gateway_runtime_writes_queued_evidence_before_refresh_and_fails_closed(void) {
    const h1_gateway_packet_t request = {
        .type = H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        .request_id = 99U,
        .payload_length = 0U,
    };
    const h1_can_frame_t frame = {.identifier = 0x101U, .dlc = 0U};
    const uint8_t grant_id[16] = {7U};
    h1_gateway_runtime_t runtime;
    h1_gateway_packet_t response;
    test_wire_capture_t wire = {.fail_at = SIZE_MAX};

    h1_gateway_runtime_init(&runtime, 7U, 11U);
    assert(feed_runtime_packet(&runtime, &request, 10U) ==
           H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    h1_gateway_runtime_capability_write_complete(&runtime, true);
    h1_gateway_runtime_note_unknown_loss(&runtime);
    assert(h1_gateway_runtime_observe_classic(&runtime, &frame, 11U) ==
           H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);
    assert(feed_runtime_packet(&runtime, &request, 12U) ==
           H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    assert(h1_gateway_runtime_peek_capability_response(&runtime, &response));
    assert(h1_gateway_runtime_observe_classic(&runtime, &frame, 13U) ==
           H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);
    assert(h1_gateway_runtime_write_response(&runtime, &response, capture_wire_write, &wire));
    h1_gateway_runtime_capability_write_complete(&runtime, true);
    assert(wire.count == 3U);
    assert(wire.packets[0].payload[16] == 1U &&
           wire.packets[0].payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_LOSS);
    assert(wire.packets[1].payload[16] == 2U &&
           wire.packets[1].payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_OBSERVED_CLASSIC);
    assert(wire.packets[2].payload[16] == 3U &&
           wire.packets[2].type == H1_GATEWAY_PACKET_CAPABILITIES &&
           wire.packets[2].request_id == 99U);
    assert(h1_gateway_runtime_pop_evidence(&runtime, &response));
    assert(response.payload[16] == 4U);
    assert(capture_wire_write(&wire, &response));
    assert(wire.count == 4U && wire.packets[3].payload[16] == 4U);
    assert(!h1_gateway_runtime_pop_evidence(&runtime, &response));

    /* Both a draining write failure and an immediate response failure close
     * the session, discard remaining egress, and invalidate transmit authority. */
    for (size_t fail_at = 0U; fail_at <= 1U; ++fail_at) {
        h1_gateway_runtime_init(&runtime, 7U, 11U);
        assert(feed_runtime_packet(&runtime, &request, 10U) ==
               H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
        h1_gateway_runtime_capability_write_complete(&runtime, true);
        h1_gateway_runtime_enable_h2_control(&runtime);
        assert(h1_gateway_tx_session_arm(&runtime.h2_tx_session, grant_id, 13U, 100U) ==
               H1_GATEWAY_TX_SESSION_ARMED);
        assert(h1_gateway_runtime_observe_classic(&runtime, &frame, 14U) ==
               H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);
        assert(feed_runtime_packet(&runtime, &request, 15U) ==
               H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
        assert(h1_gateway_runtime_peek_capability_response(&runtime, &response));
        wire.count = 0U;
        wire.fail_at = fail_at;
        assert(!h1_gateway_runtime_write_response(&runtime, &response, capture_wire_write, &wire));
        assert(wire.count == fail_at);
        assert(!h1_gateway_session_is_active(&runtime.session));
        assert(!runtime.capability_response_pending && !runtime.h2_control_enabled);
        assert(!runtime.h2_tx_session.armed && !runtime.h2_terminal_pending);
        assert(!h1_gateway_runtime_pop_evidence(&runtime, &response));
        assert(feed_runtime_packet(&runtime, &request, 16U) ==
               H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
        h1_gateway_runtime_capability_write_complete(&runtime, true);
    }
}

static void test_gateway_runtime_drops_partial_and_queued_data_after_write_failure(void) {
    const h1_gateway_packet_t capability_request = {
        .type = H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        .request_id = 7U,
        .payload_length = 0U,
    };
    const h1_can_frame_t frame = {
        .identifier = 0x123U,
        .is_extended = false,
        .is_remote = false,
        .dlc = 0U,
    };
    h1_gateway_runtime_t runtime;
    h1_gateway_packet_t packet;
    uint8_t framed[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t framed_length = 0U;
    size_t index;

    h1_gateway_runtime_init(&runtime, 7U, 11U);
    assert(feed_runtime_packet(&runtime, &capability_request, 10U) ==
           H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    h1_gateway_runtime_capability_write_complete(&runtime, true);
    assert(h1_gateway_runtime_observe_classic(&runtime, &frame, 11U) ==
           H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);

    assert(h1_gateway_packet_encode(
               &capability_request, framed, sizeof(framed), &framed_length
           ) == H1_GATEWAY_PACKET_OK);
    assert(h1_gateway_runtime_receive_uart_byte(&runtime, framed[0], 12U) ==
           H1_GATEWAY_RUNTIME_UART_NO_PACKET);
    h1_gateway_runtime_write_failed(&runtime);
    for (index = 1U; index < framed_length; ++index) {
        assert(h1_gateway_runtime_receive_uart_byte(&runtime, framed[index], 13U) !=
               H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    }
    assert(!h1_gateway_runtime_pop_evidence(&runtime, &packet));

    assert(feed_runtime_packet(&runtime, &capability_request, 14U) ==
           H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY);
    assert(h1_gateway_runtime_peek_capability_response(&runtime, &packet));
    assert(packet.payload[16] == 2U);
    h1_gateway_runtime_capability_write_complete(&runtime, true);
    assert(h1_gateway_runtime_observe_classic(&runtime, &frame, 15U) ==
           H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);
    assert(h1_gateway_runtime_pop_evidence(&runtime, &packet));
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_LOSS);
    assert(packet.payload[16] == 3U);
    assert(h1_gateway_runtime_pop_evidence(&runtime, &packet));
    assert(packet.payload[H1_GATEWAY_METADATA_BYTES] == H1_GATEWAY_EVENT_OBSERVED_CLASSIC);
    assert(packet.payload[16] == 4U);
}

static void test_gateway_rejects_every_invalid_envelope_before_classifying_an_action(void) {
    h1_gateway_core_t gateway;
    h1_gateway_packet_t packet;
    h1_gateway_packet_result_t packet_result;
    uint8_t framed[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t framed_length;
    uint8_t oversized[H1_GATEWAY_MAX_ENCODED_BYTES + 2U];
    h1_gateway_packet_t largest_valid;
    uint8_t largest_framed[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t largest_length = 0U;
    size_t index;

    h1_gateway_core_init(&gateway);
    framed_length = make_framed_envelope_for_test(
        2U,
        H1_GATEWAY_PROTOCOL_MINOR,
        H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        0U,
        0U,
        0U,
        NULL,
        0U,
        framed
    );
    assert(h1_gateway_core_receive_framed(
               &gateway, framed, framed_length, &packet, &packet_result
           ) == H1_GATEWAY_RX_PACKET_REJECTED);
    assert(packet_result == H1_GATEWAY_PACKET_UNSUPPORTED_VERSION);

    framed_length = make_framed_envelope_for_test(
        H1_GATEWAY_PROTOCOL_MAJOR,
        H1_GATEWAY_PROTOCOL_MINOR,
        H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        1U,
        0U,
        0U,
        NULL,
        0U,
        framed
    );
    assert(h1_gateway_core_receive_framed(
               &gateway, framed, framed_length, &packet, &packet_result
           ) == H1_GATEWAY_RX_PACKET_REJECTED);
    assert(packet_result == H1_GATEWAY_PACKET_UNSUPPORTED_FLAGS);

    framed_length = make_framed_envelope_for_test(
        H1_GATEWAY_PROTOCOL_MAJOR,
        H1_GATEWAY_PROTOCOL_MINOR,
        0x7FU,
        0U,
        0U,
        0U,
        NULL,
        0U,
        framed
    );
    assert(h1_gateway_core_receive_framed(
               &gateway, framed, framed_length, &packet, &packet_result
           ) == H1_GATEWAY_RX_PACKET_REJECTED);
    assert(packet_result == H1_GATEWAY_PACKET_UNKNOWN_TYPE);

    framed_length = make_framed_envelope_for_test(
        H1_GATEWAY_PROTOCOL_MAJOR,
        H1_GATEWAY_PROTOCOL_MINOR,
        H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        0U,
        0U,
        1U,
        NULL,
        0U,
        framed
    );
    assert(h1_gateway_core_receive_framed(
               &gateway, framed, framed_length, &packet, &packet_result
           ) == H1_GATEWAY_RX_PACKET_REJECTED);
    assert(packet_result == H1_GATEWAY_PACKET_LENGTH_MISMATCH);

    assert(h1_gateway_core_receive_framed(
               &gateway, (const uint8_t[]){0x02U, 0x00U}, 2U, &packet, &packet_result
           ) == H1_GATEWAY_RX_PACKET_REJECTED);
    assert(packet_result == H1_GATEWAY_PACKET_COBS_MALFORMED);

    memset(oversized, 0x01, sizeof(oversized));
    oversized[sizeof(oversized) - 1U] = 0U;
    assert(h1_gateway_core_receive_framed(
               &gateway, oversized, sizeof(oversized), &packet, &packet_result
           ) == H1_GATEWAY_RX_PACKET_REJECTED);
    assert(packet_result == H1_GATEWAY_PACKET_ENCODED_TOO_LARGE);

    memset(&largest_valid, 0, sizeof(largest_valid));
    largest_valid.type = H1_GATEWAY_PACKET_CAPABILITY_REQUEST;
    largest_valid.payload_length = H1_GATEWAY_MAX_PAYLOAD_BYTES;
    for (index = 0U; index < H1_GATEWAY_MAX_PAYLOAD_BYTES; ++index) {
        largest_valid.payload[index] = 0x42U;
    }
    assert(h1_gateway_packet_encode(
               &largest_valid, largest_framed, sizeof(largest_framed), &largest_length
           ) == H1_GATEWAY_PACKET_OK);
    assert(largest_length <= H1_GATEWAY_MAX_FRAMED_BYTES);
    assert(h1_gateway_packet_decode(largest_framed, largest_length, &packet) ==
           H1_GATEWAY_PACKET_OK);
    assert(packet.payload_length == H1_GATEWAY_MAX_PAYLOAD_BYTES);
    assert(
        H1_GATEWAY_HEADER_BYTES + packet.payload_length + H1_GATEWAY_CRC_BYTES ==
        H1_GATEWAY_MAX_DECODED_BYTES
    );
    largest_valid.payload_length = H1_GATEWAY_MAX_PAYLOAD_BYTES + 1U;
    assert(h1_gateway_packet_encode(
               &largest_valid, largest_framed, sizeof(largest_framed), &largest_length
           ) == H1_GATEWAY_PACKET_INVALID_PACKET);

    /* Recovery is explicit: one later valid packet can still be classified. */
    framed_length = make_framed_envelope_for_test(
        H1_GATEWAY_PROTOCOL_MAJOR,
        H1_GATEWAY_PROTOCOL_MINOR,
        H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        0U,
        1U,
        0U,
        NULL,
        0U,
        framed
    );
    assert(h1_gateway_core_receive_framed(
               &gateway, framed, framed_length, &packet, &packet_result
           ) == H1_GATEWAY_RX_CAPABILITY_REQUEST);
    assert(packet_result == H1_GATEWAY_PACKET_OK);
    assert(!gateway.application_tx_armed);
    assert(gateway.rejected_packet_count == 6U);
}

static h1_can_frame_t make_command(uint16_t target, uint8_t control) {
    h1_can_frame_t frame;
    memset(&frame, 0, sizeof(frame));
    frame.identifier = H1_MOTOR_COMMAND_ID;
    frame.dlc = 3U;
    frame.data[0] = (uint8_t)(target & UINT16_C(0xFF));
    frame.data[1] = (uint8_t)(target >> 8U);
    frame.data[2] = control;
    return frame;
}

static void tick_exactly(h1_motor_ecu_t *ecu, unsigned int count, h1_motor_ecu_outputs_t *out) {
    unsigned int index;
    for (index = 0U; index < count; ++index) {
        h1_motor_ecu_tick_10ms(ecu, out);
    }
}

static void test_motor_matches_the_target_fixture_status_and_heartbeat_vectors(void) {
    h1_motor_ecu_t ecu;
    h1_motor_ecu_outputs_t out;
    const h1_can_frame_t command = make_command(725U, 1U);
    static const uint8_t expected_status[] = {10U, 0U, 0xD5U, 0x02U, 0x03U, 0U, 100U, 0U};

    h1_motor_ecu_init(&ecu);
    assert(!ecu.enabled);
    assert(h1_motor_ecu_receive(&ecu, &command) == H1_MOTOR_COMMAND_ACCEPTED);
    tick_exactly(&ecu, 9U, &out);
    assert(!out.publish_status);
    h1_motor_ecu_tick_10ms(&ecu, &out);
    assert(out.publish_status);
    assert(!out.publish_heartbeat);
    assert(out.status.identifier == H1_MOTOR_STATUS_ID);
    assert(!out.status.is_extended && !out.status.is_remote && out.status.dlc == 8U);
    assert(memcmp(out.status.data, expected_status, sizeof(expected_status)) == 0);

    tick_exactly(&ecu, 40U, &out);
    assert(out.publish_status);
    assert(out.publish_heartbeat);
    assert(out.heartbeat.identifier == H1_MOTOR_HEARTBEAT_ID);
    assert(!out.heartbeat.is_extended && !out.heartbeat.is_remote && out.heartbeat.dlc == 2U);
    assert(out.heartbeat.data[0] == 0x01U && out.heartbeat.data[1] == 0U);
}

static void test_motor_rejects_near_misses_and_stop_holds_immediately(void) {
    h1_motor_ecu_t ecu;
    h1_motor_ecu_outputs_t out;
    h1_can_frame_t malformed;
    h1_can_frame_t valid;

    h1_motor_ecu_init(&ecu);
    valid = make_command(25U, 1U);
    assert(h1_motor_ecu_receive(&ecu, &valid) == H1_MOTOR_COMMAND_ACCEPTED);
    tick_exactly(&ecu, 5U, &out);
    assert(ecu.actual_position_ticks == 5U && ecu.moving);

    malformed = make_command(1001U, 1U);
    assert(h1_motor_ecu_receive(&ecu, &malformed) == H1_MOTOR_COMMAND_REJECTED);
    malformed = make_command(25U, 0x81U);
    assert(h1_motor_ecu_receive(&ecu, &malformed) == H1_MOTOR_COMMAND_REJECTED);
    malformed = make_command(0U, 1U);
    malformed.is_extended = true;
    assert(h1_motor_ecu_receive(&ecu, &malformed) == H1_MOTOR_COMMAND_IGNORED);
    malformed = make_command(25U, 1U);
    malformed.is_remote = true;
    assert(h1_motor_ecu_receive(&ecu, &malformed) == H1_MOTOR_COMMAND_REJECTED);
    malformed = make_command(25U, 1U);
    malformed.dlc = 2U;
    assert(h1_motor_ecu_receive(&ecu, &malformed) == H1_MOTOR_COMMAND_REJECTED);
    malformed = make_command(1U, 0U);
    assert(h1_motor_ecu_receive(&ecu, &malformed) == H1_MOTOR_COMMAND_REJECTED);
    assert(ecu.stored_target_ticks == 25U && ecu.actual_position_ticks == 5U && ecu.moving);

    valid = make_command(0U, 0U);
    assert(h1_motor_ecu_receive(&ecu, &valid) == H1_MOTOR_COMMAND_ACCEPTED);
    assert(!ecu.enabled && !ecu.moving && ecu.stored_target_ticks == 5U);
    h1_motor_ecu_tick_10ms(&ecu, &out);
    assert(ecu.actual_position_ticks == 5U && !ecu.moving);
}

static void test_motor_cadence_counters_and_end_stops_match_the_fixture(void) {
    h1_motor_ecu_t ecu;
    h1_motor_ecu_outputs_t out;
    h1_can_frame_t command;
    unsigned int index;

    h1_motor_ecu_init(&ecu);
    command = make_command(H1_MOTOR_MAX_POSITION_TICKS, 1U);
    assert(h1_motor_ecu_receive(&ecu, &command) == H1_MOTOR_COMMAND_ACCEPTED);
    tick_exactly(&ecu, H1_MOTOR_MAX_POSITION_TICKS, &out);
    assert(out.publish_status);
    assert(out.publish_heartbeat);
    assert(ecu.actual_position_ticks == H1_MOTOR_MAX_POSITION_TICKS);
    assert(!ecu.moving);
    assert(out.status.data[0] == 0xE8U && out.status.data[1] == 0x03U);
    assert(out.status.data[2] == 0xE8U && out.status.data[3] == 0x03U);
    assert(out.status.data[4] == 0x09U);

    h1_motor_ecu_init(&ecu);
    for (index = 0U; index < UINT8_MAX; ++index) {
        tick_exactly(&ecu, H1_MOTOR_STATUS_INTERVAL_TICKS, &out);
        assert(out.publish_status && out.status.data[5] == (uint8_t)index);
    }
    tick_exactly(&ecu, H1_MOTOR_STATUS_INTERVAL_TICKS, &out);
    assert(out.publish_status && out.status.data[5] == UINT8_MAX);
    tick_exactly(&ecu, H1_MOTOR_STATUS_INTERVAL_TICKS, &out);
    assert(out.publish_status && out.status.data[5] == 0U);

    h1_motor_ecu_init(&ecu);
    for (index = 0U; index <= UINT8_MAX; ++index) {
        tick_exactly(&ecu, H1_MOTOR_HEARTBEAT_INTERVAL_TICKS, &out);
        assert(out.publish_heartbeat && out.heartbeat.data[1] == (uint8_t)index);
    }
    tick_exactly(&ecu, H1_MOTOR_HEARTBEAT_INTERVAL_TICKS, &out);
    assert(out.publish_heartbeat && out.heartbeat.data[1] == 0U);
}

static void test_servo_target_maps_endpoints_neutral_rounding_and_clamps(void) {
    assert(H1_SERVO_REFRESH_HZ == 50U);
    assert(H1_SERVO_PERIOD_US == 20000U);
    assert(h1_servo_target_to_pulse_us(0U) == 900U);
    assert(h1_servo_target_to_pulse_us(500U) == 1500U);
    assert(h1_servo_target_to_pulse_us(1000U) == 2100U);
    /* The 1.2 us/tick slope rounds to the nearest whole microsecond. */
    assert(h1_servo_target_to_pulse_us(1U) == 901U);
    assert(h1_servo_target_to_pulse_us(2U) == 902U);
    assert(h1_servo_target_to_pulse_us(3U) == 904U);
    assert(h1_servo_target_to_pulse_us(4U) == 905U);
    assert(h1_servo_target_to_pulse_us(499U) == 1499U);
    assert(h1_servo_target_to_pulse_us(501U) == 1501U);
    assert(h1_servo_target_to_pulse_us(1001U) == 2100U);
    assert(h1_servo_target_to_pulse_us(UINT16_MAX) == 2100U);
}

static void test_servo_mapping_is_monotonic_and_bounded_for_every_valid_target(void) {
    uint16_t previous_pulse = h1_servo_target_to_pulse_us(0U);
    uint16_t target;

    for (target = 0U; target <= H1_MOTOR_MAX_POSITION_TICKS; ++target) {
        const uint16_t pulse = h1_servo_target_to_pulse_us(target);
        assert(pulse >= 900U && pulse <= 2100U);
        assert(pulse >= previous_pulse);
        previous_pulse = pulse;
    }
}

int main(void) {
    test_gateway_packet_matches_shared_rust_golden_vector();
    test_gateway_stays_disarmed_and_never_turns_valid_tx_into_can_activity();
    test_gateway_payloads_match_the_h1_4a_capability_and_observation_bodies();
    test_gateway_payloads_encode_typed_health_controller_and_loss();
    test_gateway_parses_only_h2_fixture_tx_controls();
    test_gateway_h2_result_packets_keep_grant_and_controller_facts_distinct();
    test_gateway_h2_grant_admits_one_target_only_before_expiry();
    test_gateway_rejects_nonempty_or_zero_id_capability_requests();
    test_gateway_stream_recovers_after_fragmentation_and_bad_packet();
    test_gateway_session_requires_report_write_before_evidence_and_marks_recovery_loss();
    test_evidence_queue_surfaces_loss_before_a_later_observation();
    test_evidence_queue_owns_reconnect_loss_sequence();
    test_gateway_runtime_gates_evidence_on_report_write_and_discloses_recovery();
    test_gateway_runtime_exposes_h2_requests_only_after_explicit_enablement();
    test_gateway_runtime_refresh_preserves_capture_and_fails_closed_on_write_failure();
    test_gateway_runtime_h2_retains_arm_enqueue_terminal_and_disarm_evidence();
    test_gateway_runtime_writes_queued_evidence_before_refresh_and_fails_closed();
    test_gateway_runtime_drops_partial_and_queued_data_after_write_failure();
    test_gateway_rejects_every_invalid_envelope_before_classifying_an_action();
    test_motor_matches_the_target_fixture_status_and_heartbeat_vectors();
    test_motor_rejects_near_misses_and_stop_holds_immediately();
    test_motor_cadence_counters_and_end_stops_match_the_fixture();
    test_servo_target_maps_endpoints_neutral_rounding_and_clamps();
    test_servo_mapping_is_monotonic_and_bounded_for_every_valid_target();
    (void)puts("h1 portable core tests passed");
    return 0;
}

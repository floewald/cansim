#include "h1/gateway_payload.h"

#include <string.h>

static bool h1_metadata_is_valid(const h1_gateway_event_metadata_t *metadata) {
    return metadata != NULL &&
           metadata->timestamp_provenance == H1_GATEWAY_TIMESTAMP_SOFTWARE_RECEIVE;
}

static void h1_write_u16_le(uint8_t *out, uint16_t value) {
    out[0] = (uint8_t)(value & UINT16_C(0xFF));
    out[1] = (uint8_t)(value >> 8U);
}

static void h1_write_u32_le(uint8_t *out, uint32_t value) {
    out[0] = (uint8_t)(value & UINT32_C(0xFF));
    out[1] = (uint8_t)((value >> 8U) & UINT32_C(0xFF));
    out[2] = (uint8_t)((value >> 16U) & UINT32_C(0xFF));
    out[3] = (uint8_t)((value >> 24U) & UINT32_C(0xFF));
}

static void h1_write_u64_le(uint8_t *out, uint64_t value) {
    uint8_t index;
    for (index = 0U; index < 8U; ++index) {
        out[index] = (uint8_t)(value >> (8U * index));
    }
}

static void h1_write_metadata(uint8_t *out, const h1_gateway_event_metadata_t *metadata) {
    h1_write_u64_le(&out[0], metadata->boot_id);
    h1_write_u64_le(&out[8], metadata->configuration_epoch);
    h1_write_u64_le(&out[16], metadata->stream_sequence);
    h1_write_u64_le(&out[24], metadata->device_time_us);
    out[32] = (uint8_t)metadata->timestamp_provenance;
}

static h1_gateway_payload_result_t h1_begin_event(
    const h1_gateway_event_metadata_t *metadata,
    h1_gateway_packet_t *out_packet,
    uint8_t event_kind,
    uint16_t body_length
) {
    if (out_packet == NULL) {
        return H1_GATEWAY_PAYLOAD_INVALID_REQUEST;
    }
    if (!h1_metadata_is_valid(metadata)) {
        return H1_GATEWAY_PAYLOAD_INVALID_METADATA;
    }
    memset(out_packet, 0, sizeof(*out_packet));
    out_packet->type = H1_GATEWAY_PACKET_EVENT;
    out_packet->request_id = 0U;
    out_packet->payload_length = H1_GATEWAY_METADATA_BYTES + body_length;
    h1_write_metadata(out_packet->payload, metadata);
    out_packet->payload[H1_GATEWAY_METADATA_BYTES] = event_kind;
    return H1_GATEWAY_PAYLOAD_OK;
}

bool h1_gateway_payload_is_capability_request(const h1_gateway_packet_t *packet) {
    return packet != NULL && packet->type == H1_GATEWAY_PACKET_CAPABILITY_REQUEST &&
           packet->request_id != 0U && packet->payload_length == 0U;
}

h1_gateway_payload_result_t h1_gateway_payload_build_capabilities(
    uint32_t request_id,
    const h1_gateway_event_metadata_t *metadata,
    h1_gateway_packet_t *out_packet
) {
    if (request_id == 0U || out_packet == NULL) {
        return H1_GATEWAY_PAYLOAD_INVALID_REQUEST;
    }
    if (!h1_metadata_is_valid(metadata)) {
        return H1_GATEWAY_PAYLOAD_INVALID_METADATA;
    }
    memset(out_packet, 0, sizeof(*out_packet));
    out_packet->type = H1_GATEWAY_PACKET_CAPABILITIES;
    out_packet->request_id = request_id;
    out_packet->payload_length = H1_GATEWAY_METADATA_BYTES + H1_GATEWAY_CAPABILITY_BODY_BYTES;
    h1_write_metadata(out_packet->payload, metadata);
    h1_write_u32_le(&out_packet->payload[H1_GATEWAY_METADATA_BYTES], 500000U);
    out_packet->payload[H1_GATEWAY_METADATA_BYTES + 4U] = H1_GATEWAY_CAPABILITY_CLASSIC_CAN;
    return H1_GATEWAY_PAYLOAD_OK;
}

h1_gateway_payload_result_t h1_gateway_payload_build_observed_classic(
    const h1_gateway_event_metadata_t *metadata,
    h1_gateway_capture_point_t capture_point,
    const h1_can_frame_t *frame,
    h1_gateway_packet_t *out_packet
) {
    size_t payload_offset;
    if (out_packet == NULL) {
        return H1_GATEWAY_PAYLOAD_INVALID_REQUEST;
    }
    if (!h1_metadata_is_valid(metadata)) {
        return H1_GATEWAY_PAYLOAD_INVALID_METADATA;
    }
    if (frame == NULL || frame->is_extended || frame->is_remote || frame->identifier > UINT16_MAX ||
        frame->dlc > 8U ||
        (capture_point != H1_GATEWAY_CAPTURE_BUS &&
         capture_point != H1_GATEWAY_CAPTURE_LOCAL_TX_ECHO)) {
        return H1_GATEWAY_PAYLOAD_INVALID_FRAME;
    }
    memset(out_packet, 0, sizeof(*out_packet));
    out_packet->type = H1_GATEWAY_PACKET_EVENT;
    out_packet->request_id = 0U;
    h1_write_metadata(out_packet->payload, metadata);
    payload_offset = H1_GATEWAY_METADATA_BYTES;
    out_packet->payload[payload_offset++] = H1_GATEWAY_EVENT_OBSERVED_CLASSIC;
    out_packet->payload[payload_offset++] = (uint8_t)capture_point;
    h1_write_u16_le(&out_packet->payload[payload_offset], (uint16_t)frame->identifier);
    payload_offset += 2U;
    out_packet->payload[payload_offset++] = frame->dlc;
    if (frame->dlc != 0U) {
        memcpy(&out_packet->payload[payload_offset], frame->data, frame->dlc);
        payload_offset += frame->dlc;
    }
    out_packet->payload_length = (uint16_t)payload_offset;
    return H1_GATEWAY_PAYLOAD_OK;
}

h1_gateway_payload_result_t h1_gateway_payload_build_health(
    const h1_gateway_event_metadata_t *metadata,
    h1_gateway_health_state_t health,
    h1_gateway_packet_t *out_packet
) {
    h1_gateway_payload_result_t result;
    if (health != H1_GATEWAY_HEALTH_READY && health != H1_GATEWAY_HEALTH_DEGRADED &&
        health != H1_GATEWAY_HEALTH_FAULTED) {
        return H1_GATEWAY_PAYLOAD_INVALID_FRAME;
    }
    result = h1_begin_event(metadata, out_packet, H1_GATEWAY_EVENT_HEALTH, 2U);
    if (result != H1_GATEWAY_PAYLOAD_OK) {
        return result;
    }
    out_packet->payload[H1_GATEWAY_METADATA_BYTES + 1U] = (uint8_t)health;
    return H1_GATEWAY_PAYLOAD_OK;
}

h1_gateway_payload_result_t h1_gateway_payload_build_controller_state(
    const h1_gateway_event_metadata_t *metadata,
    h1_gateway_controller_state_t state,
    h1_gateway_packet_t *out_packet
) {
    h1_gateway_payload_result_t result;
    if (state != H1_GATEWAY_CONTROLLER_STOPPED && state != H1_GATEWAY_CONTROLLER_RUNNING &&
        state != H1_GATEWAY_CONTROLLER_ERROR_PASSIVE && state != H1_GATEWAY_CONTROLLER_BUS_OFF) {
        return H1_GATEWAY_PAYLOAD_INVALID_FRAME;
    }
    result = h1_begin_event(metadata, out_packet, H1_GATEWAY_EVENT_CONTROLLER_STATE, 2U);
    if (result != H1_GATEWAY_PAYLOAD_OK) {
        return result;
    }
    out_packet->payload[H1_GATEWAY_METADATA_BYTES + 1U] = (uint8_t)state;
    return H1_GATEWAY_PAYLOAD_OK;
}

h1_gateway_payload_result_t h1_gateway_payload_build_loss(
    const h1_gateway_event_metadata_t *metadata,
    bool count_is_exact,
    uint32_t exact_count,
    h1_gateway_packet_t *out_packet
) {
    h1_gateway_payload_result_t result;
    if (count_is_exact && exact_count == 0U) {
        return H1_GATEWAY_PAYLOAD_INVALID_FRAME;
    }
    result = h1_begin_event(metadata, out_packet, H1_GATEWAY_EVENT_LOSS, 6U);
    if (result != H1_GATEWAY_PAYLOAD_OK) {
        return result;
    }
    out_packet->payload[H1_GATEWAY_METADATA_BYTES + 1U] = count_is_exact ? 0U : 1U;
    h1_write_u32_le(
        &out_packet->payload[H1_GATEWAY_METADATA_BYTES + 2U],
        count_is_exact ? exact_count : 0U
    );
    return H1_GATEWAY_PAYLOAD_OK;
}

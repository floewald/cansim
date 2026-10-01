#include "h1/gateway_core.h"

#include "h1/gateway_payload.h"

void h1_gateway_core_init(h1_gateway_core_t *core) {
    if (core == NULL) {
        return;
    }
    core->application_tx_armed = false;
    core->rejected_packet_count = 0U;
}

h1_gateway_capabilities_t h1_gateway_core_capabilities(void) {
    const h1_gateway_capabilities_t capabilities = {
        .supports_classic_can = true,
        .supports_can_fd = false,
        .nominal_bitrate = 500000U,
    };
    return capabilities;
}

h1_gateway_receive_result_t h1_gateway_core_receive_framed(
    h1_gateway_core_t *core,
    const uint8_t *framed,
    size_t framed_length,
    h1_gateway_packet_t *out_packet,
    h1_gateway_packet_result_t *out_packet_result
) {
    h1_gateway_packet_t local_packet;
    h1_gateway_packet_result_t packet_result;
    if (core == NULL || out_packet_result == NULL) {
        return H1_GATEWAY_RX_PACKET_REJECTED;
    }
    packet_result = h1_gateway_packet_decode(framed, framed_length, &local_packet);
    *out_packet_result = packet_result;
    if (packet_result != H1_GATEWAY_PACKET_OK) {
        ++core->rejected_packet_count;
        return H1_GATEWAY_RX_PACKET_REJECTED;
    }
    if (out_packet != NULL) {
        *out_packet = local_packet;
    }
    if (h1_gateway_payload_is_capability_request(&local_packet)) {
        return H1_GATEWAY_RX_CAPABILITY_REQUEST;
    }
    if (local_packet.type == H1_GATEWAY_PACKET_CAPABILITY_REQUEST) {
        ++core->rejected_packet_count;
        return H1_GATEWAY_RX_PACKET_REJECTED;
    }
    if (local_packet.type == H1_GATEWAY_PACKET_TX_REQUEST) {
        /* A valid envelope is not authorization and never reaches CAN here. */
        return H1_GATEWAY_RX_TX_REJECTED_DISARMED;
    }
    return H1_GATEWAY_RX_UNSUPPORTED_DIRECTION;
}

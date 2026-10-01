#ifndef CANSIM_H1_GATEWAY_CORE_H
#define CANSIM_H1_GATEWAY_CORE_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#include "h1/gateway_packet.h"

/* Fixed capability profile for the first isolated 500 kbit/s Classic bench. */
typedef struct {
    bool supports_classic_can;
    bool supports_can_fd;
    uint32_t nominal_bitrate;
} h1_gateway_capabilities_t;

typedef struct {
    bool application_tx_armed;
    uint32_t rejected_packet_count;
} h1_gateway_core_t;

typedef enum {
    H1_GATEWAY_RX_CAPABILITY_REQUEST,
    H1_GATEWAY_RX_TX_REJECTED_DISARMED,
    H1_GATEWAY_RX_UNSUPPORTED_DIRECTION,
    H1_GATEWAY_RX_PACKET_REJECTED,
} h1_gateway_receive_result_t;

/* Boot state is always application-TX-disarmed. */
void h1_gateway_core_init(h1_gateway_core_t *core);

/* This portable profile makes no CAN-FD claim and names the fixed bitrate. */
h1_gateway_capabilities_t h1_gateway_core_capabilities(void);

/*
 * Validates one complete packet and classifies it without serial, queue, or
 * CAN-controller behavior. This core intentionally exposes no arbitrary arm
 * operation: a later adapter must map a verified scoped grant to an atomic
 * controller-enqueue check rather than treating a valid packet as authority.
 */
h1_gateway_receive_result_t h1_gateway_core_receive_framed(
    h1_gateway_core_t *core,
    const uint8_t *framed,
    size_t framed_length,
    h1_gateway_packet_t *out_packet,
    h1_gateway_packet_result_t *out_packet_result
);

#endif

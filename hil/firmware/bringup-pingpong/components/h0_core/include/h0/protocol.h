#ifndef CANSIM_H0_PROTOCOL_H
#define CANSIM_H0_PROTOCOL_H

#include <stdbool.h>
#include <stdint.h>

#include "h0/frame.h"

enum {
    H0_PING_IDENTIFIER = 0x7A0,
    H0_PONG_IDENTIFIER = 0x7A1,
    H0_FRAME_DLC = 4,
    H0_PROTOCOL_VERSION = 0x01,
    H0_PING_MARKER = 0xA5,
    H0_PONG_MARKER = 0x5A,
};

/** Creates the exact bench-only standard Classic-CAN ping frame. */
void h0_make_ping(uint8_t sequence, h0_can_frame_t *out_frame);

/** Creates the exact bench-only standard Classic-CAN pong frame. */
void h0_make_pong(uint8_t sequence, h0_can_frame_t *out_frame);

/**
 * Checks the complete H0 identity: standard-ID form, data-frame form, ID,
 * DLC, marker, version, and XOR byte. An extended numeric match is rejected.
 */
bool h0_decode_exact_ping(const h0_can_frame_t *frame, uint8_t *out_sequence);
bool h0_decode_exact_pong(const h0_can_frame_t *frame, uint8_t *out_sequence);

#endif

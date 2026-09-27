#include "h0/protocol.h"

#include <string.h>

static void h0_make_frame(
    uint32_t identifier,
    uint8_t marker,
    uint8_t sequence,
    h0_can_frame_t *out_frame
) {
    memset(out_frame, 0, sizeof(*out_frame));
    out_frame->identifier = identifier;
    out_frame->is_extended = false;
    out_frame->is_remote = false;
    out_frame->dlc = H0_FRAME_DLC;
    out_frame->data[0] = marker;
    out_frame->data[1] = H0_PROTOCOL_VERSION;
    out_frame->data[2] = sequence;
    out_frame->data[3] = (uint8_t)(sequence ^ 0xFFU);
}

void h0_make_ping(uint8_t sequence, h0_can_frame_t *out_frame) {
    h0_make_frame(H0_PING_IDENTIFIER, H0_PING_MARKER, sequence, out_frame);
}

void h0_make_pong(uint8_t sequence, h0_can_frame_t *out_frame) {
    h0_make_frame(H0_PONG_IDENTIFIER, H0_PONG_MARKER, sequence, out_frame);
}

static bool h0_decode_exact_frame(
    const h0_can_frame_t *frame,
    uint32_t expected_identifier,
    uint8_t expected_marker,
    uint8_t *out_sequence
) {
    if (frame == NULL || frame->is_extended || frame->is_remote ||
        frame->identifier != expected_identifier || frame->dlc != H0_FRAME_DLC ||
        frame->data[0] != expected_marker ||
        frame->data[1] != H0_PROTOCOL_VERSION ||
        frame->data[3] != (uint8_t)(frame->data[2] ^ 0xFFU)) {
        return false;
    }

    if (out_sequence != NULL) {
        *out_sequence = frame->data[2];
    }
    return true;
}

bool h0_decode_exact_ping(const h0_can_frame_t *frame, uint8_t *out_sequence) {
    return h0_decode_exact_frame(
        frame,
        H0_PING_IDENTIFIER,
        H0_PING_MARKER,
        out_sequence
    );
}

bool h0_decode_exact_pong(const h0_can_frame_t *frame, uint8_t *out_sequence) {
    return h0_decode_exact_frame(
        frame,
        H0_PONG_IDENTIFIER,
        H0_PONG_MARKER,
        out_sequence
    );
}

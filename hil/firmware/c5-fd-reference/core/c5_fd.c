#include "c5_fd.h"

#include <stddef.h>

enum message_kind { REQUEST = 1, REPLY = 2 };

static uint32_t message_id(enum message_kind kind) {
    return kind == REQUEST ? C5_FD_REQUEST_ID : C5_FD_REPLY_ID;
}

static c5_fd_frame_t encode(enum message_kind kind, uint32_t sequence, uint16_t value) {
    return (c5_fd_frame_t){
        .id = message_id(kind),
        .length = C5_FD_LENGTH,
        .fd = true,
        .brs = true,
        .data = {
            1, (uint8_t)kind,
            (uint8_t)sequence, (uint8_t)(sequence >> 8),
            (uint8_t)(sequence >> 16), (uint8_t)(sequence >> 24),
            (uint8_t)value, (uint8_t)(value >> 8),
        },
    };
}

static bool decode(const c5_fd_frame_t *frame, enum message_kind kind,
                   uint32_t *sequence, uint16_t *value) {
    if (frame == NULL || frame->id != message_id(kind) || frame->extended ||
        frame->remote || !frame->fd || !frame->brs || frame->length != C5_FD_LENGTH ||
        frame->data[0] != 1 || frame->data[1] != (uint8_t)kind) {
        return false;
    }
    for (size_t i = 8; i < C5_FD_LENGTH; ++i) {
        if (frame->data[i] != 0) {
            return false;
        }
    }

    *sequence = (uint32_t)frame->data[2] | ((uint32_t)frame->data[3] << 8) |
                ((uint32_t)frame->data[4] << 16) | ((uint32_t)frame->data[5] << 24);
    *value = (uint16_t)(frame->data[6] | ((uint16_t)frame->data[7] << 8));
    return *sequence != 0;
}

bool c5_fd_gateway_request(c5_fd_gateway_t *gateway, uint32_t sequence,
                           uint16_t value, c5_fd_frame_t *request) {
    if (gateway == NULL || gateway->mode != C5_EXCHANGE || gateway->issued ||
        request == NULL || sequence == 0) {
        return false;
    }

    *request = encode(REQUEST, sequence, value);
    gateway->sequence = sequence;
    gateway->value = value;
    gateway->issued = true;
    gateway->pending = true;
    return true;
}

bool c5_fd_ecu_reply(c5_fd_ecu_t *ecu, const c5_fd_frame_t *request,
                     c5_fd_frame_t *reply) {
    uint32_t sequence;
    uint16_t value;
    if (ecu == NULL || ecu->mode != C5_EXCHANGE || ecu->replied || reply == NULL ||
        !decode(request, REQUEST, &sequence, &value)) {
        return false;
    }

    *reply = encode(REPLY, sequence, value);
    ecu->replied = true;
    return true;
}

bool c5_fd_gateway_accept(c5_fd_gateway_t *gateway, const c5_fd_frame_t *reply) {
    uint32_t sequence;
    uint16_t value;
    if (gateway == NULL || gateway->mode != C5_EXCHANGE || !gateway->issued ||
        !gateway->pending || !decode(reply, REPLY, &sequence, &value) ||
        sequence != gateway->sequence || value != gateway->value) {
        return false;
    }

    /* Retain issued after completion so delayed traffic cannot reopen an exchange. */
    gateway->pending = false;
    return true;
}

#include "h1/motor_ecu.h"

#include <string.h>

static bool h1_is_exact_command(const h1_can_frame_t *frame) {
    return frame != NULL && !frame->is_extended && !frame->is_remote &&
           frame->identifier == H1_MOTOR_COMMAND_ID && frame->dlc == 3U;
}

static void h1_make_status(const h1_motor_ecu_t *ecu, h1_can_frame_t *frame) {
    uint8_t flags = 0U;
    memset(frame, 0, sizeof(*frame));
    frame->identifier = H1_MOTOR_STATUS_ID;
    frame->dlc = 8U;
    frame->data[0] = (uint8_t)(ecu->actual_position_ticks & UINT16_C(0xFF));
    frame->data[1] = (uint8_t)(ecu->actual_position_ticks >> 8U);
    frame->data[2] = (uint8_t)(ecu->stored_target_ticks & UINT16_C(0xFF));
    frame->data[3] = (uint8_t)(ecu->stored_target_ticks >> 8U);
    if (ecu->enabled) {
        flags |= 1U;
    }
    if (ecu->moving) {
        flags |= 1U << 1U;
    }
    if (ecu->actual_position_ticks == 0U) {
        flags |= 1U << 2U;
    }
    if (ecu->actual_position_ticks == H1_MOTOR_MAX_POSITION_TICKS) {
        flags |= 1U << 3U;
    }
    frame->data[4] = flags;
    frame->data[5] = ecu->next_status_counter;
    frame->data[6] = H1_MOTOR_FIXED_RATE_TICKS_PER_SECOND;
    frame->data[7] = 0U;
}

static void h1_make_heartbeat(const h1_motor_ecu_t *ecu, h1_can_frame_t *frame) {
    memset(frame, 0, sizeof(*frame));
    frame->identifier = H1_MOTOR_HEARTBEAT_ID;
    frame->dlc = 2U;
    frame->data[0] = 0x01U;
    frame->data[1] = ecu->next_heartbeat_counter;
}

void h1_motor_ecu_init(h1_motor_ecu_t *ecu) {
    if (ecu == NULL) {
        return;
    }
    memset(ecu, 0, sizeof(*ecu));
}

h1_motor_command_result_t h1_motor_ecu_receive(
    h1_motor_ecu_t *ecu,
    const h1_can_frame_t *frame
) {
    uint16_t target;
    const uint8_t control = frame != NULL ? frame->data[2] : 0U;
    /* An extended numeric match is unrelated fixture traffic, as in Rust. */
    if (ecu == NULL || frame == NULL || frame->identifier != H1_MOTOR_COMMAND_ID ||
        frame->is_extended) {
        return H1_MOTOR_COMMAND_IGNORED;
    }
    if (!h1_is_exact_command(frame)) {
        return H1_MOTOR_COMMAND_REJECTED;
    }
    target = (uint16_t)frame->data[0] | ((uint16_t)frame->data[1] << 8U);
    if ((control & UINT8_C(0xFE)) != 0U || target > H1_MOTOR_MAX_POSITION_TICKS ||
        ((control & 1U) == 0U && target != 0U)) {
        return H1_MOTOR_COMMAND_REJECTED;
    }
    if ((control & 1U) != 0U) {
        ecu->enabled = true;
        ecu->stored_target_ticks = target;
        ecu->moving = ecu->actual_position_ticks != target;
    } else {
        ecu->enabled = false;
        ecu->stored_target_ticks = ecu->actual_position_ticks;
        ecu->moving = false;
    }
    return H1_MOTOR_COMMAND_ACCEPTED;
}

void h1_motor_ecu_tick_10ms(h1_motor_ecu_t *ecu, h1_motor_ecu_outputs_t *out) {
    if (ecu == NULL || out == NULL) {
        return;
    }
    memset(out, 0, sizeof(*out));
    if (ecu->enabled && ecu->actual_position_ticks < ecu->stored_target_ticks) {
        ++ecu->actual_position_ticks;
    } else if (ecu->enabled && ecu->actual_position_ticks > ecu->stored_target_ticks) {
        --ecu->actual_position_ticks;
    }
    ecu->moving = ecu->enabled && ecu->actual_position_ticks != ecu->stored_target_ticks;
    ++ecu->ticks_since_status;
    ++ecu->ticks_since_heartbeat;
    if (ecu->ticks_since_status == H1_MOTOR_STATUS_INTERVAL_TICKS) {
        ecu->ticks_since_status = 0U;
        h1_make_status(ecu, &out->status);
        out->publish_status = true;
        ++ecu->next_status_counter;
    }
    if (ecu->ticks_since_heartbeat == H1_MOTOR_HEARTBEAT_INTERVAL_TICKS) {
        ecu->ticks_since_heartbeat = 0U;
        h1_make_heartbeat(ecu, &out->heartbeat);
        out->publish_heartbeat = true;
        ++ecu->next_heartbeat_counter;
    }
}

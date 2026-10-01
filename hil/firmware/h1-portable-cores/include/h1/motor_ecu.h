#ifndef CANSIM_H1_MOTOR_ECU_H
#define CANSIM_H1_MOTOR_ECU_H

#include <stdbool.h>
#include <stdint.h>

#include "h1/can_frame.h"

enum {
    H1_MOTOR_COMMAND_ID = 0x100,
    H1_MOTOR_STATUS_ID = 0x101,
    H1_MOTOR_HEARTBEAT_ID = 0x102,
    H1_MOTOR_MAX_POSITION_TICKS = 1000,
    H1_MOTOR_STATUS_INTERVAL_TICKS = 10,
    H1_MOTOR_HEARTBEAT_INTERVAL_TICKS = 50,
    H1_MOTOR_FIXED_RATE_TICKS_PER_SECOND = 100,
};

typedef enum {
    H1_MOTOR_COMMAND_IGNORED,
    H1_MOTOR_COMMAND_ACCEPTED,
    H1_MOTOR_COMMAND_REJECTED,
} h1_motor_command_result_t;

typedef struct {
    uint16_t actual_position_ticks;
    uint16_t stored_target_ticks;
    bool enabled;
    bool moving;
    uint8_t next_status_counter;
    uint8_t next_heartbeat_counter;
    uint8_t ticks_since_status;
    uint8_t ticks_since_heartbeat;
} h1_motor_ecu_t;

/* Outputs are frame intents only. A later TWAI adapter owns physical TX. */
typedef struct {
    bool publish_status;
    h1_can_frame_t status;
    bool publish_heartbeat;
    h1_can_frame_t heartbeat;
} h1_motor_ecu_outputs_t;

void h1_motor_ecu_init(h1_motor_ecu_t *ecu);
h1_motor_command_result_t h1_motor_ecu_receive(
    h1_motor_ecu_t *ecu,
    const h1_can_frame_t *frame
);
/* Advances one exact 10 ms fixture tick and returns due frame intents. */
void h1_motor_ecu_tick_10ms(h1_motor_ecu_t *ecu, h1_motor_ecu_outputs_t *out);

#endif

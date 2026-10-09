#ifndef CANSIM_H1_SERVO_POLICY_H
#define CANSIM_H1_SERVO_POLICY_H

#include "h1/motor_ecu.h"
#include "h1/servo_actuator.h"

enum {
    H1_SERVO_INITIAL_MIN_TARGET = 400,
    H1_SERVO_NEUTRAL_TARGET = 500,
    H1_SERVO_INITIAL_MAX_TARGET = 600,
};

typedef enum {
    H1_SERVO_DISABLED = 0,
    H1_SERVO_WAIT_NEUTRAL,
    H1_SERVO_ACTIVE,
    H1_SERVO_FAULTED,
} h1_servo_state_t;

typedef struct {
    h1_servo_state_t state;
} h1_servo_policy_t;

typedef enum {
    H1_SERVO_NO_CHANGE = 0,
    H1_SERVO_SET_PULSE,
    H1_SERVO_STOP_PULSES,
    H1_SERVO_NEUTRAL_REQUIRED,
    H1_SERVO_RANGE_REJECTED,
    H1_SERVO_FAULT_LATCHED,
    H1_SERVO_DRIVER_FAILED,
} h1_servo_action_t;

/* Enabled policy starts without pulse output, awaiting an accepted neutral. */
void h1_servo_policy_init(h1_servo_policy_t *policy, bool enabled);

/*
 * Consumes only the existing ECU's admission result and post-command state.
 * Ignored/rejected CAN commands do nothing. Actuator refusals do not change ECU
 * acceptance or its inferred status. The reduced target range is 400..600
 * (1380..1620 us); the first enabled output after boot/stop must be target 500.
 */
h1_servo_action_t h1_servo_policy_receive(
    h1_servo_policy_t *policy,
    h1_motor_command_result_t admission,
    const h1_motor_ecu_t *ecu,
    uint16_t *out_pulse_us
);

/* A configured actuator stays faulted until reset; CAN commands cannot clear it. */
void h1_servo_policy_latch_fault(h1_servo_policy_t *policy);

/* Nearest-integer duty for the 65536-count, 20 ms period; half rounds up. */
uint32_t h1_servo_pulse_to_duty_16bit(uint16_t pulse_us);

#endif

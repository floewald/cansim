#include "h1/servo_policy.h"

#include <stddef.h>

void h1_servo_policy_init(h1_servo_policy_t *policy, bool enabled) {
    if (policy != NULL) {
        policy->state = enabled ? H1_SERVO_WAIT_NEUTRAL : H1_SERVO_DISABLED;
    }
}

h1_servo_action_t h1_servo_policy_receive(
    h1_servo_policy_t *policy,
    h1_motor_command_result_t admission,
    const h1_motor_ecu_t *ecu,
    uint16_t *out_pulse_us
) {
    if (policy == NULL || ecu == NULL || out_pulse_us == NULL ||
        admission != H1_MOTOR_COMMAND_ACCEPTED || policy->state == H1_SERVO_DISABLED) {
        return H1_SERVO_NO_CHANGE;
    }
    if (policy->state == H1_SERVO_FAULTED) {
        return H1_SERVO_FAULT_LATCHED;
    }
    if (!ecu->enabled) {
        policy->state = H1_SERVO_WAIT_NEUTRAL;
        return H1_SERVO_STOP_PULSES;
    }
    if (ecu->stored_target_ticks < H1_SERVO_INITIAL_MIN_TARGET ||
        ecu->stored_target_ticks > H1_SERVO_INITIAL_MAX_TARGET) {
        return H1_SERVO_RANGE_REJECTED;
    }
    if (policy->state == H1_SERVO_WAIT_NEUTRAL &&
        ecu->stored_target_ticks != H1_SERVO_NEUTRAL_TARGET) {
        return H1_SERVO_NEUTRAL_REQUIRED;
    }
    policy->state = H1_SERVO_ACTIVE;
    *out_pulse_us = h1_servo_target_to_pulse_us(ecu->stored_target_ticks);
    return H1_SERVO_SET_PULSE;
}

void h1_servo_policy_latch_fault(h1_servo_policy_t *policy) {
    if (policy != NULL && policy->state != H1_SERVO_DISABLED) {
        policy->state = H1_SERVO_FAULTED;
    }
}

uint32_t h1_servo_pulse_to_duty_16bit(uint16_t pulse_us) {
    return ((uint32_t)pulse_us * UINT32_C(65536) + H1_SERVO_PERIOD_US / 2U) /
           H1_SERVO_PERIOD_US;
}

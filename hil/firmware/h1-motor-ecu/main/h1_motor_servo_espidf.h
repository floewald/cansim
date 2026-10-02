#ifndef CANSIM_H1_MOTOR_SERVO_ESP_IDF_H
#define CANSIM_H1_MOTOR_SERVO_ESP_IDF_H

#include "esp_err.h"
#include "h1/servo_policy.h"

/* One instance/channel owned exclusively by the motor ECU's main task. */
typedef struct {
    h1_servo_policy_t policy;
    bool channel_attempted;
} h1_motor_servo_t;

/*
 * A disabled adapter touches no GPIO/peripheral. Enabled setup configures a
 * 50 Hz / 16-bit LEDC channel at zero duty: boot never commands a servo pulse.
 * Physical/profile/verification authorization belongs to h1_board_config.h.
 */
esp_err_t h1_motor_servo_init(h1_motor_servo_t *servo, bool enabled, int gpio);

h1_servo_action_t h1_motor_servo_receive(
    h1_motor_servo_t *servo,
    h1_motor_command_result_t admission,
    const h1_motor_ecu_t *ecu
);

/* Latches off and attempts idle-low stop; it cannot remove external servo power. */
esp_err_t h1_motor_servo_latch_fault(h1_motor_servo_t *servo);

#endif

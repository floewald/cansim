#include "h1_motor_servo_espidf.h"

#include <stddef.h>

#include "driver/ledc.h"

static bool h1_servo_gpio_allowed(int gpio) {
    return gpio == 18 || gpio == 19 || gpio == 23 || gpio == 25 || gpio == 26 ||
           gpio == 27 || gpio == 32 || gpio == 33;
}

esp_err_t h1_motor_servo_latch_fault(h1_motor_servo_t *servo) {
    if (servo == NULL) {
        return ESP_ERR_INVALID_ARG;
    }
    h1_servo_policy_latch_fault(&servo->policy);
    return servo->channel_attempted ? ledc_stop(LEDC_LOW_SPEED_MODE, LEDC_CHANNEL_0, 0U) : ESP_OK;
}

esp_err_t h1_motor_servo_init(h1_motor_servo_t *servo, bool enabled, int gpio) {
    if (servo == NULL) {
        return ESP_ERR_INVALID_ARG;
    }
    h1_servo_policy_init(&servo->policy, enabled);
    servo->channel_attempted = false;
    if (!enabled) {
        return ESP_OK;
    }
    if (!h1_servo_gpio_allowed(gpio)) {
        h1_servo_policy_latch_fault(&servo->policy);
        return ESP_ERR_INVALID_ARG;
    }
    const ledc_timer_config_t timer = {
        .speed_mode = LEDC_LOW_SPEED_MODE,
        .duty_resolution = LEDC_TIMER_16_BIT,
        .timer_num = LEDC_TIMER_0,
        .freq_hz = H1_SERVO_REFRESH_HZ,
        .clk_cfg = LEDC_USE_APB_CLK,
    };
    const ledc_channel_config_t channel = {
        .gpio_num = gpio,
        .speed_mode = LEDC_LOW_SPEED_MODE,
        .channel = LEDC_CHANNEL_0,
        .intr_type = LEDC_INTR_DISABLE,
        .timer_sel = LEDC_TIMER_0,
        .duty = 0U,
        .hpoint = 0,
    };
    esp_err_t result = ledc_timer_config(&timer);
    if (result == ESP_OK) {
        /* A failed channel configuration may have partially touched hardware. */
        servo->channel_attempted = true;
        result = ledc_channel_config(&channel);
    }
    if (result != ESP_OK) {
        (void)h1_motor_servo_latch_fault(servo);
    }
    return result;
}

h1_servo_action_t h1_motor_servo_receive(
    h1_motor_servo_t *servo,
    h1_motor_command_result_t admission,
    const h1_motor_ecu_t *ecu
) {
    uint16_t pulse_us = 0U;
    if (servo == NULL) {
        return H1_SERVO_NO_CHANGE;
    }
    const h1_servo_action_t action = h1_servo_policy_receive(
        &servo->policy, admission, ecu, &pulse_us
    );
    esp_err_t result = ESP_OK;
    if (action == H1_SERVO_SET_PULSE) {
        result = ledc_set_duty(
            LEDC_LOW_SPEED_MODE, LEDC_CHANNEL_0, h1_servo_pulse_to_duty_16bit(pulse_us)
        );
        if (result == ESP_OK) {
            result = ledc_update_duty(LEDC_LOW_SPEED_MODE, LEDC_CHANNEL_0);
        }
    } else if (action == H1_SERVO_STOP_PULSES) {
        result = ledc_stop(LEDC_LOW_SPEED_MODE, LEDC_CHANNEL_0, 0U);
    }
    if (result != ESP_OK) {
        (void)h1_motor_servo_latch_fault(servo);
        return H1_SERVO_DRIVER_FAILED;
    }
    return action;
}

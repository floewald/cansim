#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "driver/ledc.h"
#include "h1/servo_policy.h"
#include "h1_motor_servo_espidf.h"

static struct {
    ledc_timer_config_t timer;
    ledc_channel_config_t channel;
    unsigned int timer_calls;
    unsigned int channel_calls;
    unsigned int set_calls;
    unsigned int update_calls;
    unsigned int stop_calls;
    uint32_t duty;
    esp_err_t timer_result;
    esp_err_t channel_result;
    esp_err_t set_result;
    esp_err_t update_result;
    esp_err_t stop_result;
} driver;

esp_err_t ledc_timer_config(const ledc_timer_config_t *config) {
    driver.timer = *config;
    ++driver.timer_calls;
    return driver.timer_result;
}

esp_err_t ledc_channel_config(const ledc_channel_config_t *config) {
    driver.channel = *config;
    ++driver.channel_calls;
    return driver.channel_result;
}

esp_err_t ledc_set_duty(ledc_mode_t mode, ledc_channel_t channel, uint32_t duty) {
    assert(mode == LEDC_LOW_SPEED_MODE && channel == LEDC_CHANNEL_0);
    driver.duty = duty;
    ++driver.set_calls;
    return driver.set_result;
}

esp_err_t ledc_update_duty(ledc_mode_t mode, ledc_channel_t channel) {
    assert(mode == LEDC_LOW_SPEED_MODE && channel == LEDC_CHANNEL_0);
    ++driver.update_calls;
    return driver.update_result;
}

esp_err_t ledc_stop(ledc_mode_t mode, ledc_channel_t channel, uint32_t idle_level) {
    assert(mode == LEDC_LOW_SPEED_MODE && channel == LEDC_CHANNEL_0 && idle_level == 0U);
    ++driver.stop_calls;
    return driver.stop_result;
}

static h1_can_frame_t command(uint16_t target, bool enabled) {
    const h1_can_frame_t frame = {
        .identifier = H1_MOTOR_COMMAND_ID,
        .dlc = 3U,
        .data = {(uint8_t)target, (uint8_t)(target >> 8U), enabled ? 1U : 0U},
    };
    return frame;
}

static h1_servo_action_t receive(
    h1_motor_servo_t *servo,
    h1_motor_ecu_t *ecu,
    const h1_can_frame_t *frame
) {
    const h1_motor_command_result_t admitted = h1_motor_ecu_receive(ecu, frame);
    return h1_motor_servo_receive(servo, admitted, ecu);
}

static void test_default_off_and_boot_do_not_generate_a_pulse(void) {
    h1_motor_servo_t servo;
    h1_motor_ecu_t ecu;
    h1_can_frame_t frame = command(500U, true);
    memset(&driver, 0, sizeof(driver));
    h1_motor_ecu_init(&ecu);
    assert(h1_motor_servo_init(&servo, false, -1) == ESP_OK);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_NO_CHANGE);
    assert(driver.timer_calls == 0U && driver.channel_calls == 0U && driver.set_calls == 0U);
    assert(h1_motor_servo_latch_fault(&servo) == ESP_OK);
    assert(driver.stop_calls == 0U);

    assert(h1_motor_servo_init(&servo, true, 18) == ESP_OK);
    assert(driver.timer_calls == 1U && driver.channel_calls == 1U);
    assert(driver.timer.freq_hz == 50U && driver.timer.duty_resolution == LEDC_TIMER_16_BIT);
    assert(driver.timer.speed_mode == LEDC_LOW_SPEED_MODE && driver.timer.clk_cfg == LEDC_USE_APB_CLK);
    assert(driver.channel.gpio_num == 18 && driver.channel.duty == 0U && driver.channel.hpoint == 0);
    assert(driver.set_calls == 0U && driver.update_calls == 0U);
    assert(servo.policy.state == H1_SERVO_WAIT_NEUTRAL);
}

static void test_neutral_gate_range_and_stop_preserve_virtual_ecu_admission(void) {
    h1_motor_servo_t servo;
    h1_motor_ecu_t ecu;
    h1_can_frame_t frame;
    memset(&driver, 0, sizeof(driver));
    h1_motor_ecu_init(&ecu);
    assert(h1_motor_servo_init(&servo, true, 18) == ESP_OK);

    frame = command(400U, true);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_NEUTRAL_REQUIRED);
    assert(ecu.enabled && ecu.stored_target_ticks == 400U && driver.set_calls == 0U);
    frame = command(500U, true);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_SET_PULSE);
    assert(servo.policy.state == H1_SERVO_ACTIVE);
    assert(driver.duty == 4915U && driver.update_calls == 1U);
    frame = command(400U, true);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_SET_PULSE);
    assert(driver.duty == 4522U);
    frame = command(600U, true);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_SET_PULSE);
    assert(driver.duty == 5308U);
    frame = command(399U, true);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_RANGE_REJECTED);
    assert(ecu.stored_target_ticks == 399U && driver.duty == 5308U);
    frame = command(601U, true);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_RANGE_REJECTED);
    assert(ecu.stored_target_ticks == 601U && driver.set_calls == 3U);
    frame = command(0U, false);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_STOP_PULSES);
    assert(!ecu.enabled && driver.stop_calls == 1U);
    assert(servo.policy.state == H1_SERVO_WAIT_NEUTRAL);
    frame = command(600U, true);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_NEUTRAL_REQUIRED);
    assert(driver.set_calls == 3U);
    frame = command(500U, true);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_SET_PULSE);
    assert(driver.set_calls == 4U && driver.update_calls == 4U);
}

static void test_invalid_and_unrelated_can_frames_never_change_actuator_state(void) {
    h1_motor_servo_t servo;
    h1_motor_ecu_t ecu;
    h1_can_frame_t frame;
    memset(&driver, 0, sizeof(driver));
    h1_motor_ecu_init(&ecu);
    assert(h1_motor_servo_init(&servo, true, 18) == ESP_OK);
    frame = command(500U, true);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_SET_PULSE);
    frame = command(1001U, true);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_NO_CHANGE);
    frame = command(500U, true);
    frame.data[2] = 0x81U;
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_NO_CHANGE);
    frame = command(500U, true);
    frame.dlc = 2U;
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_NO_CHANGE);
    frame = command(0U, false);
    frame.is_extended = true;
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_NO_CHANGE);
    frame = command(0U, false);
    frame.is_remote = true;
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_NO_CHANGE);
    frame = command(0U, false);
    frame.identifier = H1_MOTOR_STATUS_ID;
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_NO_CHANGE);
    assert(driver.set_calls == 1U && driver.update_calls == 1U && driver.stop_calls == 0U);
    assert(servo.policy.state == H1_SERVO_ACTIVE && ecu.stored_target_ticks == 500U);
}

static void test_fault_latches_output_off_until_reset_even_if_stop_fails(void) {
    h1_motor_servo_t servo;
    h1_motor_ecu_t ecu;
    h1_can_frame_t frame = command(500U, true);
    memset(&driver, 0, sizeof(driver));
    h1_motor_ecu_init(&ecu);
    assert(h1_motor_servo_init(&servo, true, 18) == ESP_OK);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_SET_PULSE);
    driver.stop_result = ESP_FAIL;
    assert(h1_motor_servo_latch_fault(&servo) == ESP_FAIL);
    assert(driver.stop_calls == 1U && servo.policy.state == H1_SERVO_FAULTED);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_FAULT_LATCHED);
    frame = command(0U, false);
    assert(receive(&servo, &ecu, &frame) == H1_SERVO_FAULT_LATCHED);
    assert(driver.set_calls == 1U && driver.stop_calls == 1U);
}

static void test_pwm_driver_errors_latch_and_stop_best_effort(void) {
    h1_motor_servo_t servo;
    h1_motor_ecu_t ecu;
    h1_can_frame_t frame = command(500U, true);
    for (unsigned int failure = 0U; failure < 5U; ++failure) {
        memset(&driver, 0, sizeof(driver));
        h1_motor_ecu_init(&ecu);
        if (failure == 0U) {
            driver.timer_result = ESP_FAIL;
        } else if (failure == 1U) {
            driver.channel_result = ESP_FAIL;
        }
        const esp_err_t started = h1_motor_servo_init(&servo, true, 18);
        if (failure < 2U) {
            assert(started == ESP_FAIL && servo.policy.state == H1_SERVO_FAULTED);
        } else {
            assert(started == ESP_OK);
            if (failure == 2U) {
                driver.set_result = ESP_FAIL;
            } else if (failure == 3U) {
                driver.update_result = ESP_FAIL;
            } else {
                driver.stop_result = ESP_FAIL;
                frame = command(0U, false);
            }
            assert(receive(&servo, &ecu, &frame) == H1_SERVO_DRIVER_FAILED);
            assert(servo.policy.state == H1_SERVO_FAULTED && driver.stop_calls >= 1U);
        }
        frame = command(500U, true);
        const unsigned int writes_before = driver.set_calls;
        assert(receive(&servo, &ecu, &frame) == H1_SERVO_FAULT_LATCHED);
        assert(driver.set_calls == writes_before);
    }
}

static void test_gpio_allowlist_rejects_can_boot_flash_and_input_only_pins(void) {
    static const int allowed[] = {18, 19, 23, 25, 26, 27, 32, 33};
    for (int gpio = -1; gpio <= 39; ++gpio) {
        bool expected = false;
        for (size_t index = 0U; index < sizeof(allowed) / sizeof(allowed[0]); ++index) {
            expected = expected || gpio == allowed[index];
        }
        h1_motor_servo_t servo;
        memset(&driver, 0, sizeof(driver));
        assert((h1_motor_servo_init(&servo, true, gpio) == ESP_OK) == expected);
        assert(driver.channel_calls == (expected ? 1U : 0U));
    }
}

static void test_reduced_range_pulse_and_duty_rounding_is_bounded_and_monotonic(void) {
    h1_servo_policy_t policy;
    h1_motor_ecu_t ecu;
    uint16_t pulse_us = 0U;
    uint32_t previous_duty = 0U;
    h1_servo_policy_init(&policy, true);
    h1_motor_ecu_init(&ecu);
    h1_can_frame_t frame = command(500U, true);
    assert(h1_servo_policy_receive(
        &policy, h1_motor_ecu_receive(&ecu, &frame), &ecu, &pulse_us
    ) == H1_SERVO_SET_PULSE);
    for (uint16_t target = 400U; target <= 600U; ++target) {
        frame = command(target, true);
        assert(h1_servo_policy_receive(
            &policy, h1_motor_ecu_receive(&ecu, &frame), &ecu, &pulse_us
        ) == H1_SERVO_SET_PULSE);
        assert(pulse_us >= 1380U && pulse_us <= 1620U);
        const uint32_t duty = h1_servo_pulse_to_duty_16bit(pulse_us);
        assert(duty >= 4522U && duty <= 5308U && duty >= previous_duty);
        /* Rounding error cannot exceed half one LEDC counter tick. */
        const int64_t error = (int64_t)duty * 20000 - (int64_t)pulse_us * 65536;
        assert(error >= -10000 && error <= 10000);
        previous_duty = duty;
    }
}

int main(void) {
    test_default_off_and_boot_do_not_generate_a_pulse();
    test_neutral_gate_range_and_stop_preserve_virtual_ecu_admission();
    test_invalid_and_unrelated_can_frames_never_change_actuator_state();
    test_fault_latches_output_off_until_reset_even_if_stop_fails();
    test_pwm_driver_errors_latch_and_stop_best_effort();
    test_gpio_allowlist_rejects_can_boot_flash_and_input_only_pins();
    test_reduced_range_pulse_and_duty_rounding_is_bounded_and_monotonic();
    (void)puts("h1 servo actuator tests passed");
    return 0;
}

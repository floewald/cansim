#include "h1_board_config.h"
#include "h1_motor_twai_espidf.h"
#include "h1_motor_servo_espidf.h"

#include <inttypes.h>

#include "driver/twai.h"
#include "esp_err.h"
#include "esp_log.h"
#include "esp_timer.h"
#include "freertos/FreeRTOS.h"
#include "h1/motor_ecu.h"
#include "h1/fault_bench.h"

#if CONFIG_CANSIM_H1_PHYSICAL_PROFILE && H1_BOARD_ROLE != H1_BOARD_ROLE_MOTOR_ECU
#error "H1 motor ECU physical image requires H1_BOARD_ROLE_MOTOR_ECU"
#endif

static const char *const TAG = "cansim-h1-motor";

enum {
    H1_MOTOR_TICK_US = 10000,
    /* Catch up brief scheduler delays, then report/skip rather than burst. */
    H1_MOTOR_MAX_CATCH_UP_TICKS = 4,
};

static void latch_servo_fault(h1_motor_servo_t *servo) {
    if (servo->policy.state == H1_SERVO_DISABLED || servo->policy.state == H1_SERVO_FAULTED) {
        return;
    }
    const esp_err_t stopped = h1_motor_servo_latch_fault(servo);
    ESP_LOGE(
        TAG, "servo output latched off until reset; best-effort pulse stop: %s",
        esp_err_to_name(stopped)
    );
}

static void apply_servo_command(
    h1_motor_servo_t *servo,
    h1_motor_command_result_t admission,
    const h1_motor_ecu_t *ecu
) {
    const h1_servo_action_t action = h1_motor_servo_receive(servo, admission, ecu);
    if (action == H1_SERVO_SET_PULSE) {
        ESP_LOGI(
            TAG, "servo command target=%u pulse=%u us; motor status remains inferred",
            (unsigned int)ecu->stored_target_ticks,
            (unsigned int)h1_servo_target_to_pulse_us(ecu->stored_target_ticks)
        );
    } else if (action == H1_SERVO_STOP_PULSES) {
        ESP_LOGI(TAG, "servo pulses stopped; next output requires target 500 neutral");
    } else if (action == H1_SERVO_NEUTRAL_REQUIRED) {
        ESP_LOGW(TAG, "servo output refused: first enabled target must be 500 neutral");
    } else if (action == H1_SERVO_RANGE_REJECTED) {
        ESP_LOGW(
            TAG, "servo output refused: target %u outside reduced actuator range 400..600",
            (unsigned int)ecu->stored_target_ticks
        );
    } else if (action == H1_SERVO_FAULT_LATCHED || action == H1_SERVO_DRIVER_FAILED) {
        ESP_LOGE(TAG, "servo output fault-latched until reset; pulse stop is best effort");
    }
}

static bool report_alerts(uint32_t alerts) {
    if ((alerts & TWAI_ALERT_BUS_OFF) != 0U) {
        ESP_LOGE(TAG, "controller bus-off; fixed output publication is latched off until reset");
        return true;
    } else if ((alerts & (TWAI_ALERT_TX_FAILED | TWAI_ALERT_TX_RETRIED |
                           TWAI_ALERT_BUS_ERROR | TWAI_ALERT_ERR_PASS |
                           TWAI_ALERT_RX_QUEUE_FULL | TWAI_ALERT_RX_FIFO_OVERRUN |
                           TWAI_ALERT_PERIPH_RESET)) != 0U) {
        ESP_LOGW(TAG, "controller health/loss alert 0x%08" PRIx32, alerts);
    }
    return false;
}

static bool publish_if_due(bool due, const h1_can_frame_t *frame) {
    if (!due) {
        return true;
    }
    const esp_err_t result = h1_motor_twai_publish_fixed_output(frame);
    if (result != ESP_OK) {
        ESP_LOGW(TAG, "fixed output not queued: %s", esp_err_to_name(result));
        return false;
    }
    return true;
}

static TickType_t wait_until_next_tick(uint64_t next_tick_us, uint64_t now_us) {
    if (now_us >= next_tick_us) {
        return 0;
    }
    const uint64_t remaining_us = next_tick_us - now_us;
    const uint64_t rounded_up_ms = (remaining_us + 999U) / 1000U;
    return pdMS_TO_TICKS((TickType_t)rounded_up_ms);
}

static void advance_due_ticks(
    h1_motor_ecu_t *ecu,
    uint64_t *next_tick_us,
    uint64_t now_us,
    bool publication_latched_off,
    h1_motor_servo_t *servo,
    h1_ecu_fault_bench_t *fault_bench
) {
    uint8_t due_ticks = 0U;
    while (now_us >= *next_tick_us && due_ticks < H1_MOTOR_MAX_CATCH_UP_TICKS) {
        h1_motor_ecu_outputs_t outputs;
        h1_motor_ecu_tick_10ms(ecu, &outputs);
        const bool suppress_status = h1_ecu_fault_bench_suppress_status(
            fault_bench, outputs.publish_status
        );
        if (!publication_latched_off) {
            /* Intentional absence is not a driver failure and never pauses
             * plant ticks, RX, counters or heartbeat. Default images skip none. */
            const bool status_queued = publish_if_due(
                outputs.publish_status && !suppress_status, &outputs.status
            );
            const bool heartbeat_queued = publish_if_due(outputs.publish_heartbeat, &outputs.heartbeat);
            if (!status_queued || !heartbeat_queued) {
                latch_servo_fault(servo);
            }
        }
        *next_tick_us += H1_MOTOR_TICK_US;
        ++due_ticks;
    }
    if (now_us >= *next_tick_us) {
        const uint64_t skipped_ticks = 1U + ((now_us - *next_tick_us) / H1_MOTOR_TICK_US);
        *next_tick_us += skipped_ticks * H1_MOTOR_TICK_US;
        ESP_LOGW(
            TAG,
            "motor scheduler late; skipped %" PRIu64 " fixture ticks rather than burst",
            skipped_ticks
        );
    }
}

static void run_verified_motor(void) {
    h1_motor_ecu_t ecu;
    h1_motor_servo_t servo;
    h1_ecu_fault_bench_t fault_bench;
    bool publication_latched_off = false;
    const esp_err_t start = h1_motor_twai_start(H1_TWAI_TX_GPIO, H1_TWAI_RX_GPIO);
    if (start != ESP_OK) {
        ESP_LOGE(TAG, "TWAI start failed: %s", esp_err_to_name(start));
        return;
    }
    h1_motor_ecu_init(&ecu);
    h1_ecu_fault_bench_init(&fault_bench, H1_FAULT_BENCH_ENABLED);
    const esp_err_t servo_start = h1_motor_servo_init(&servo, H1_SERVO_ENABLED, H1_SERVO_GPIO);
    if (servo_start != ESP_OK) {
        ESP_LOGE(TAG, "servo setup failed and output is fault-latched: %s", esp_err_to_name(servo_start));
    } else if (H1_SERVO_ENABLED) {
        ESP_LOGI(
            TAG, "servo prepared on GPIO%d at zero duty; target500 neutral required; range400..600",
            H1_SERVO_GPIO
        );
    }
    ESP_LOGI(TAG, "ready: fixed Classic-only motor-target-v1 ECU at 500 kbit/s");

    uint64_t next_tick_us = (uint64_t)esp_timer_get_time() + H1_MOTOR_TICK_US;

    for (;;) {
        uint32_t alerts = 0U;
        const uint64_t before_wait_us = (uint64_t)esp_timer_get_time();
        const esp_err_t alert_result = h1_motor_twai_wait_alerts(
            &alerts,
            wait_until_next_tick(next_tick_us, before_wait_us)
        );
        if (alert_result == ESP_OK) {
            h1_can_frame_t received;
            const bool bus_off = report_alerts(alerts);
            publication_latched_off = bus_off || publication_latched_off;
            if (bus_off || (alerts & TWAI_ALERT_PERIPH_RESET) != 0U) {
                latch_servo_fault(&servo);
            }
            esp_err_t receive_result;
            while ((receive_result = h1_motor_twai_receive(&received)) == ESP_OK) {
                const h1_motor_command_result_t admission = h1_motor_ecu_receive(&ecu, &received);
                apply_servo_command(&servo, admission, &ecu);
            }
            if (receive_result != ESP_ERR_TIMEOUT) {
                ESP_LOGE(TAG, "TWAI receive failed: %s", esp_err_to_name(receive_result));
                latch_servo_fault(&servo);
            }
        } else if (alert_result != ESP_ERR_TIMEOUT) {
            ESP_LOGE(TAG, "TWAI alert read failed: %s", esp_err_to_name(alert_result));
            latch_servo_fault(&servo);
        }
        /* RX/TX alerts only wake this loop; monotonic time decides plant ticks. */
        advance_due_ticks(
            &ecu,
            &next_tick_us,
            (uint64_t)esp_timer_get_time(),
            publication_latched_off,
            &servo,
            &fault_bench
        );
    }
}

void app_main(void) {
    if (H1_BOARD_WIRING_VERIFIED && H1_BOARD_ROLE == H1_BOARD_ROLE_MOTOR_ECU) {
        run_verified_motor();
        return;
    }

    ESP_LOGE(
        TAG,
        "safe motor image: TWAI disabled; physical build needs verified motor-ECU role"
    );
}

#include "h1_board_config.h"
#include "h1_motor_twai_espidf.h"

#include <inttypes.h>

#include "driver/twai.h"
#include "esp_err.h"
#include "esp_log.h"
#include "esp_timer.h"
#include "freertos/FreeRTOS.h"
#include "h1/motor_ecu.h"

#if CONFIG_CANSIM_H1_PHYSICAL_PROFILE && H1_BOARD_ROLE != H1_BOARD_ROLE_MOTOR_ECU
#error "H1 motor ECU physical image requires H1_BOARD_ROLE_MOTOR_ECU"
#endif

static const char *const TAG = "cansim-h1-motor";

enum {
    H1_MOTOR_TICK_US = 10000,
    /* Catch up brief scheduler delays, then report/skip rather than burst. */
    H1_MOTOR_MAX_CATCH_UP_TICKS = 4,
};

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
    bool publication_latched_off
) {
    uint8_t due_ticks = 0U;
    while (now_us >= *next_tick_us && due_ticks < H1_MOTOR_MAX_CATCH_UP_TICKS) {
        h1_motor_ecu_outputs_t outputs;
        h1_motor_ecu_tick_10ms(ecu, &outputs);
        if (!publication_latched_off) {
            (void)publish_if_due(outputs.publish_status, &outputs.status);
            (void)publish_if_due(outputs.publish_heartbeat, &outputs.heartbeat);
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
    bool publication_latched_off = false;
    const esp_err_t start = h1_motor_twai_start(H1_TWAI_TX_GPIO, H1_TWAI_RX_GPIO);
    if (start != ESP_OK) {
        ESP_LOGE(TAG, "TWAI start failed: %s", esp_err_to_name(start));
        return;
    }
    h1_motor_ecu_init(&ecu);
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
            publication_latched_off = report_alerts(alerts) || publication_latched_off;
            while (h1_motor_twai_try_receive(&received)) {
                (void)h1_motor_ecu_receive(&ecu, &received);
            }
        } else if (alert_result != ESP_ERR_TIMEOUT) {
            ESP_LOGE(TAG, "TWAI alert read failed: %s", esp_err_to_name(alert_result));
        }
        /* RX/TX alerts only wake this loop; monotonic time decides plant ticks. */
        advance_due_ticks(
            &ecu,
            &next_tick_us,
            (uint64_t)esp_timer_get_time(),
            publication_latched_off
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

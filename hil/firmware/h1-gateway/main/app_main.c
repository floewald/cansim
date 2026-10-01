#include "h1_board_config.h"
#include "h1_gateway_twai_espidf.h"

#include <inttypes.h>

#include "driver/twai.h"
#include "esp_err.h"
#include "esp_log.h"
#include "freertos/FreeRTOS.h"
#include "h1/gateway_core.h"

#if CONFIG_CANSIM_H1_PHYSICAL_PROFILE && H1_BOARD_ROLE != H1_BOARD_ROLE_GATEWAY
#error "H1 gateway physical image requires H1_BOARD_ROLE_GATEWAY"
#endif

static const char *const TAG = "cansim-h1-gateway";

static void report_alerts(uint32_t alerts) {
    if ((alerts & TWAI_ALERT_BUS_OFF) != 0U) {
        ESP_LOGE(TAG, "controller bus-off; no application transmit authority exists");
    } else if ((alerts & (TWAI_ALERT_BUS_ERROR | TWAI_ALERT_ERR_PASS |
                           TWAI_ALERT_RX_QUEUE_FULL | TWAI_ALERT_RX_FIFO_OVERRUN |
                           TWAI_ALERT_PERIPH_RESET)) != 0U) {
        ESP_LOGW(TAG, "controller health/loss alert 0x%08" PRIx32, alerts);
    }
}

static void run_verified_gateway(void) {
    h1_gateway_core_t core;
    const h1_gateway_capabilities_t capabilities = h1_gateway_core_capabilities();
    h1_gateway_core_init(&core);
    const esp_err_t start = h1_gateway_twai_start_observation(
        H1_TWAI_TX_GPIO,
        H1_TWAI_RX_GPIO
    );
    if (start != ESP_OK) {
        ESP_LOGE(TAG, "TWAI start failed: %s", esp_err_to_name(start));
        return;
    }

    ESP_LOGI(
        TAG,
        "ready: Classic=%d FD=%d bitrate=%" PRIu32
        "; application TX disarmed; no serial command parser or raw send path",
        capabilities.supports_classic_can,
        capabilities.supports_can_fd,
        capabilities.nominal_bitrate
    );

    for (;;) {
        uint32_t alerts = 0U;
        const esp_err_t result = h1_gateway_twai_wait_alerts(&alerts, pdMS_TO_TICKS(100));
        if (result == ESP_OK) {
            h1_can_frame_t ignored;
            report_alerts(alerts);
            while (h1_gateway_twai_try_receive(&ignored)) {
                /* H1.1d observes only; H1.2 maps validated facts to a session. */
            }
        } else if (result != ESP_ERR_TIMEOUT) {
            ESP_LOGE(TAG, "TWAI alert read failed: %s", esp_err_to_name(result));
        }
    }
}

void app_main(void) {
    if (H1_BOARD_WIRING_VERIFIED && H1_BOARD_ROLE == H1_BOARD_ROLE_GATEWAY) {
        run_verified_gateway();
        return;
    }

    ESP_LOGE(
        TAG,
        "safe gateway image: TWAI disabled; physical build needs verified gateway role"
    );
}

#include "h1_board_config.h"
#include "h1_gateway_twai_espidf.h"

#include "driver/twai.h"
#include "esp_err.h"
#include "freertos/FreeRTOS.h"
#include "h1/gateway_core.h"

#if CONFIG_CANSIM_H1_PHYSICAL_PROFILE && H1_BOARD_ROLE != H1_BOARD_ROLE_GATEWAY
#error "H1 gateway physical image requires H1_BOARD_ROLE_GATEWAY"
#endif

static void report_alerts(uint32_t alerts) {
    /* H1.4a maps these controller facts to binary protocol events. */
    (void)alerts;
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
        return;
    }
    (void)capabilities;

    for (;;) {
        uint32_t alerts = 0U;
        const esp_err_t result = h1_gateway_twai_wait_alerts(&alerts, pdMS_TO_TICKS(100));
        if (result == ESP_OK) {
            h1_can_frame_t ignored;
            report_alerts(alerts);
            while (h1_gateway_twai_try_receive(&ignored)) {
                /* H1.1d observes only; H1.2 maps validated facts to a session. */
            }
        }
    }
}

void app_main(void) {
    if (H1_BOARD_WIRING_VERIFIED && H1_BOARD_ROLE == H1_BOARD_ROLE_GATEWAY) {
        run_verified_gateway();
        return;
    }

}

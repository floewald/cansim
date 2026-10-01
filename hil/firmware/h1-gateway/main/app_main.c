#include "h1_board_config.h"
#include "h1_gateway_twai_espidf.h"
#include "h1_gateway_uart_espidf.h"

#include "driver/twai.h"
#include "esp_err.h"
#include "esp_random.h"
#include "esp_timer.h"
#include "freertos/FreeRTOS.h"
#include "h1/gateway_runtime.h"

#if CONFIG_CANSIM_H1_PHYSICAL_PROFILE && H1_BOARD_ROLE != H1_BOARD_ROLE_GATEWAY
#error "H1 gateway physical image requires H1_BOARD_ROLE_GATEWAY"
#endif

static void report_alerts(h1_gateway_runtime_t *runtime, uint32_t alerts) {
    const uint32_t loss_alerts = TWAI_ALERT_BUS_OFF | TWAI_ALERT_BUS_ERROR |
                                 TWAI_ALERT_ERR_PASS | TWAI_ALERT_RX_QUEUE_FULL |
                                 TWAI_ALERT_RX_FIFO_OVERRUN | TWAI_ALERT_PERIPH_RESET;
    if ((alerts & loss_alerts) != 0U) {
        h1_gateway_runtime_note_unknown_loss(runtime);
    }
}

static void run_verified_gateway(void) {
    h1_gateway_runtime_t runtime;
    uint32_t boot_id = esp_random();
    if (boot_id == 0U) {
        boot_id = 1U;
    }
    h1_gateway_runtime_init(&runtime, boot_id, 1U);
    if (h1_gateway_uart_start_protocol() != ESP_OK) {
        return;
    }
    const esp_err_t start = h1_gateway_twai_start_observation(
        H1_TWAI_TX_GPIO,
        H1_TWAI_RX_GPIO
    );
    if (start != ESP_OK) {
        return;
    }

    for (;;) {
        uint8_t byte;
        uint32_t alerts = 0U;
        h1_gateway_packet_t packet;
        const esp_err_t result = h1_gateway_twai_wait_alerts(&alerts, 0);
        if (h1_gateway_uart_try_read_byte(&byte, pdMS_TO_TICKS(10))) {
            if (h1_gateway_runtime_receive_uart_byte(
                    &runtime, byte, (uint64_t)esp_timer_get_time()
                ) == H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY &&
                h1_gateway_runtime_peek_capability_response(&runtime, &packet)) {
                h1_gateway_runtime_capability_write_complete(
                    &runtime, h1_gateway_uart_write_packet(&packet)
                );
            }
        }
        if (result == ESP_OK) {
            h1_gateway_twai_observation_t observation;
            report_alerts(&runtime, alerts);
            while (h1_gateway_twai_try_receive(&observation)) {
                (void)h1_gateway_runtime_observe_classic(
                    &runtime, &observation.frame, observation.software_receive_time_us
                );
            }
        }
        if (h1_gateway_runtime_pop_evidence(&runtime, &packet) &&
            !h1_gateway_uart_write_packet(&packet)) {
            h1_gateway_runtime_write_failed(&runtime);
        }
    }
}

void app_main(void) {
    if (H1_BOARD_WIRING_VERIFIED && H1_BOARD_ROLE == H1_BOARD_ROLE_GATEWAY) {
        run_verified_gateway();
        return;
    }

}

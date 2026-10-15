#include "h1_board_config.h"
#include "h1_session_v2_profile.h"
#include "h1_gateway_uart_espidf.h"
#include "h1_gateway_twai_espidf.h"
#include "h1/gateway_rx_runtime_v2.h"
#include "driver/twai.h"
#include "esp_random.h"
#include "esp_timer.h"
static size_t write_bytes(void *context, const uint8_t *bytes, size_t n) {
    (void)context;
    return h1_gateway_uart_write_bytes(bytes, n);
}

void h1_gateway_run_session_v2_rx(void) {
    /* The component is single-owner and larger than a small task's stack. */
    static h1_v2_rx_runtime_t runtime;
    const uint64_t boot = ((uint64_t)esp_random() << 32U) | esp_random();
    if (!h1_v2_rx_runtime_init(&runtime, boot, 1U, 500000U) ||
        h1_gateway_uart_start_protocol() != ESP_OK ||
        h1_gateway_twai_start_observation(H1_TWAI_TX_GPIO, H1_TWAI_RX_GPIO) != ESP_OK) {
        return;
    }
    for (;;) {
        uint8_t byte;
        uint32_t alerts = 0U;
        unsigned i;
        /* Bound UART work and controller draining. Inactive capture discards
         * unadmitted observations; already queued evidence remains ordered. */
        for (i = 0U; i < 256U; ++i) {
            if (!h1_gateway_uart_try_read_byte(&byte, i == 0U ? pdMS_TO_TICKS(10) : 0)) {
                break;
            }
            (void)h1_v2_rx_runtime_receive_byte(&runtime, byte, (uint64_t)esp_timer_get_time());
        }
        if (h1_gateway_twai_wait_alerts(&alerts, 0) == ESP_OK) {
            const uint32_t uncertain = TWAI_ALERT_BUS_OFF | TWAI_ALERT_BUS_ERROR |
                TWAI_ALERT_ERR_PASS | TWAI_ALERT_RX_QUEUE_FULL |
                TWAI_ALERT_RX_FIFO_OVERRUN | TWAI_ALERT_PERIPH_RESET;
            /* No invented loss count or clean Stop over controller uncertainty.
             * This small RX binding fails closed; detailed source receipts are
             * a later profile extension, not an automatic recovery loop. */
            if ((alerts & uncertain) != 0U) {
                (void)h1_v2_rx_runtime_source_failed(&runtime);
            }
        }
        for (i = 0U; i < 32U; ++i) {
            h1_gateway_twai_observation_t observation;
            if (!h1_gateway_twai_try_receive(&observation)) {
                break;
            }
            (void)h1_v2_rx_runtime_observe(&runtime, &observation.frame,
                                        observation.software_receive_time_us);
        }
        /* Write a bounded admitted prefix plus its reserved boundary. Full
         * local UART acceptance is not peer receipt or a physical bus timestamp. */
        for (i = 0U; i < 6U; ++i) {
            if (h1_v2_rx_runtime_write_next(&runtime, write_bytes, NULL) != H1_V2_RX_WRITE_COMPLETE) {
                break;
            }
        }
    }
}

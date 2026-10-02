#include "h1_gateway_twai_espidf.h"

#include <string.h>

#include "driver/twai.h"
#include "h1/motor_ecu.h"

static bool h1_is_exact_motor_target(const h1_can_frame_t *frame) {
    uint16_t target_ticks;
    if (frame == NULL || frame->is_extended || frame->is_remote ||
        frame->identifier != H1_MOTOR_COMMAND_ID || frame->dlc != 3U ||
        frame->data[2] != 1U) {
        return false;
    }
    target_ticks = (uint16_t)frame->data[0] | ((uint16_t)frame->data[1] << 8U);
    return target_ticks <= H1_MOTOR_MAX_POSITION_TICKS;
}

esp_err_t h1_gateway_twai_start_h2_control(int tx_gpio, int rx_gpio) {
    twai_general_config_t general =
        TWAI_GENERAL_CONFIG_DEFAULT(tx_gpio, rx_gpio, TWAI_MODE_NORMAL);
    const twai_timing_config_t timing = TWAI_TIMING_CONFIG_500KBITS();
    const twai_filter_config_t filter = TWAI_FILTER_CONFIG_ACCEPT_ALL();
    general.tx_queue_len = 1;
    general.rx_queue_len = 16;
    general.alerts_enabled = TWAI_ALERT_RX_DATA | TWAI_ALERT_TX_SUCCESS |
                             TWAI_ALERT_TX_FAILED | TWAI_ALERT_BUS_OFF |
                             TWAI_ALERT_BUS_ERROR | TWAI_ALERT_ERR_PASS |
                             TWAI_ALERT_RX_QUEUE_FULL | TWAI_ALERT_RX_FIFO_OVERRUN |
                             TWAI_ALERT_PERIPH_RESET;

    esp_err_t result = twai_driver_install(&general, &timing, &filter);
    if (result != ESP_OK) {
        return result;
    }
    result = twai_start();
    if (result != ESP_OK) {
        (void)twai_driver_uninstall();
    }
    return result;
}

bool h1_gateway_twai_h2_enqueue_motor_target(
    void *context,
    const h1_can_frame_t *frame
) {
    twai_message_t message = {0};
    (void)context;
    if (!h1_is_exact_motor_target(frame)) {
        return false;
    }
    message.identifier = frame->identifier;
    message.data_length_code = frame->dlc;
    message.extd = 0;
    message.rtr = 0;
    memcpy(message.data, frame->data, frame->dlc);
    return twai_transmit(&message, 0) == ESP_OK;
}

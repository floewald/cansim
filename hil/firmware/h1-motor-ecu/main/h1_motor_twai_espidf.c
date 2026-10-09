#include "h1_motor_twai_espidf.h"

#include <string.h>

#include "driver/twai.h"
#include "h1/motor_ecu.h"

static bool h1_is_fixed_output(const h1_can_frame_t *frame) {
    if (frame == NULL || frame->is_extended || frame->is_remote ||
        frame->identifier > 0x7FFU) {
        return false;
    }
    return (frame->identifier == H1_MOTOR_STATUS_ID && frame->dlc == 8U) ||
           (frame->identifier == H1_MOTOR_HEARTBEAT_ID && frame->dlc == 2U);
}

esp_err_t h1_motor_twai_start(int tx_gpio, int rx_gpio) {
    twai_general_config_t general =
        TWAI_GENERAL_CONFIG_DEFAULT(tx_gpio, rx_gpio, TWAI_MODE_NORMAL);
    const twai_timing_config_t timing = TWAI_TIMING_CONFIG_500KBITS();
    const twai_filter_config_t filter = TWAI_FILTER_CONFIG_ACCEPT_ALL();
    general.tx_queue_len = 2;
    general.rx_queue_len = 8;
    general.alerts_enabled = TWAI_ALERT_RX_DATA | TWAI_ALERT_TX_SUCCESS |
                             TWAI_ALERT_TX_FAILED | TWAI_ALERT_BUS_OFF |
                             TWAI_ALERT_BUS_ERROR | TWAI_ALERT_ERR_PASS |
                             TWAI_ALERT_TX_RETRIED | TWAI_ALERT_RX_QUEUE_FULL |
                             TWAI_ALERT_RX_FIFO_OVERRUN | TWAI_ALERT_PERIPH_RESET;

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

esp_err_t h1_motor_twai_wait_alerts(uint32_t *out_alerts, TickType_t wait) {
    return twai_read_alerts(out_alerts, wait);
}

esp_err_t h1_motor_twai_receive(h1_can_frame_t *out_frame) {
    twai_message_t message = {0};
    if (out_frame == NULL) {
        return ESP_ERR_INVALID_ARG;
    }
    const esp_err_t result = twai_receive(&message, 0);
    if (result != ESP_OK) {
        return result;
    }
    memset(out_frame, 0, sizeof(*out_frame));
    out_frame->identifier = message.identifier;
    out_frame->is_extended = message.extd != 0;
    out_frame->is_remote = message.rtr != 0;
    out_frame->dlc = message.data_length_code;
    memcpy(out_frame->data, message.data, sizeof(out_frame->data));
    return ESP_OK;
}

esp_err_t h1_motor_twai_publish_fixed_output(const h1_can_frame_t *frame) {
    twai_message_t message = {0};
    if (!h1_is_fixed_output(frame)) {
        return ESP_ERR_INVALID_ARG;
    }
    message.identifier = frame->identifier;
    message.data_length_code = frame->dlc;
    message.extd = 0;
    message.rtr = 0;
    memcpy(message.data, frame->data, frame->dlc);
    return twai_transmit(&message, 0);
}

#include "h0_twai_espidf.h"

#include <string.h>

#include "driver/twai.h"

esp_err_t h0_twai_install_and_start(int tx_gpio, int rx_gpio) {
    twai_general_config_t general =
        TWAI_GENERAL_CONFIG_DEFAULT(tx_gpio, rx_gpio, TWAI_MODE_NORMAL);
    general.tx_queue_len = 1;
    general.rx_queue_len = 8;
    general.alerts_enabled = H0_TWAI_ALERTS;

    const twai_timing_config_t timing = TWAI_TIMING_CONFIG_500KBITS();
    const twai_filter_config_t filter = TWAI_FILTER_CONFIG_ACCEPT_ALL();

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

esp_err_t h0_twai_send_single_shot(const h0_can_frame_t *frame) {
    if (frame == NULL || frame->is_extended || frame->is_remote ||
        frame->identifier > 0x7FFU ||
        frame->dlc > H0_CLASSIC_CAN_MAX_DATA_LENGTH) {
        return ESP_ERR_INVALID_ARG;
    }

    twai_message_t message = {0};
    message.identifier = frame->identifier;
    message.data_length_code = frame->dlc;
    message.extd = 0;
    message.rtr = 0;
    // Request a single-shot controller attempt. H0 has no application retry
    // loop; a controller TX_RETRIED alert fails the bench run.
    message.ss = 1;
    memcpy(message.data, frame->data, frame->dlc);

    return twai_transmit(&message, 0);
}

esp_err_t h0_twai_wait_alerts(uint32_t *out_alerts, TickType_t ticks_to_wait) {
    return twai_read_alerts(out_alerts, ticks_to_wait);
}

bool h0_twai_try_receive(h0_can_frame_t *out_frame) {
    if (out_frame == NULL) {
        return false;
    }

    twai_message_t message = {0};
    if (twai_receive(&message, 0) != ESP_OK) {
        return false;
    }

    memset(out_frame, 0, sizeof(*out_frame));
    out_frame->identifier = message.identifier;
    out_frame->is_extended = message.extd != 0;
    out_frame->is_remote = message.rtr != 0;
    out_frame->dlc = message.data_length_code;
    // A non-compliant DLC is still represented as raw unexpected traffic; only
    // the eight physically present legacy-driver bytes are copied.
    memcpy(out_frame->data, message.data, H0_CLASSIC_CAN_MAX_DATA_LENGTH);
    return true;
}

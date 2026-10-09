#include "h1_gateway_twai_espidf.h"

#include <string.h>

#include "driver/twai.h"
#include "esp_timer.h"

esp_err_t h1_gateway_twai_start_observation(int tx_gpio, int rx_gpio) {
    twai_general_config_t general =
        TWAI_GENERAL_CONFIG_DEFAULT(tx_gpio, rx_gpio, TWAI_MODE_NORMAL);
    const twai_timing_config_t timing = TWAI_TIMING_CONFIG_500KBITS();
    const twai_filter_config_t filter = TWAI_FILTER_CONFIG_ACCEPT_ALL();

    /* Zero queue slots makes accidental application enqueue impossible here. */
    general.tx_queue_len = 0;
    general.rx_queue_len = 16;
    general.alerts_enabled = TWAI_ALERT_RX_DATA | TWAI_ALERT_BUS_OFF |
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

esp_err_t h1_gateway_twai_wait_alerts(uint32_t *out_alerts, TickType_t wait) {
    return twai_read_alerts(out_alerts, wait);
}

bool h1_gateway_twai_try_receive(h1_gateway_twai_observation_t *out_observation) {
    twai_message_t message = {0};
    if (out_observation == NULL || twai_receive(&message, 0) != ESP_OK) {
        return false;
    }
    out_observation->software_receive_time_us = (uint64_t)esp_timer_get_time();
    memset(&out_observation->frame, 0, sizeof(out_observation->frame));
    out_observation->frame.identifier = message.identifier;
    out_observation->frame.is_extended = message.extd != 0;
    out_observation->frame.is_remote = message.rtr != 0;
    out_observation->frame.dlc = message.data_length_code;
    memcpy(
        out_observation->frame.data, message.data, sizeof(out_observation->frame.data)
    );
    return true;
}

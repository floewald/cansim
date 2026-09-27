#ifndef CANSIM_H0_TWAI_ESP_IDF_H
#define CANSIM_H0_TWAI_ESP_IDF_H

#include <stdbool.h>
#include <stdint.h>

#include "driver/twai.h"
#include "esp_err.h"
#include "freertos/FreeRTOS.h"

#include "h0/frame.h"

enum {
    H0_TWAI_ALERTS =
        TWAI_ALERT_TX_SUCCESS |
        TWAI_ALERT_TX_FAILED |
        TWAI_ALERT_RX_DATA |
        TWAI_ALERT_ABOVE_ERR_WARN |
        TWAI_ALERT_BUS_ERROR |
        TWAI_ALERT_ARB_LOST |
        TWAI_ALERT_RX_QUEUE_FULL |
        TWAI_ALERT_ERR_PASS |
        TWAI_ALERT_RX_FIFO_OVERRUN |
        TWAI_ALERT_TX_RETRIED |
        TWAI_ALERT_PERIPH_RESET |
        TWAI_ALERT_BUS_OFF,
};

esp_err_t h0_twai_install_and_start(int tx_gpio, int rx_gpio);
esp_err_t h0_twai_send_single_shot(const h0_can_frame_t *frame);
esp_err_t h0_twai_wait_alerts(uint32_t *out_alerts, TickType_t ticks_to_wait);
bool h0_twai_try_receive(h0_can_frame_t *out_frame);

#endif

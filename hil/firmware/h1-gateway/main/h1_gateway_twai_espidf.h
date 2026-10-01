#ifndef CANSIM_H1_GATEWAY_TWAI_ESP_IDF_H
#define CANSIM_H1_GATEWAY_TWAI_ESP_IDF_H

#include <stdbool.h>
#include <stdint.h>

#include "esp_err.h"
#include "freertos/FreeRTOS.h"
#include "h1/can_frame.h"

/*
 * This adapter intentionally has no transmit function. Normal mode lets the
 * gateway acknowledge the motor ECU's periodic frames, while application TX
 * remains disarmed until a later scoped-grant/atomic-enqueue implementation.
 */
typedef struct {
    h1_can_frame_t frame;
    uint64_t software_receive_time_us;
} h1_gateway_twai_observation_t;

esp_err_t h1_gateway_twai_start_observation(int tx_gpio, int rx_gpio);
esp_err_t h1_gateway_twai_wait_alerts(uint32_t *out_alerts, TickType_t wait);
bool h1_gateway_twai_try_receive(h1_gateway_twai_observation_t *out_observation);

#endif

#ifndef CANSIM_H1_MOTOR_TWAI_ESP_IDF_H
#define CANSIM_H1_MOTOR_TWAI_ESP_IDF_H

#include <stdbool.h>
#include <stdint.h>

#include "esp_err.h"
#include "freertos/FreeRTOS.h"
#include "h1/can_frame.h"

esp_err_t h1_motor_twai_start(int tx_gpio, int rx_gpio);
esp_err_t h1_motor_twai_wait_alerts(uint32_t *out_alerts, TickType_t wait);
/* Empty queue returns ESP_ERR_TIMEOUT; other driver errors remain visible. */
esp_err_t h1_motor_twai_receive(h1_can_frame_t *out_frame);

/* Only fixed motor status/heartbeat output identities are accepted here. */
esp_err_t h1_motor_twai_publish_fixed_output(const h1_can_frame_t *frame);

#endif

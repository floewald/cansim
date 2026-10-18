#ifndef CANSIM_H1_GATEWAY_TWAI_ESP_IDF_H
#define CANSIM_H1_GATEWAY_TWAI_ESP_IDF_H

#include <stdbool.h>
#include <stdint.h>

#include "esp_err.h"
#include "freertos/FreeRTOS.h"
#include "h1/can_frame.h"
#include "h1_gateway_diagnostics.h"

/* The default observation adapter has no transmit function. */
typedef struct {
    h1_can_frame_t frame;
    uint64_t software_receive_time_us;
} h1_gateway_twai_observation_t;

esp_err_t h1_gateway_twai_start_observation(int tx_gpio, int rx_gpio);
esp_err_t h1_gateway_twai_wait_alerts(uint32_t *out_alerts, TickType_t wait);
bool h1_gateway_twai_try_receive(h1_gateway_twai_observation_t *out_observation);

/*
 * H2's separately compiled, opt-in control adapter. Its caller must use the
 * portable scoped-grant runtime; this interface deliberately accepts the
 * runtime's exact fixed command frame rather than arbitrary CAN fields.
 */
esp_err_t h1_gateway_twai_start_h2_control(int tx_gpio, int rx_gpio);
esp_err_t h1_gateway_twai_start_v2_control(int tx_gpio, int rx_gpio);
esp_err_t h1_gateway_twai_start_v2_control_diagnosed(int tx_gpio, int rx_gpio,
    h1_gateway_diagnostics_t *diagnostics);
bool h1_gateway_twai_h2_enqueue_motor_target(
    void *context,
    const h1_can_frame_t *frame
);
/* Same fixed payload checks, but one controller attempt without automatic CAN
 * retransmission for the explicit v2 profile. Legacy H2 stays unchanged. */
bool h1_gateway_twai_v2_enqueue_motor_target(void *context, const h1_can_frame_t *frame);

#endif

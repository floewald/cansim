#include "h1_gateway_twai_espidf.h"

#include <string.h>

#include "driver/twai.h"
#include "h1/motor_ecu.h"

#if !defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE)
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
#endif

static esp_err_t start_control(int tx_gpio, int rx_gpio, bool v2, h1_gateway_diagnostics_t *diagnostics) {
    twai_general_config_t general =
        TWAI_GENERAL_CONFIG_DEFAULT(tx_gpio, rx_gpio, TWAI_MODE_NORMAL);
    const twai_timing_config_t timing = TWAI_TIMING_CONFIG_500KBITS();
    const twai_filter_config_t filter = TWAI_FILTER_CONFIG_ACCEPT_ALL();
    general.tx_queue_len = 1;
    if (v2) {
        /* Use only the hardware slot. In the pinned SDK, the software-queue
         * path can return INVALID_STATE after copying a frame during bus-off.
         * The v2 callback contract requires false = definitely not accepted. */
        general.tx_queue_len = 0;
    }
    general.rx_queue_len = 16;
    general.alerts_enabled = TWAI_ALERT_RX_DATA | TWAI_ALERT_TX_SUCCESS |
                             TWAI_ALERT_TX_FAILED | TWAI_ALERT_BUS_OFF |
                             TWAI_ALERT_BUS_ERROR | TWAI_ALERT_ERR_PASS |
                             TWAI_ALERT_RX_QUEUE_FULL | TWAI_ALERT_RX_FIFO_OVERRUN |
                             TWAI_ALERT_PERIPH_RESET;

    h1_gateway_diag_begin(diagnostics, H1_GATEWAY_START_CAN_INSTALL);
    esp_err_t result = h1_gateway_diag_end(diagnostics, twai_driver_install(&general, &timing, &filter));
    if (result != ESP_OK) {
        return result;
    }
    h1_gateway_diag_begin(diagnostics, H1_GATEWAY_START_CAN_START);
    result = h1_gateway_diag_end(diagnostics, twai_start());
    if (result != ESP_OK) {
        (void)twai_driver_uninstall();
    }
    return result;
}

esp_err_t h1_gateway_twai_start_h2_control(int tx_gpio, int rx_gpio) {
    return start_control(tx_gpio, rx_gpio, false, NULL);
}

esp_err_t h1_gateway_twai_start_v2_control(int tx_gpio, int rx_gpio) {
    return h1_gateway_twai_start_v2_control_diagnosed(tx_gpio, rx_gpio, NULL);
}

esp_err_t h1_gateway_twai_start_v2_control_diagnosed(int tx_gpio, int rx_gpio,
                                                 h1_gateway_diagnostics_t *diagnostics) {
    return start_control(tx_gpio, rx_gpio, true, diagnostics);
}

#if !defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE)
static bool enqueue_motor_target(const h1_can_frame_t *frame, bool single_shot) {
    twai_message_t message = {0};
    if (!h1_is_exact_motor_target(frame)) {
        return false;
    }
    message.identifier = frame->identifier;
    message.data_length_code = frame->dlc;
    message.extd = 0;
    message.rtr = 0;
    message.ss = single_shot;
    memcpy(message.data, frame->data, frame->dlc);
    return twai_transmit(&message, 0) == ESP_OK;
}
#endif

bool h1_gateway_twai_h2_enqueue_motor_target(void *context, const h1_can_frame_t *frame) {
    (void)context;
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE)
    (void)frame;
    return false; /* Bench-only diagnostic image: no application CAN TX. */
#else
    return enqueue_motor_target(frame, false);
#endif
}

bool h1_gateway_twai_v2_enqueue_motor_target(void *context, const h1_can_frame_t *frame) {
    (void)context;
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE)
    (void)frame;
    return false;
#else
    return enqueue_motor_target(frame, true);
#endif
}

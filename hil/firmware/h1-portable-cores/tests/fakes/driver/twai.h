#ifndef CANSIM_TEST_TWAI_H
#define CANSIM_TEST_TWAI_H
#include "esp_err.h"
#include "freertos/FreeRTOS.h"
#include <stdint.h>
enum {
    TWAI_ALERT_RX_DATA = 1U, TWAI_ALERT_TX_SUCCESS = 2U,
    TWAI_ALERT_TX_FAILED = 4U, TWAI_ALERT_BUS_OFF = 8U,
    TWAI_ALERT_BUS_ERROR = 16U, TWAI_ALERT_ERR_PASS = 32U,
    TWAI_ALERT_RX_QUEUE_FULL = 64U, TWAI_ALERT_RX_FIFO_OVERRUN = 128U,
    TWAI_ALERT_PERIPH_RESET = 256U, TWAI_MODE_NORMAL = 0
};
typedef struct { int tx_queue_len, rx_queue_len, tx_io, rx_io, mode; uint32_t alerts_enabled; } twai_general_config_t;
typedef struct { int unused; } twai_timing_config_t;
typedef struct { int unused; } twai_filter_config_t;
typedef struct {
    uint32_t identifier;
    uint8_t data_length_code, data[8];
    unsigned extd, rtr, ss;
} twai_message_t;
#define TWAI_GENERAL_CONFIG_DEFAULT(tx, rx, operating_mode) ((twai_general_config_t){.tx_io=(tx), .rx_io=(rx), .mode=(operating_mode)})
#define TWAI_TIMING_CONFIG_500KBITS() ((twai_timing_config_t){0})
#define TWAI_FILTER_CONFIG_ACCEPT_ALL() ((twai_filter_config_t){0})
esp_err_t twai_driver_install(const twai_general_config_t *, const twai_timing_config_t *, const twai_filter_config_t *);
esp_err_t twai_start(void);
esp_err_t twai_driver_uninstall(void);
esp_err_t twai_transmit(const twai_message_t *, TickType_t);
#endif

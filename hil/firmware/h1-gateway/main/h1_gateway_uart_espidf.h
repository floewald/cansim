#ifndef CANSIM_H1_GATEWAY_UART_ESP_IDF_H
#define CANSIM_H1_GATEWAY_UART_ESP_IDF_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#include "esp_err.h"
#include "freertos/FreeRTOS.h"
#include "h1/gateway_packet.h"
#include "h1_gateway_diagnostics.h"

/* UART0 is the binary Cansim protocol lane, not a console or debug stream. */
esp_err_t h1_gateway_uart_start_protocol(void);
esp_err_t h1_gateway_uart_start_protocol_diagnosed(h1_gateway_diagnostics_t *diagnostics);
bool h1_gateway_uart_try_read_byte(uint8_t *out_byte, TickType_t wait);
bool h1_gateway_uart_try_read_byte_diagnosed(uint8_t *out_byte, TickType_t wait,
    h1_gateway_diagnostics_t *diagnostics);
bool h1_gateway_uart_write_packet(const h1_gateway_packet_t *packet);
size_t h1_gateway_uart_write_bytes(const uint8_t *bytes,size_t length);
void h1_gateway_run_session_v2_rx(void);

#endif

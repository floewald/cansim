#include "h1_gateway_uart_espidf.h"
#include "h1_board_config.h"
#include "h1/fault_bench.h"

#include "driver/gpio.h"
#include "driver/uart.h"

enum {
    H1_GATEWAY_UART_BAUD_RATE = 115200,
    H1_GATEWAY_UART_RX_BUFFER_BYTES = 1024,
    /* ESP32 DevKit USB-UART bridges are wired to UART0 TX0/RX0. Explicitly
     * route the binary lane instead of relying on an ESP-IDF console default,
     * because the H2 profile intentionally disables that console. */
    H1_GATEWAY_UART0_TX_GPIO = GPIO_NUM_1,
    H1_GATEWAY_UART0_RX_GPIO = GPIO_NUM_3,
};

static h1_gateway_fault_bench_t fault_bench;

esp_err_t h1_gateway_uart_start_protocol(void) {
    return h1_gateway_uart_start_protocol_diagnosed(NULL);
}

esp_err_t h1_gateway_uart_start_protocol_diagnosed(h1_gateway_diagnostics_t *diagnostics) {
    h1_gateway_fault_bench_init(&fault_bench, H1_FAULT_BENCH_ENABLED);
    const uart_config_t config = {
        .baud_rate = H1_GATEWAY_UART_BAUD_RATE,
        .data_bits = UART_DATA_8_BITS,
        .parity = UART_PARITY_DISABLE,
        .stop_bits = UART_STOP_BITS_1,
        .flow_ctrl = UART_HW_FLOWCTRL_DISABLE,
        .source_clk = UART_SCLK_DEFAULT,
    };
    h1_gateway_diag_begin(diagnostics, H1_GATEWAY_START_UART_INSTALL);
    esp_err_t result = h1_gateway_diag_end(diagnostics, uart_driver_install(
        UART_NUM_0, H1_GATEWAY_UART_RX_BUFFER_BYTES, 0, 0, NULL, 0
    ));
    if (result != ESP_OK) {
        return result;
    }
    h1_gateway_diag_begin(diagnostics, H1_GATEWAY_START_UART_CONFIG);
    result = h1_gateway_diag_end(diagnostics, uart_param_config(UART_NUM_0, &config));
    if (result != ESP_OK) {
        (void)uart_driver_delete(UART_NUM_0);
        return result;
    }
    h1_gateway_diag_begin(diagnostics, H1_GATEWAY_START_UART_PINS);
    result = h1_gateway_diag_end(diagnostics, uart_set_pin(
        UART_NUM_0,
        H1_GATEWAY_UART0_TX_GPIO,
        H1_GATEWAY_UART0_RX_GPIO,
        UART_PIN_NO_CHANGE,
        UART_PIN_NO_CHANGE
    ));
    if (result != ESP_OK) {
        (void)uart_driver_delete(UART_NUM_0);
        return result;
    }
    h1_gateway_diag_begin(diagnostics, H1_GATEWAY_START_UART_FLUSH);
    return h1_gateway_diag_end(diagnostics, uart_flush_input(UART_NUM_0));
}

bool h1_gateway_uart_try_read_byte(uint8_t *out_byte, TickType_t wait) {
    return h1_gateway_uart_try_read_byte_diagnosed(out_byte, wait, NULL);
}
bool h1_gateway_uart_try_read_byte_diagnosed(uint8_t *out_byte, TickType_t wait,
                                           h1_gateway_diagnostics_t *diagnostics) {
    if (out_byte == NULL) return false;
    if (diagnostics != NULL) h1_gateway_diag_count(&diagnostics->read_calls);
    const int result = uart_read_bytes(UART_NUM_0, out_byte, 1U, wait);
    if (diagnostics != NULL) diagnostics->last_read_result = result;
    return result == 1;
}
size_t h1_gateway_uart_write_bytes(const uint8_t *bytes, size_t length) {
    if (bytes == NULL || length == 0U) {
        return 0U;
    }
    const int n = uart_write_bytes(UART_NUM_0, (const char *)bytes, length);
    return n > 0 && (size_t)n <= length ? (size_t)n : 0U;
}

bool h1_gateway_uart_write_packet(const h1_gateway_packet_t *packet) {
    uint8_t framed[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t framed_length = 0U;
    if (h1_gateway_packet_encode(packet, framed, sizeof(framed), &framed_length) !=
        H1_GATEWAY_PACKET_OK) {
        return false;
    }
    /* Only an explicitly built fault image can modify one serial envelope.
     * The runtime's CAN observation and sequence stay unchanged, so the host
     * must retain framing rejection and the subsequent stream gap honestly. */
    (void)h1_gateway_fault_bench_damage(&fault_bench, packet, framed, framed_length);
    const bool written = uart_write_bytes(UART_NUM_0, (const char *)framed, framed_length) ==
                         (int)framed_length;
    if (packet->type == H1_GATEWAY_PACKET_CAPABILITIES) {
        h1_gateway_fault_bench_capability_complete(&fault_bench, written);
    }
    return written;
}

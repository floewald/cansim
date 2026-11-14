#include <stdint.h>
#include "driver/uart.h"
#include "freertos/FreeRTOS.h"
#include "freertos/queue.h"
#include "freertos/task.h"

/* Volatile debugger-readable raw driver events; timestamps and wire gaps are
 * not supplied by this driver. Event queue loss is not detectable here. */
enum { RECORDS = 64, BYTES = 32, WINDOW_MS = 1000 };
typedef struct { unsigned type, reported, retained; uint8_t bytes[BYTES]; } record;
volatile struct {
    unsigned phase, stored, dropped_events, discarded_bytes, short_reads;
    int error, cleanup_error;
    record records[RECORDS];
} c5_lin_capture;

void c5_lin_monitor(void) {
    const uart_port_t port = UART_NUM_1;
    QueueHandle_t queue = NULL;
    const uart_config_t config = {.baud_rate = C5_LIN_BAUD, .data_bits = UART_DATA_8_BITS,
        .parity = UART_PARITY_DISABLE, .stop_bits = UART_STOP_BITS_1,
        .flow_ctrl = UART_HW_FLOWCTRL_DISABLE, .source_clk = UART_SCLK_DEFAULT};
    c5_lin_capture.phase = 1;
    esp_err_t e = uart_param_config(port, &config);
    if (e != ESP_OK) { c5_lin_capture.error = e; return; }
    /* NO_CHANGE means no TX/RTS/CTS routing; transceiver enable is external. */
    e = uart_set_pin(port, UART_PIN_NO_CHANGE, C5_LIN_RX_GPIO,
                     UART_PIN_NO_CHANGE, UART_PIN_NO_CHANGE);
    if (e != ESP_OK) { c5_lin_capture.error = e; return; }
    e = uart_driver_install(port, 1024, 0, 32, &queue, 0);
    if (e != ESP_OK) { c5_lin_capture.error = e; return; }
    c5_lin_capture.phase = 2;
    TickType_t start = xTaskGetTickCount();
    const TickType_t duration = pdMS_TO_TICKS(WINDOW_MS);
    for (;;) {
        TickType_t elapsed = (TickType_t)(xTaskGetTickCount() - start);
        if (elapsed >= duration) break;
        TickType_t left = duration - elapsed;
        uart_event_t event;
        if (xQueueReceive(queue, &event, left) != pdTRUE) break;
        unsigned index = c5_lin_capture.stored;
        if (index < RECORDS) {
            c5_lin_capture.records[index].type = (unsigned)event.type;
            c5_lin_capture.records[index].reported = event.size;
        } else ++c5_lin_capture.dropped_events;
        if (event.type == UART_DATA) {
            size_t remaining = event.size;
            while (remaining) {
                uint8_t buffer[BYTES];
                unsigned request = remaining > BYTES ? BYTES : (unsigned)remaining;
                int got = uart_read_bytes(port, buffer, request, 0);
                if (got <= 0) { ++c5_lin_capture.short_reads; break; }
                for (int i = 0; i < got; ++i) {
                    if (index < RECORDS && c5_lin_capture.records[index].retained < BYTES) {
                        unsigned pos = c5_lin_capture.records[index].retained++;
                        c5_lin_capture.records[index].bytes[pos] = buffer[i];
                    } else ++c5_lin_capture.discarded_bytes;
                }
                remaining -= (unsigned)got;
            }
        }
        if (index < RECORDS) ++c5_lin_capture.stored;
    }
    c5_lin_capture.phase = 3;
    c5_lin_capture.cleanup_error = uart_driver_delete(port);
    c5_lin_capture.phase = c5_lin_capture.cleanup_error == ESP_OK ? 4 : 5;
}

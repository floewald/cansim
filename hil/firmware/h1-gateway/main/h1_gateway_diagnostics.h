#ifndef CANSIM_GATEWAY_DIAGNOSTICS_H
#define CANSIM_GATEWAY_DIAGNOSTICS_H
#include "esp_err.h"
#include "h1_gateway_marker.h"
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

typedef enum {
    H1_GATEWAY_START_NONE = 0, H1_GATEWAY_START_RUNTIME,
    H1_GATEWAY_START_UART_INSTALL, H1_GATEWAY_START_UART_CONFIG,
    H1_GATEWAY_START_UART_PINS, H1_GATEWAY_START_UART_FLUSH,
    H1_GATEWAY_START_CAN_INSTALL, H1_GATEWAY_START_CAN_START,
    H1_GATEWAY_START_COMPLETE
} h1_gateway_start_stage_t;

/* Platform-owned, one serialized task, fixed-size diagnostic state only.
 * Volatile fields retain observable stores for a future halted debugger read;
 * they are NOT atomic, a concurrent snapshot, UART output or wire evidence.
 * Startup COMPLETE means initialization, never capture Ready or TX authority. */
typedef struct {
    volatile h1_gateway_start_stage_t startup_stage;
    volatile esp_err_t startup_result;
    volatile bool startup_pending, startup_complete;
    volatile uint32_t step_calls, read_calls, rx_bytes, prepared_requests, write_attempts;
    volatile int last_read_result, last_receive_result;
    volatile uint32_t last_write_requested, last_write_accepted;
    volatile bool write_pending;
} h1_gateway_diagnostics_t;

static inline void h1_gateway_diag_begin(h1_gateway_diagnostics_t *d, h1_gateway_start_stage_t stage) {
    if (d != NULL) {
        d->startup_stage = stage; d->startup_result = ESP_OK; d->startup_pending = true;
        h1_gateway_marker_emit((unsigned)stage + 1U);
    }
}
static inline esp_err_t h1_gateway_diag_end(h1_gateway_diagnostics_t *d, esp_err_t result) {
    if (d != NULL) {
        d->startup_result = result; d->startup_pending = false;
        if (result != ESP_OK) h1_gateway_marker_emit(H1_MARKER_START_FAILED);
    }
    return result;
}
static inline void h1_gateway_diag_count(volatile uint32_t *count) {
    if (*count != UINT32_MAX) ++*count; /* Saturation is bounded observation, not a fault. */
}
#endif

#ifndef CANSIM_GATEWAY_PROGRESS_H
#define CANSIM_GATEWAY_PROGRESS_H
#include "esp_err.h"
/* Separate runtime-marker profile only. EXIT means a call returned, not that
 * it succeeded. A missing exit narrows a region, never proves its root cause. */
enum {
    H1_PROGRESS_BOOT = 1, H1_PROGRESS_START_ENTER, H1_PROGRESS_START_EXIT,
    H1_PROGRESS_STEP_ENTER, H1_PROGRESS_ALERT_ENTER, H1_PROGRESS_ALERT_EXIT,
    H1_PROGRESS_UART_READ_ENTER, H1_PROGRESS_UART_READ_EXIT,
    H1_PROGRESS_UART_PARSE_ENTER, H1_PROGRESS_UART_PARSE_EXIT,
    H1_PROGRESS_UART_WRITE_ENTER, H1_PROGRESS_UART_WRITE_EXIT,
    H1_PROGRESS_CAN_READ_ENTER, H1_PROGRESS_CAN_READ_EXIT,
    H1_PROGRESS_CAN_OBSERVE_ENTER, H1_PROGRESS_CAN_OBSERVE_EXIT,
    H1_PROGRESS_DISPATCH_ENTER, H1_PROGRESS_DISPATCH_EXIT,
    H1_PROGRESS_STEP_EXIT, H1_PROGRESS_DELAY_ENTER, H1_PROGRESS_DELAY_EXIT,
    H1_PROGRESS_FAULT_RETURN, H1_PROGRESS_BUSY_RETURN, H1_PROGRESS_START_FAILED
};
#if defined(H1_EXPECT_SESSION_V2_RUNTIME_MARKER)
extern volatile esp_err_t h1_gateway_progress_error;
esp_err_t h1_gateway_progress_start(void);
void h1_gateway_progress_emit(unsigned code);
#else
static inline void h1_gateway_progress_emit(unsigned code) { (void)code; }
#endif
#endif

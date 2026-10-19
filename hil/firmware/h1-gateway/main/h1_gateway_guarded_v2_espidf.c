#include "h1_gateway_guarded_v2_espidf.h"
#include "h1_gateway_twai_espidf.h"
#include "h1_gateway_uart_espidf.h"
#include "h1_gateway_progress.h"
#include "driver/twai.h"
#include "esp_random.h"
#include "esp_timer.h"

static size_t write_bytes(void *context, const uint8_t *bytes, size_t n) {
    h1_gateway_diagnostics_t *d = context;
    if (d != NULL) {
        h1_gateway_diag_count(&d->write_attempts);
        d->last_write_requested = (uint32_t)n;
        d->last_write_accepted = 0U;
        d->write_pending = true;
        if (d->write_attempts == 1U) h1_gateway_marker_emit(H1_MARKER_WRITE_BEGIN);
    }
    h1_gateway_progress_emit(H1_PROGRESS_UART_WRITE_ENTER);
    const size_t accepted = h1_gateway_uart_write_bytes(bytes, n);
    h1_gateway_progress_emit(H1_PROGRESS_UART_WRITE_EXIT);
    if (d != NULL) {
        d->last_write_accepted = (uint32_t)accepted; d->write_pending = false;
        if (d->write_attempts == 1U)
            h1_gateway_marker_emit(accepted == n ? H1_MARKER_WRITE_ACCEPTED : H1_MARKER_WRITE_UNCERTAIN);
    }
    return accepted;
}

static void flush(h1_v2_guarded_runtime_t *r, h1_gateway_diagnostics_t *diagnostics) {
    /* At most four evidence packets plus the reserved session boundary. */
    for (unsigned i = 0; i < 6U; ++i) {
        if (h1_v2_guarded_write_next(r, write_bytes, diagnostics) != H1_V2_RX_WRITE_COMPLETE) break;
    }
}

static void fail_source(h1_v2_guarded_runtime_t *r) {
    /* Retain the outstanding controller identity; never infer retirement from
     * reset, silence or Disarm. The failed RX runtime preserves this prefix
     * in memory but closes ordinary evidence writes: Unknown here is not a
     * delivered receipt. A separate passive Failed report cannot retire it. */
    if (r->controller_live && !r->uncertain) {
        (void)h1_v2_guarded_complete(r, r->controller_tx_id, true, 0U,
                                     (uint64_t)esp_timer_get_time());
    }
    (void)h1_v2_guarded_source_failed(r);
}

static void check_alerts(h1_v2_guarded_runtime_t *r) {
    uint32_t alerts = 0U;
    h1_gateway_progress_emit(H1_PROGRESS_ALERT_ENTER);
    const esp_err_t result = h1_gateway_twai_wait_alerts(&alerts, 0);
    h1_gateway_progress_emit(H1_PROGRESS_ALERT_EXIT);
    if (result == ESP_ERR_TIMEOUT) return; /* No alert is ordinary idle. */
    const uint32_t unsafe = TWAI_ALERT_BUS_OFF | TWAI_ALERT_BUS_ERROR |
        TWAI_ALERT_ERR_PASS | TWAI_ALERT_RX_QUEUE_FULL |
        TWAI_ALERT_RX_FIFO_OVERRUN | TWAI_ALERT_PERIPH_RESET;
    const uint32_t terminals = alerts & (TWAI_ALERT_TX_SUCCESS | TWAI_ALERT_TX_FAILED);
    if (result != ESP_OK || (alerts & unsafe) != 0U ||
        terminals == (TWAI_ALERT_TX_SUCCESS | TWAI_ALERT_TX_FAILED)) {
        fail_source(r);
        return;
    }
    if (r->controller_live && terminals != 0U) {
        /* Single-shot failure does not tell us whether ACK, arbitration or
         * another controller cause failed. Keep that distinction honest. */
        (void)h1_v2_guarded_complete(r, r->controller_tx_id, false,
            terminals == TWAI_ALERT_TX_SUCCESS ? 0U : 4U,
            (uint64_t)esp_timer_get_time());
    }
}

bool h1_gateway_guarded_v2_start(h1_v2_guarded_runtime_t *r, int tx_gpio, int rx_gpio) {
    return h1_gateway_guarded_v2_start_diagnosed(r, tx_gpio, rx_gpio, NULL);
}

bool h1_gateway_guarded_v2_start_diagnosed(h1_v2_guarded_runtime_t *r, int tx_gpio, int rx_gpio,
                                        h1_gateway_diagnostics_t *diagnostics) {
    if (diagnostics != NULL) *diagnostics = (h1_gateway_diagnostics_t){0};
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
    /* A failed GPIO observer must not substitute for actual gateway startup.
     * This is called once per boot, never a host-request reset/replay path. */
    (void)h1_gateway_marker_start();
#endif
    h1_gateway_diag_begin(diagnostics, H1_GATEWAY_START_RUNTIME);
    const uint64_t boot = ((uint64_t)esp_random() << 32U) | esp_random();
    /* Preserve the first failed stage; never run a later initializer or recover
     * implicitly. Runtime rejection is local ESP_FAIL, not an invented SDK code. */
    const bool initialized = h1_v2_guarded_init(r, boot, 1U, 500000U);
    (void)h1_gateway_diag_end(diagnostics, initialized ? ESP_OK : ESP_FAIL);
    const bool started = initialized &&
        h1_gateway_uart_start_protocol_diagnosed(diagnostics) == ESP_OK &&
        h1_gateway_twai_start_v2_control_diagnosed(tx_gpio, rx_gpio, diagnostics) == ESP_OK;
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE)
    /* Only the explicitly guarded test build defines this component-wide
     * macro. Inject state before any UART admission, not an electrical fault
     * or a timer/host command that can race capture/authority creation. */
    if (started) fail_source(r);
#endif
    if (started && diagnostics != NULL) {
        diagnostics->startup_stage = H1_GATEWAY_START_COMPLETE;
        diagnostics->startup_complete = true;
        h1_gateway_marker_emit((unsigned)H1_GATEWAY_START_COMPLETE + 1U);
    }
    return started;
}

void h1_gateway_guarded_v2_step(h1_v2_guarded_runtime_t *r) {
    h1_gateway_guarded_v2_step_diagnosed(r, NULL);
}

void h1_gateway_guarded_v2_step_diagnosed(h1_v2_guarded_runtime_t *r,
                                       h1_gateway_diagnostics_t *diagnostics) {
    if (r == NULL) return;
    h1_gateway_progress_emit(H1_PROGRESS_STEP_ENTER);
    if (r->busy || r->rx.writing) {
        h1_gateway_progress_emit(H1_PROGRESS_BUSY_RETURN);
        h1_gateway_progress_emit(H1_PROGRESS_STEP_EXIT);
        return;
    }
    if (diagnostics != NULL) {
        h1_gateway_diag_count(&diagnostics->step_calls);
        if (diagnostics->step_calls == 1U) h1_gateway_marker_emit(H1_MARKER_FIRST_STEP);
    }
    /* Handle old terminal evidence before UART can stage new controller work.
     * Never carry a pre-enqueue alert snapshot across dispatch. */
    if (r->rx.state != H1_V2_FAILED) check_alerts(r);
    if (r->rx.state == H1_V2_FAILED && !r->diagnostic_enabled) {
        h1_gateway_progress_emit(H1_PROGRESS_FAULT_RETURN);
        h1_gateway_progress_emit(H1_PROGRESS_STEP_EXIT);
        return;
    }
    for (unsigned i = 0; i < 256U; ++i) {
        uint8_t byte;
        h1_gateway_progress_emit(H1_PROGRESS_UART_READ_ENTER);
        const bool read = h1_gateway_uart_try_read_byte_diagnosed(&byte, i == 0U ? pdMS_TO_TICKS(10) : 0, diagnostics);
        h1_gateway_progress_emit(H1_PROGRESS_UART_READ_EXIT);
        if (!read) break;
        if (diagnostics != NULL) {
            h1_gateway_diag_count(&diagnostics->rx_bytes);
            if (diagnostics->rx_bytes == 1U) h1_gateway_marker_emit(H1_MARKER_FIRST_RX);
        }
        h1_gateway_progress_emit(H1_PROGRESS_UART_PARSE_ENTER);
        const h1_v2_rx_receive_result_t result = h1_v2_guarded_receive_byte(r, byte, (uint64_t)esp_timer_get_time());
        h1_gateway_progress_emit(H1_PROGRESS_UART_PARSE_EXIT);
        if (diagnostics != NULL) {
            diagnostics->last_receive_result = result;
            if (result == H1_V2_RX_PREPARED) {
                h1_gateway_diag_count(&diagnostics->prepared_requests);
                if (diagnostics->prepared_requests == 1U) h1_gateway_marker_emit(H1_MARKER_FIRST_PREPARED);
            }
        }
    }
    flush(r, diagnostics);
    /* Failed is not recovery: service only the bounded read-only diagnostic
     * lane above, never CAN admission, old evidence drain or controller work. */
    if (r->rx.state == H1_V2_FAILED) {
        h1_gateway_progress_emit(H1_PROGRESS_FAULT_RETURN);
        h1_gateway_progress_emit(H1_PROGRESS_STEP_EXIT);
        return;
    }
    for (unsigned i = 0; i < 32U && r->rx.state != H1_V2_FAILED; ++i) {
        h1_gateway_twai_observation_t observation;
        h1_gateway_progress_emit(H1_PROGRESS_CAN_READ_ENTER);
        const bool read = h1_gateway_twai_try_receive(&observation);
        h1_gateway_progress_emit(H1_PROGRESS_CAN_READ_EXIT);
        if (!read) break;
        h1_gateway_progress_emit(H1_PROGRESS_CAN_OBSERVE_ENTER);
        (void)h1_v2_guarded_observe(r, &observation.frame, observation.software_receive_time_us);
        h1_gateway_progress_emit(H1_PROGRESS_CAN_OBSERVE_EXIT);
        /* Do not admit 32 observations into the four-slot outbox first. */
        flush(r, diagnostics);
    }
    if (r->rx.state == H1_V2_FAILED) {
        h1_gateway_progress_emit(H1_PROGRESS_FAULT_RETURN);
        h1_gateway_progress_emit(H1_PROGRESS_STEP_EXIT);
        return;
    }
    /* UART work may take time. Drain newly latched alerts too before enqueue,
     * and sample time only after that boundary for final expiry validation. */
    check_alerts(r);
    flush(r, diagnostics);
    h1_gateway_progress_emit(H1_PROGRESS_DISPATCH_ENTER);
    (void)h1_v2_guarded_dispatch(r, (uint64_t)esp_timer_get_time(),
        h1_gateway_twai_v2_enqueue_motor_target, NULL);
    h1_gateway_progress_emit(H1_PROGRESS_DISPATCH_EXIT);
    flush(r, diagnostics);
    h1_gateway_progress_emit(H1_PROGRESS_STEP_EXIT);
}

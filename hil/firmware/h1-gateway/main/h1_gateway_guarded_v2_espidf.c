#include "h1_gateway_guarded_v2_espidf.h"
#include "h1_gateway_twai_espidf.h"
#include "h1_gateway_uart_espidf.h"
#include "driver/twai.h"
#include "esp_random.h"
#include "esp_timer.h"

static size_t write_bytes(void *context, const uint8_t *bytes, size_t n) {
    (void)context;
    return h1_gateway_uart_write_bytes(bytes, n);
}

static void flush(h1_v2_guarded_runtime_t *r) {
    /* At most four evidence packets plus the reserved session boundary. */
    for (unsigned i = 0; i < 6U; ++i) {
        if (h1_v2_guarded_write_next(r, write_bytes, NULL) != H1_V2_RX_WRITE_COMPLETE) break;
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
    const esp_err_t result = h1_gateway_twai_wait_alerts(&alerts, 0);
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
    const uint64_t boot = ((uint64_t)esp_random() << 32U) | esp_random();
    const bool started = h1_v2_guarded_init(r, boot, 1U, 500000U) &&
        h1_gateway_uart_start_protocol() == ESP_OK &&
        h1_gateway_twai_start_v2_control(tx_gpio, rx_gpio) == ESP_OK;
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE)
    /* Only the explicitly guarded test build defines this component-wide
     * macro. Inject state before any UART admission, not an electrical fault
     * or a timer/host command that can race capture/authority creation. */
    if (started) fail_source(r);
#endif
    return started;
}

void h1_gateway_guarded_v2_step(h1_v2_guarded_runtime_t *r) {
    if (r == NULL || r->busy || r->rx.writing) return;
    /* Handle old terminal evidence before UART can stage new controller work.
     * Never carry a pre-enqueue alert snapshot across dispatch. */
    if (r->rx.state != H1_V2_FAILED) check_alerts(r);
    if (r->rx.state == H1_V2_FAILED && !r->diagnostic_enabled) return;
    for (unsigned i = 0; i < 256U; ++i) {
        uint8_t byte;
        if (!h1_gateway_uart_try_read_byte(&byte, i == 0U ? pdMS_TO_TICKS(10) : 0)) break;
        (void)h1_v2_guarded_receive_byte(r, byte, (uint64_t)esp_timer_get_time());
    }
    flush(r);
    /* Failed is not recovery: service only the bounded read-only diagnostic
     * lane above, never CAN admission, old evidence drain or controller work. */
    if (r->rx.state == H1_V2_FAILED) return;
    for (unsigned i = 0; i < 32U && r->rx.state != H1_V2_FAILED; ++i) {
        h1_gateway_twai_observation_t observation;
        if (!h1_gateway_twai_try_receive(&observation)) break;
        (void)h1_v2_guarded_observe(r, &observation.frame, observation.software_receive_time_us);
        /* Do not admit 32 observations into the four-slot outbox first. */
        flush(r);
    }
    if (r->rx.state == H1_V2_FAILED) return;
    /* UART work may take time. Drain newly latched alerts too before enqueue,
     * and sample time only after that boundary for final expiry validation. */
    check_alerts(r);
    flush(r);
    (void)h1_v2_guarded_dispatch(r, (uint64_t)esp_timer_get_time(),
        h1_gateway_twai_v2_enqueue_motor_target, NULL);
    flush(r);
}

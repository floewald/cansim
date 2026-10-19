/* Real ESP binding + real portable runtime; only external SDK I/O/time faked. */
#include "h1_gateway_guarded_v2_espidf.h"
#include "h1_gateway_twai_espidf.h"
#include "h1_gateway_uart_espidf.h"
#include "driver/twai.h"
#include "h1_gateway_progress.h"
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define CHECK(c) do { if (!(c)) { fprintf(stderr, "line %d: %s\n", __LINE__, #c); exit(1); } } while (0)
#if defined(H1_EXPECT_SESSION_V2_RUNTIME_MARKER)
static unsigned progress_last, progress_counts[32];
static bool interrupt_read;
static jmp_buf interrupted;
void h1_gateway_progress_emit(unsigned code) {
    CHECK(code > 0U && code < 32U);
    if (code == H1_PROGRESS_UART_READ_EXIT) CHECK(progress_last == H1_PROGRESS_UART_READ_ENTER);
    if (code == H1_PROGRESS_CAN_READ_EXIT) CHECK(progress_last == H1_PROGRESS_CAN_READ_ENTER);
    if (code == H1_PROGRESS_ALERT_EXIT) CHECK(progress_last == H1_PROGRESS_ALERT_ENTER);
    progress_last = code; ++progress_counts[code];
}
#define AT_PROGRESS(code) CHECK(progress_last == (code))
#else
#define AT_PROGRESS(code) ((void)0)
#endif
static uint8_t ingress[256], output[64][H1_GATEWAY_MAX_FRAMED_BYTES];
static size_t ingress_len, ingress_at, output_len[64], output_count, enqueues;
static uint32_t alerts;
static uint32_t after_uart_alerts;
static esp_err_t alert_result, enqueue_result;
static int64_t now, after_uart_time;
static bool short_write, zero_write;
static unsigned observations;
static h1_v2_guarded_runtime_t *reenter;
static twai_message_t sent;
int64_t esp_timer_get_time(void) { return ++now; }
uint32_t esp_random(void) { return 7U; }
esp_err_t h1_gateway_uart_start_protocol(void) { return ESP_OK; }
esp_err_t h1_gateway_uart_start_protocol_diagnosed(h1_gateway_diagnostics_t *d) {
    (void)d; return h1_gateway_uart_start_protocol();
}
bool h1_gateway_uart_try_read_byte(uint8_t *out, TickType_t wait) {
    AT_PROGRESS(H1_PROGRESS_UART_READ_ENTER);
#if defined(H1_EXPECT_SESSION_V2_RUNTIME_MARKER)
    /* An interrupted SDK call is an observed prefix, not a simulated watchdog
     * or proof that this call caused the historical hardware reset. */
    if (interrupt_read) longjmp(interrupted, 1);
#endif
    (void)wait;
    if (ingress_at == ingress_len) {
        if (after_uart_time != 0) { now = after_uart_time; after_uart_time = 0; }
        if (after_uart_alerts != 0U) { alerts = after_uart_alerts; after_uart_alerts = 0U; alert_result = ESP_OK; }
        return false;
    }
    *out = ingress[ingress_at++];
    return true;
}
bool h1_gateway_uart_try_read_byte_diagnosed(uint8_t *out, TickType_t wait, h1_gateway_diagnostics_t *d) {
    (void)d; return h1_gateway_uart_try_read_byte(out, wait);
}
size_t h1_gateway_uart_write_bytes(const uint8_t *bytes, size_t n) {
    AT_PROGRESS(H1_PROGRESS_UART_WRITE_ENTER);
    CHECK(output_count < 64U);
    memcpy(output[output_count], bytes, n);
    output_len[output_count++] = n;
    if (reenter != NULL) {
        CHECK(!h1_v2_guarded_source_failed(reenter));
        CHECK(h1_v2_guarded_receive_byte(reenter, 0U, (uint64_t)now) == H1_V2_RX_BUSY);
        CHECK(h1_v2_guarded_receive(reenter, &reenter->diagnostic_reply, (uint64_t)now) == H1_V2_RX_BUSY);
        CHECK(h1_v2_guarded_write_next(reenter, NULL, NULL) == H1_V2_RX_WRITE_BUSY);
        h1_gateway_guarded_v2_step(reenter); /* Same-owner callback cannot recurse into I/O. */
    }
    return zero_write ? 0U : short_write ? n - 1U : n;
}
esp_err_t h1_gateway_twai_wait_alerts(uint32_t *out, TickType_t wait) {
    AT_PROGRESS(H1_PROGRESS_ALERT_ENTER);
    (void)wait;
    *out = alerts;
    alerts = 0U;
    return alert_result;
}
bool h1_gateway_twai_try_receive(h1_gateway_twai_observation_t *out) {
    AT_PROGRESS(H1_PROGRESS_CAN_READ_ENTER);
    if (observations == 0U) return false;
    --observations;
    memset(out, 0, sizeof(*out));
    out->frame.identifier = 0x101U; out->frame.dlc = 8U;
    out->software_receive_time_us = (uint64_t)++now;
    return true;
}
esp_err_t twai_driver_install(const twai_general_config_t *g, const twai_timing_config_t *t, const twai_filter_config_t *f) {
    (void)t; (void)f; CHECK(g->tx_queue_len == 0); CHECK(g->tx_io == 21 && g->rx_io == 22); return ESP_OK;
}
esp_err_t twai_start(void) { return ESP_OK; }
esp_err_t twai_driver_uninstall(void) { return ESP_OK; }
esp_err_t twai_transmit(const twai_message_t *m, TickType_t wait) {
    CHECK(wait == 0U); sent = *m; ++enqueues;
    if (reenter != NULL) CHECK(!h1_v2_guarded_source_failed(reenter));
    return enqueue_result;
}
static h1_gateway_packet_v2_t packet_at(size_t index) {
    h1_gateway_v2_stream_t stream;
    h1_gateway_packet_v2_t packet = {0};
    h1_gateway_packet_result_t error;
    h1_gateway_v2_stream_init(&stream);
    for (size_t i = 0; i < output_len[index]; ++i) {
        h1_gateway_packet_stream_result_t code = h1_gateway_v2_stream_push(&stream, output[index][i], &packet, &error);
        CHECK(code == H1_GATEWAY_STREAM_NO_PACKET || code == H1_GATEWAY_STREAM_PACKET);
    }
    return packet;
}
static h1_v2_tx_result_t last_result(void) {
    h1_gateway_packet_v2_t p = packet_at(output_count - 1U);
    h1_v2_tx_result_t v;
    CHECK(h1_gateway_v2_tx_result_decode(&p, &v) == H1_V2_PAYLOAD_OK);
    return v;
}
static void offer(h1_gateway_packet_v2_t p) {
    CHECK(h1_gateway_v2_encode(&p, ingress, sizeof(ingress), &ingress_len) == H1_GATEWAY_PACKET_OK);
    ingress_at = 0U;
}
static void session(h1_v2_guarded_runtime_t *r, bool stop) {
    h1_v2_session_message_t m = {0};
    h1_gateway_packet_v2_t p;
    m.type = stop ? H1_GATEWAY_V2_STOP : H1_GATEWAY_V2_START;
    m.request_id = stop ? 100U : 99U;
    if (stop) m.body.identity = r->rx.identity;
    else { m.body.proposal.boot = r->rx.boot; memset(m.body.proposal.nonce, 0x11, 16U); }
    CHECK(h1_gateway_v2_payload_encode(&m, &p) == H1_V2_PAYLOAD_OK);
    offer(p); h1_gateway_guarded_v2_step(r);
}
static void tx(h1_v2_guarded_runtime_t *r, h1_v2_tx_operation_t operation) {
    h1_v2_tx_request_t q = {0};
    h1_gateway_packet_v2_t p;
    q.request_id = operation == H1_V2_TX_ARM ? 10U : operation == H1_V2_TX_MOVE_TO ? 11U : 12U;
    q.scope.identity = r->rx.identity; q.scope.configuration = r->rx.configuration;
    q.operation = operation; q.target_ticks = 725U;
    memcpy(q.grant_id, r->authority.grant_id, 16U);
    CHECK(h1_gateway_v2_tx_request_encode(&q, &p) == H1_V2_PAYLOAD_OK);
    offer(p); h1_gateway_guarded_v2_step(r);
}
static void cold_init(h1_v2_guarded_runtime_t *r) {
    ingress_at = ingress_len = output_count = enqueues = 0U;
    now = 100; alerts = 0; alert_result = ESP_ERR_TIMEOUT; enqueue_result = ESP_OK; short_write = zero_write = false;
    after_uart_alerts = 0U; after_uart_time = 0; observations = 0; reenter = NULL;
    CHECK(h1_gateway_guarded_v2_start(r, 21, 22));
}
static void init(h1_v2_guarded_runtime_t *r) {
    cold_init(r);
    session(r, false); CHECK(r->rx.state == H1_V2_CAPTURING && enqueues == 0U);
    tx(r, H1_V2_TX_ARM); CHECK(last_result().kind == H1_V2_TX_RESULT_GRANT && enqueues == 0U);
}
static void expect_passive_report(h1_v2_guarded_runtime_t *r, bool failed) {
    h1_v2_session_message_t request = {0}, report;
    h1_gateway_packet_v2_t p;
    const uint64_t boot = r->rx.boot, configuration = r->rx.configuration;
    const uint64_t epoch = r->rx.capture_epoch;
    const size_t before = output_count;
    request.type = H1_GATEWAY_V2_DISCOVER;
    request.request_id = 1U;
    CHECK(h1_gateway_v2_payload_encode(&request, &p) == H1_V2_PAYLOAD_OK);
    offer(p);
    h1_gateway_guarded_v2_step(r);

    /* A diagnostic answer must not recover a source or create control scope.
     * These checks run before the missing-response assertion, even while red. */
    CHECK(r->rx.state == (failed ? H1_V2_FAILED : H1_V2_IDLE));
    CHECK(r->rx.failure == (failed ? H1_V2_RX_FAILURE_SOURCE : H1_V2_RX_FAILURE_NONE));
    CHECK(r->rx.boot == boot && r->rx.configuration == configuration && r->rx.capture_epoch == epoch);
    CHECK(!r->authority.armed && !r->controller_live && !r->intent_pending && enqueues == 0U);
    if (output_count != before + 1U) {
        fprintf(stderr,
            "passive discovery regression: expected one %s report; got %zu; UART consumed %zu/%zu bytes\n",
            failed ? "Failed (fault must remain latched)" : "Idle", output_count - before,
            ingress_at, ingress_len);
        exit(1);
    }
    CHECK(ingress_at == ingress_len);
    p = packet_at(before);
    CHECK(h1_gateway_v2_payload_decode(&p, &report) == H1_V2_PAYLOAD_OK);
    CHECK(report.type == H1_GATEWAY_V2_DISCOVERY_REPORT && report.request_id == request.request_id);
    CHECK(report.body.report.state == (failed ? H1_V2_FAILED : H1_V2_IDLE));
    CHECK(report.body.report.boot == boot && report.body.report.configuration == configuration);
    CHECK(report.body.report.capture_epoch == epoch);
}
static void faulted_discovery_regression(void) {
    h1_v2_guarded_runtime_t r;
    cold_init(&r);
    expect_passive_report(&r, false);
    puts("near miss PASS: healthy Idle Discover replies without starting capture or granting control");

    cold_init(&r);
    /* This injects a possible failure mechanism, not the unobserved historical
     * HIL trigger. Run the actual alert-before-UART platform boundary. */
    alerts = TWAI_ALERT_BUS_ERROR;
    alert_result = ESP_OK;
    h1_gateway_guarded_v2_step(&r);
    CHECK(r.rx.state == H1_V2_FAILED && r.rx.failure == H1_V2_RX_FAILURE_SOURCE);
    CHECK(output_count == 0U && enqueues == 0U);
    alert_result = ESP_ERR_TIMEOUT;
    expect_passive_report(&r, true);
}
static void move(h1_v2_guarded_runtime_t *r) {
    tx(r, H1_V2_TX_MOVE_TO);
    CHECK(enqueues == 1U && r->controller_live);
    CHECK(sent.identifier == 0x100U && sent.data_length_code == 3U && sent.ss == 1U);
    CHECK(!sent.extd && !sent.rtr && sent.data[0] == 0xd5U && sent.data[1] == 2U && sent.data[2] == 1U);
    CHECK(last_result().kind == H1_V2_TX_RESULT_ACCEPTED);
}
static h1_gateway_packet_v2_t discover(uint32_t id) {
    h1_v2_session_message_t m = {0};
    h1_gateway_packet_v2_t p;
    m.type = H1_GATEWAY_V2_DISCOVER; m.request_id = id;
    CHECK(h1_gateway_v2_payload_encode(&m, &p) == H1_V2_PAYLOAD_OK);
    return p;
}
static void source_fault(h1_v2_guarded_runtime_t *r) {
    alerts = TWAI_ALERT_BUS_ERROR; alert_result = ESP_OK;
    h1_gateway_guarded_v2_step(r);
    CHECK(r->rx.state == H1_V2_FAILED && r->rx.failure == H1_V2_RX_FAILURE_SOURCE);
    alert_result = ESP_ERR_TIMEOUT;
}
static void diagnostic_guards(void) {
    h1_v2_guarded_runtime_t r;
    cold_init(&r); source_fault(&r);
    h1_gateway_packet_v2_t first = discover(7U), second = discover(8U);
    CHECK(h1_v2_guarded_receive(&r, &first, 0U) == H1_V2_RX_PREPARED);
    CHECK(h1_v2_guarded_receive(&r, &second, 0U) == H1_V2_RX_BUSY);
    reenter = &r;
    h1_gateway_guarded_v2_step(&r); reenter = NULL;
    h1_v2_session_message_t report;
    h1_gateway_packet_v2_t p = packet_at(0U);
    CHECK(h1_gateway_v2_payload_decode(&p, &report) == H1_V2_PAYLOAD_OK && report.request_id == 7U);
    CHECK(h1_v2_guarded_receive(&r, &second, 0U) == H1_V2_RX_PREPARED);
    short_write = true; h1_gateway_guarded_v2_step(&r);
    const size_t written = output_count;
    short_write = false;
    CHECK(h1_v2_guarded_source_failed(&r)); /* Cannot reopen the uncertain writer. */
    offer(first); h1_gateway_guarded_v2_step(&r);
    CHECK(output_count == written && ingress_at == 0U && r.diagnostic_pending);
    CHECK(r.rx.failure == H1_V2_RX_FAILURE_SOURCE && !r.diagnostic_enabled);

    cold_init(&r); source_fault(&r); zero_write = true;
    offer(first); h1_gateway_guarded_v2_step(&r);
    zero_write = false; CHECK(h1_v2_guarded_source_failed(&r));
    offer(second); h1_gateway_guarded_v2_step(&r);
    CHECK(output_count == 1U && ingress_at == 0U && !r.diagnostic_enabled);
    CHECK(r.rx.failure == H1_V2_RX_FAILURE_SOURCE);

    /* An ordinary partial write never qualifies as a Source-only diagnostic. */
    cold_init(&r); short_write = true; offer(first); h1_gateway_guarded_v2_step(&r);
    CHECK(r.rx.failure == H1_V2_RX_FAILURE_WRITE);
    short_write = false; CHECK(h1_v2_guarded_source_failed(&r));
    offer(second); h1_gateway_guarded_v2_step(&r);
    CHECK(output_count == 1U && ingress_at == 0U && !r.diagnostic_enabled);

    /* Other failure domains are not implicitly recoverable either. */
    const h1_v2_rx_failure_t failures[] = {H1_V2_RX_FAILURE_CAPACITY,
        H1_V2_RX_FAILURE_CLOCK, H1_V2_RX_FAILURE_SEQUENCE, H1_V2_RX_FAILURE_CONFIG};
    for (size_t i = 0; i < sizeof(failures)/sizeof(failures[0]); ++i) {
        cold_init(&r); r.rx.state = H1_V2_FAILED; r.rx.failure = failures[i];
        CHECK(h1_v2_guarded_source_failed(&r));
        offer(first); h1_gateway_guarded_v2_step(&r);
        CHECK(output_count == 0U && ingress_at == 0U && r.rx.failure == failures[i]);
    }

    /* Partial pre-fault requests cannot cross the failure boundary. */
    cold_init(&r); offer(first);
    const size_t length = ingress_len;
    CHECK(h1_v2_guarded_receive_byte(&r, ingress[0], 100U) == H1_V2_RX_WAITING);
    CHECK(h1_v2_guarded_source_failed(&r));
    ingress_at = 1U; h1_gateway_guarded_v2_step(&r);
    CHECK(ingress_at == length && output_count == 0U);
    expect_passive_report(&r, true);

    /* Malformed grammar/CRC, Start, Stop and Arm/Move/Disarm stay ineligible. */
    cold_init(&r); source_fault(&r);
    p = first; p.payload_length = 1U; p.payload[0] = 0;
    offer(p); h1_gateway_guarded_v2_step(&r);
    offer(first); ingress[ingress_len - 2U] ^= 0x40U; h1_gateway_guarded_v2_step(&r);
    session(&r, false);
    CHECK(output_count == 0U && enqueues == 0U && r.rx.capture_epoch == 0U);
    expect_passive_report(&r, true);
    /* Use a valid positive-epoch scope for blocked Stop/TX grammar; Idle has
     * no usable identity and must not make setup fail before the guard. */
    init(&r); source_fault(&r);
    const size_t before_controls = output_count;
    session(&r, true);
    for (unsigned operation = H1_V2_TX_ARM; operation <= H1_V2_TX_DISARM; ++operation) {
        h1_v2_tx_request_t q = {0};
        q.request_id = 20U + operation;
        q.scope.identity = r.rx.identity; q.scope.configuration = r.rx.configuration;
        q.operation = (h1_v2_tx_operation_t)operation;
        if (q.operation != H1_V2_TX_ARM) memset(q.grant_id, 0x11, 16U);
        q.target_ticks = 725U;
        CHECK(h1_gateway_v2_tx_request_encode(&q, &p) == H1_V2_PAYLOAD_OK);
        offer(p); h1_gateway_guarded_v2_step(&r);
    }
    CHECK(output_count == before_controls && enqueues == 0U && !r.authority.armed);
    cold_init(&r); source_fault(&r); expect_passive_report(&r, true);
}
static void retained_fault_state(void) {
    h1_v2_guarded_runtime_t r;
    /* Preserve unresolved Stop, controller identity and undelivered Unknown. */
    init(&r); move(&r); session(&r, true); source_fault(&r);
    CHECK(r.uncertain && r.controller_live && r.stop_pending && r.rx.count == 1U);
    const h1_v2_rx_runtime_t frozen = r.rx;
    const h1_v2_tx_request_t accepted = r.accepted;
    const h1_v2_session_message_t pending_stop = r.pending_stop;
    const uint64_t controller_id = r.controller_tx_id;
    const size_t before = output_count;
    reenter = &r; offer(discover(1U)); h1_gateway_guarded_v2_step(&r); reenter = NULL;
    CHECK(output_count == before + 1U && packet_at(before).type == H1_GATEWAY_V2_DISCOVERY_REPORT);
    CHECK(memcmp(&frozen, &r.rx, sizeof(frozen)) == 0);
    CHECK(memcmp(&accepted, &r.accepted, sizeof(accepted)) == 0);
    CHECK(memcmp(&pending_stop, &r.pending_stop, sizeof(pending_stop)) == 0);
    CHECK(r.uncertain && r.controller_live && r.stop_pending && !r.authority.armed);
    CHECK(r.controller_tx_id == controller_id && enqueues == 1U);
    CHECK(!h1_v2_guarded_complete(&r, controller_id, false, 0U, 1000U));
    CHECK(!h1_v2_guarded_dispatch(&r, 1000U, h1_gateway_twai_v2_enqueue_motor_target, NULL));

    /* A prepared but unsent Ready remains frozen; diagnostics cannot activate it. */
    cold_init(&r);
    h1_v2_session_message_t start = {0}; h1_gateway_packet_v2_t p;
    start.type = H1_GATEWAY_V2_START; start.request_id = 99U;
    start.body.proposal.boot = r.rx.boot; memset(start.body.proposal.nonce, 0x11, 16U);
    CHECK(h1_gateway_v2_payload_encode(&start, &p) == H1_V2_PAYLOAD_OK);
    CHECK(h1_v2_guarded_receive(&r, &p, 100U) == H1_V2_RX_PREPARED);
    CHECK(h1_v2_guarded_source_failed(&r));
    const h1_v2_rx_runtime_t pending_ready = r.rx;
    offer(discover(1U)); h1_gateway_guarded_v2_step(&r);
    CHECK(output_count == 1U && memcmp(&pending_ready, &r.rx, sizeof(pending_ready)) == 0);
    CHECK(!r.rx.have_ready && r.rx.reply_pending && !r.authority.armed && enqueues == 0U);
}
static void emit_packet(const char *name, size_t index) {
    printf("%s ", name);
    for (size_t i = 0; i < output_len[index]; ++i) printf("%02x", output[index][i]);
    putchar('\n');
}
static void diagnostic_vectors(void) {
    h1_v2_guarded_runtime_t r;
    puts("# cansim-guarded-discovery-diagnostic-v2 synthetic actual ESP-step output");
    cold_init(&r); expect_passive_report(&r, false); emit_packet("idle", 0U);
    source_fault(&r); expect_passive_report(&r, true); emit_packet("failed", 1U);
}
static void source_fault_profile(void) {
    h1_v2_guarded_runtime_t r;
    cold_init(&r);
    /* The test image must fail before the first UART request, not after Start
     * or a timer that a fast host could race. Real external I/O alone is faked. */
    CHECK(r.rx.state == H1_V2_FAILED && r.rx.failure == H1_V2_RX_FAILURE_SOURCE);
    CHECK(r.rx.capture_epoch == 0U && r.rx.next_sequence == 0U && output_count == 0U);
    expect_passive_report(&r, true);
    session(&r, false);
    CHECK(r.rx.capture_epoch == 0U && r.rx.next_sequence == 0U && output_count == 1U);
    expect_passive_report(&r, true);
    CHECK(!r.authority.armed && !r.controller_live && enqueues == 0U);
    h1_can_frame_t f = {0};
    f.identifier = 0x100U; f.dlc = 3U; f.data[0] = 0xd5U; f.data[1] = 2U; f.data[2] = 1U;
    CHECK(!h1_gateway_twai_v2_enqueue_motor_target(NULL, &f));
    CHECK(!h1_gateway_twai_h2_enqueue_motor_target(NULL, &f));
    CHECK(enqueues == 0U);
}
static void lifecycle(void) {
    h1_v2_guarded_runtime_t r;
    init(&r);
    /* This old success is consumed before target enqueue, not reused for it. */
    alerts = TWAI_ALERT_TX_SUCCESS; alert_result = ESP_OK;
    move(&r); CHECK(r.controller_live);
    session(&r, true); CHECK(r.stop_pending && r.controller_live);
    h1_gateway_guarded_v2_step(&r); CHECK(r.stop_pending && r.controller_live);
    alerts = TWAI_ALERT_TX_SUCCESS;
    h1_gateway_guarded_v2_step(&r);
    CHECK(!r.controller_live && r.rx.state == H1_V2_STOPPED);
    h1_gateway_packet_v2_t p = packet_at(output_count - 1U);
    h1_v2_session_message_t m;
    CHECK(h1_gateway_v2_payload_decode(&p, &m) == H1_V2_PAYLOAD_OK);
    CHECK(m.type == H1_GATEWAY_V2_STOPPED && m.body.stopped.disposition == H1_V2_TX_TERMINAL);
    CHECK(m.body.stopped.tx_id == 1U && m.body.stopped.terminal_outcome == 0U);
    init(&r); reenter = &r; move(&r); reenter = NULL;
    alerts = TWAI_ALERT_TX_FAILED; alert_result = ESP_OK;
    h1_gateway_guarded_v2_step(&r);
    CHECK(!r.controller_live && last_result().body.terminal.outcome == 4U);
    tx(&r, H1_V2_TX_DISARM); CHECK(last_result().kind == H1_V2_TX_RESULT_DISARMED);
}
static void faults(void) {
    const uint32_t bad[] = { TWAI_ALERT_TX_SUCCESS | TWAI_ALERT_TX_FAILED,
        TWAI_ALERT_TX_SUCCESS | TWAI_ALERT_BUS_OFF, TWAI_ALERT_PERIPH_RESET,
        TWAI_ALERT_RX_QUEUE_FULL, TWAI_ALERT_BUS_ERROR, TWAI_ALERT_ERR_PASS,
        TWAI_ALERT_RX_FIFO_OVERRUN };
    h1_v2_guarded_runtime_t r;
    for (size_t i = 0; i < sizeof(bad)/sizeof(bad[0]); ++i) {
        init(&r); move(&r); alerts = bad[i]; alert_result = ESP_OK;
        size_t before = output_count;
        h1_gateway_guarded_v2_step(&r);
        CHECK(r.rx.state == H1_V2_FAILED && r.uncertain && r.controller_live && !r.authority.armed);
        CHECK(r.rx.count == 1U && output_count == before); /* Unknown retained, not falsely claimed delivered. */
        alerts = TWAI_ALERT_TX_SUCCESS; h1_gateway_guarded_v2_step(&r);
        CHECK(r.controller_live && enqueues == 1U && r.rx.state == H1_V2_FAILED);
    }
    init(&r); alert_result = ESP_FAIL;
    tx(&r, H1_V2_TX_MOVE_TO);
    CHECK(enqueues == 0U && r.rx.state == H1_V2_FAILED && !r.authority.armed);
    init(&r); move(&r); alert_result = ESP_FAIL;
    h1_gateway_guarded_v2_step(&r); CHECK(r.controller_live && r.uncertain && !r.authority.armed);
    init(&r); enqueue_result = ESP_FAIL; tx(&r, H1_V2_TX_MOVE_TO);
    CHECK(enqueues == 1U && !r.controller_live && last_result().kind == H1_V2_TX_RESULT_REJECTED);
    h1_gateway_guarded_v2_step(&r); CHECK(enqueues == 1U);
    init(&r); now = (int64_t)r.authority.expires_at_us;
    tx(&r, H1_V2_TX_MOVE_TO); CHECK(enqueues == 0U && last_result().kind == H1_V2_TX_RESULT_REJECTED);
    /* A valid received intent expires only after UART intake; the final
     * dispatch-time check, not the earlier request check, must refuse it. */
    init(&r); after_uart_time = (int64_t)r.authority.expires_at_us;
    tx(&r, H1_V2_TX_MOVE_TO); CHECK(enqueues == 0U && last_result().kind == H1_V2_TX_RESULT_REJECTED);
    init(&r); after_uart_alerts = TWAI_ALERT_BUS_OFF;
    tx(&r, H1_V2_TX_MOVE_TO);
    CHECK(enqueues == 0U && r.intent_pending && !r.authority.armed && r.rx.state == H1_V2_FAILED);
    init(&r); short_write = true; tx(&r, H1_V2_TX_DISARM);
    CHECK(r.rx.state == H1_V2_FAILED && !r.authority.armed && enqueues == 0U);
    init(&r); observations = 32U;
    size_t before = output_count;
    h1_gateway_guarded_v2_step(&r);
    CHECK(output_count == before + 32U && r.rx.state == H1_V2_CAPTURING);
    for (size_t i = before; i < output_count; ++i) CHECK(packet_at(i).type == H1_GATEWAY_V2_EVIDENCE);
}
static void enqueue_guards(void) {
    h1_can_frame_t f = {0};
    f.identifier = 0x100U; f.dlc = 3; f.data[0] = 1; f.data[2] = 1;
    enqueues = 0U; enqueue_result = ESP_OK;
    CHECK(h1_gateway_twai_h2_enqueue_motor_target(NULL, &f) && sent.ss == 0U);
    CHECK(h1_gateway_twai_v2_enqueue_motor_target(NULL, &f) && sent.ss == 1U);
    f.is_extended = true; CHECK(!h1_gateway_twai_v2_enqueue_motor_target(NULL, &f)); f.is_extended = false;
    f.is_remote = true; CHECK(!h1_gateway_twai_v2_enqueue_motor_target(NULL, &f)); f.is_remote = false;
    f.data[2] = 0; CHECK(!h1_gateway_twai_v2_enqueue_motor_target(NULL, &f)); f.data[2] = 1;
    f.data[0] = 0xff; f.data[1] = 0xff; CHECK(!h1_gateway_twai_v2_enqueue_motor_target(NULL, &f));
    CHECK(enqueues == 2U);
}
int main(int argc, char **argv) {
    if (argc == 2 && strcmp(argv[1], "--source-fault-profile") == 0) {
        source_fault_profile(); return 0;
    }
    if (argc == 2 && strcmp(argv[1], "--failed-discovery-regression") == 0) {
        faulted_discovery_regression();
        diagnostic_guards(); retained_fault_state();
        return 0;
    }
    if (argc == 2 && strcmp(argv[1], "--diagnostic-vectors") == 0) {
        diagnostic_vectors(); return 0;
    }
    CHECK(argc == 1);
    lifecycle(); faults(); enqueue_guards();
#if defined(H1_EXPECT_SESSION_V2_RUNTIME_MARKER)
    CHECK(progress_counts[H1_PROGRESS_UART_WRITE_ENTER] > 0U);
    CHECK(progress_counts[H1_PROGRESS_UART_WRITE_ENTER] == progress_counts[H1_PROGRESS_UART_WRITE_EXIT]);
    CHECK(progress_counts[H1_PROGRESS_UART_PARSE_ENTER] == progress_counts[H1_PROGRESS_UART_PARSE_EXIT]);
    CHECK(progress_counts[H1_PROGRESS_DISPATCH_ENTER] == progress_counts[H1_PROGRESS_DISPATCH_EXIT]);
    CHECK(progress_counts[H1_PROGRESS_CAN_OBSERVE_ENTER] > 0U);
    CHECK(progress_counts[H1_PROGRESS_CAN_OBSERVE_ENTER] == progress_counts[H1_PROGRESS_CAN_OBSERVE_EXIT]);
    h1_v2_guarded_runtime_t r;
    CHECK(h1_gateway_guarded_v2_start(&r, 21, 22));
    alert_result = ESP_ERR_TIMEOUT; alerts = 0U; ingress_len = ingress_at = 0U;
    interrupt_read = true;
    unsigned previous_exits = progress_counts[H1_PROGRESS_UART_READ_EXIT];
    if (setjmp(interrupted) == 0) {
        h1_gateway_guarded_v2_step(&r); CHECK(false);
    }
    CHECK(progress_last == H1_PROGRESS_UART_READ_ENTER);
    CHECK(progress_counts[H1_PROGRESS_UART_READ_EXIT] == previous_exits);
    interrupt_read = false;
    /* A known latched fault and busy refusal still report a completed step,
     * rather than presenting ordinary early return as a hung operation. */
    CHECK(h1_gateway_guarded_v2_start(&r, 21, 22));
    r.busy = true; h1_gateway_guarded_v2_step(&r);
    CHECK(progress_last == H1_PROGRESS_STEP_EXIT && progress_counts[H1_PROGRESS_BUSY_RETURN] > 0U);
    r.busy = false; CHECK(h1_v2_guarded_source_failed(&r));
    h1_gateway_guarded_v2_step(&r);
    CHECK(progress_last == H1_PROGRESS_STEP_EXIT && progress_counts[H1_PROGRESS_FAULT_RETURN] > 0U);
#endif
    puts("guarded v2 platform contracts PASS");
    return 0;
}

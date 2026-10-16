/* Real ESP binding + real portable runtime; only external SDK I/O/time faked. */
#include "h1_gateway_guarded_v2_espidf.h"
#include "h1_gateway_twai_espidf.h"
#include "h1_gateway_uart_espidf.h"
#include "driver/twai.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define CHECK(c) do { if (!(c)) { fprintf(stderr, "line %d: %s\n", __LINE__, #c); exit(1); } } while (0)
static uint8_t ingress[256], output[64][H1_GATEWAY_MAX_FRAMED_BYTES];
static size_t ingress_len, ingress_at, output_len[64], output_count, enqueues;
static uint32_t alerts;
static uint32_t after_uart_alerts;
static esp_err_t alert_result, enqueue_result;
static int64_t now, after_uart_time;
static bool short_write;
static unsigned observations;
static h1_v2_guarded_runtime_t *reenter;
static twai_message_t sent;
int64_t esp_timer_get_time(void) { return ++now; }
uint32_t esp_random(void) { return 7U; }
esp_err_t h1_gateway_uart_start_protocol(void) { return ESP_OK; }
bool h1_gateway_uart_try_read_byte(uint8_t *out, TickType_t wait) {
    (void)wait;
    if (ingress_at == ingress_len) {
        if (after_uart_time != 0) { now = after_uart_time; after_uart_time = 0; }
        if (after_uart_alerts != 0U) { alerts = after_uart_alerts; after_uart_alerts = 0U; alert_result = ESP_OK; }
        return false;
    }
    *out = ingress[ingress_at++];
    return true;
}
size_t h1_gateway_uart_write_bytes(const uint8_t *bytes, size_t n) {
    CHECK(output_count < 64U);
    memcpy(output[output_count], bytes, n);
    output_len[output_count++] = n;
    if (reenter != NULL) CHECK(!h1_v2_guarded_source_failed(reenter));
    return short_write ? n - 1U : n;
}
esp_err_t h1_gateway_twai_wait_alerts(uint32_t *out, TickType_t wait) {
    (void)wait;
    *out = alerts;
    alerts = 0U;
    return alert_result;
}
bool h1_gateway_twai_try_receive(h1_gateway_twai_observation_t *out) {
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
static void init(h1_v2_guarded_runtime_t *r) {
    ingress_at = ingress_len = output_count = enqueues = 0U;
    now = 100; alerts = 0; alert_result = ESP_ERR_TIMEOUT; enqueue_result = ESP_OK; short_write = false;
    after_uart_alerts = 0U; after_uart_time = 0; observations = 0; reenter = NULL;
    CHECK(h1_gateway_guarded_v2_start(r, 21, 22));
    session(r, false); CHECK(r->rx.state == H1_V2_CAPTURING && enqueues == 0U);
    tx(r, H1_V2_TX_ARM); CHECK(last_result().kind == H1_V2_TX_RESULT_GRANT && enqueues == 0U);
}
static void move(h1_v2_guarded_runtime_t *r) {
    tx(r, H1_V2_TX_MOVE_TO);
    CHECK(enqueues == 1U && r->controller_live);
    CHECK(sent.identifier == 0x100U && sent.data_length_code == 3U && sent.ss == 1U);
    CHECK(!sent.extd && !sent.rtr && sent.data[0] == 0xd5U && sent.data[1] == 2U && sent.data[2] == 1U);
    CHECK(last_result().kind == H1_V2_TX_RESULT_ACCEPTED);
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
int main(void) { lifecycle(); faults(); enqueue_guards(); puts("guarded v2 platform contracts PASS"); return 0; }

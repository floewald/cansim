/* Real guarded platform + UART/TWAI adapters + portable codec/runtime.
 * Only SDK calls/time are faked, unlike the older whole-UART stub target. */
#include "h1_gateway_guarded_v2_espidf.h"
#include "h1_gateway_uart_espidf.h"
#include "h1_gateway_twai_espidf.h"
#include "driver/uart.h"
#include "driver/twai.h"
#include <stdlib.h>
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
#include "driver/gpio.h"
static unsigned marker_level, short_pulses, last_marker, marker_frames;
static bool marker_end;
static esp_err_t marker_config_result;
esp_err_t gpio_config(const gpio_config_t *c) {
    if (c->pin_bit_mask != (UINT64_C(1) << 25)) abort();
    return marker_config_result;
}
esp_err_t gpio_set_level(int pin, uint32_t value) {
    if (pin != 25 || value > 1U) abort();
    marker_level = value; return ESP_OK;
}
void esp_rom_delay_us(uint32_t us) {
    if (marker_level == 1U && us == 500U) { short_pulses = 0U; marker_end = false; }
    if (marker_level == 1U && us == 50U) ++short_pulses;
    if (marker_level == 1U && us == 250U) marker_end = true;
    if (marker_level == 0U && us == 500U && marker_end) {
        last_marker = short_pulses; ++marker_frames; marker_end = false;
    }
}
#endif
#include <stdio.h>
#include <string.h>
#define CHECK(c) do { if (!(c)) { fprintf(stderr, "line %d: %s\n", __LINE__, #c); exit(1); } } while (0)
static h1_gateway_diagnostics_t diag;
static h1_gateway_start_stage_t failure;
static unsigned calls[H1_GATEWAY_START_COMPLETE + 1], deletes, uninstalls;
static uint8_t input[256], output[256];
static size_t input_count, input_at, output_count;
static int write_limit;
static int idle_read_result;
static bool inspect_trace;
static int64_t now;
static esp_err_t result(h1_gateway_start_stage_t stage) {
    if (inspect_trace) {
        CHECK(diag.startup_pending && !diag.startup_complete);
        CHECK(diag.startup_stage == stage);
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
        if (marker_config_result == ESP_OK) CHECK(last_marker == (unsigned)stage + 1U);
#endif
    }
    ++calls[stage];
    /* Distinct error proves fidelity instead of mapping every SDK error to -1. */
    return stage == failure ? 0x1234 : ESP_OK;
}
esp_err_t uart_driver_install(int port, int rx, int tx, int count, void *queue, int flags) {
    CHECK(port == 0 && rx == 1024 && tx == 0 && count == 0 && queue == NULL && flags == 0);
    return result(H1_GATEWAY_START_UART_INSTALL);
}
esp_err_t uart_driver_delete(int port) { CHECK(port == 0); ++deletes; return ESP_OK; }
esp_err_t uart_param_config(int port, const uart_config_t *c) {
    CHECK(port == 0 && c->baud_rate == 115200 && c->data_bits == UART_DATA_8_BITS);
    CHECK(c->parity == UART_PARITY_DISABLE && c->stop_bits == UART_STOP_BITS_1);
    CHECK(c->flow_ctrl == UART_HW_FLOWCTRL_DISABLE);
    return result(H1_GATEWAY_START_UART_CONFIG);
}
esp_err_t uart_set_pin(int port, int tx, int rx, int rts, int cts) {
    CHECK(port == 0 && tx == 1 && rx == 3 && rts == -1 && cts == -1);
    return result(H1_GATEWAY_START_UART_PINS);
}
esp_err_t uart_flush_input(int port) { CHECK(port == 0); return result(H1_GATEWAY_START_UART_FLUSH); }
int uart_read_bytes(int port, void *p, uint32_t n, TickType_t wait) {
    CHECK(port == 0 && n == 1U); (void)wait;
    if (input_at == input_count) return idle_read_result;
    *(uint8_t *)p = input[input_at++]; return 1;
}
int uart_write_bytes(int port, const void *p, size_t n) {
    CHECK(port == 0 && n <= sizeof(output));
    CHECK(diag.write_pending && diag.last_write_requested == n);
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
    if (marker_config_result == ESP_OK && diag.write_attempts == 1U) CHECK(last_marker == H1_MARKER_WRITE_BEGIN);
#endif
    memcpy(output, p, n); output_count = n;
    return write_limit < 0 ? (int)n : write_limit;
}
esp_err_t twai_driver_install(const twai_general_config_t *g, const twai_timing_config_t *t, const twai_filter_config_t *f) {
    CHECK(g->tx_io == 21 && g->rx_io == 22 && g->tx_queue_len == 0 && g->rx_queue_len == 16);
    (void)t; (void)f; return result(H1_GATEWAY_START_CAN_INSTALL);
}
esp_err_t twai_start(void) { return result(H1_GATEWAY_START_CAN_START); }
esp_err_t twai_driver_uninstall(void) { ++uninstalls; return ESP_OK; }
esp_err_t h1_gateway_twai_wait_alerts(uint32_t *a, TickType_t wait) { (void)a; (void)wait; return ESP_ERR_TIMEOUT; }
bool h1_gateway_twai_try_receive(h1_gateway_twai_observation_t *o) { (void)o; return false; }
int64_t esp_timer_get_time(void) { return ++now; }
uint32_t esp_random(void) { return 7U; }
static void reset(void) {
    memset(&diag, 0, sizeof(diag)); memset(calls, 0, sizeof(calls));
    deletes = uninstalls = 0; input_count = input_at = output_count = 0;
    failure = H1_GATEWAY_START_NONE; write_limit = -1; idle_read_result = 0;
    now = 0; inspect_trace = true;
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
    marker_frames = 0; last_marker = 0;
    marker_config_result = ESP_OK;
#endif
}
static void discover(bool malformed) {
    h1_v2_session_message_t q = {0}; h1_gateway_packet_v2_t p;
    q.type = H1_GATEWAY_V2_DISCOVER; q.request_id = 1U;
    CHECK(h1_gateway_v2_payload_encode(&q, &p) == H1_V2_PAYLOAD_OK);
    CHECK(h1_gateway_v2_encode(&p, input, sizeof(input), &input_count) == H1_GATEWAY_PACKET_OK);
    if (malformed) input[1] ^= 0x40U;
    input_at = 0;
}
static void startup_failures(void) {
    reset();
    CHECK(!h1_gateway_guarded_v2_start_diagnosed(NULL, 21, 22, &diag));
    CHECK(diag.startup_stage == H1_GATEWAY_START_RUNTIME && diag.startup_result == ESP_FAIL);
    CHECK(!diag.startup_complete && !diag.startup_pending);
    for (unsigned j = H1_GATEWAY_START_UART_INSTALL; j <= H1_GATEWAY_START_CAN_START; ++j)
        CHECK(calls[j] == 0U);
    for (h1_gateway_start_stage_t s = H1_GATEWAY_START_UART_INSTALL; s <= H1_GATEWAY_START_CAN_START; ++s) {
        reset(); failure = s; h1_v2_guarded_runtime_t r;
        CHECK(!h1_gateway_guarded_v2_start_diagnosed(&r, 21, 22, &diag));
        CHECK(diag.startup_stage == s && diag.startup_result == 0x1234);
        CHECK(!diag.startup_pending && !diag.startup_complete && output_count == 0U);
        for (unsigned j = H1_GATEWAY_START_UART_INSTALL; j <= H1_GATEWAY_START_CAN_START; ++j)
            CHECK(calls[j] == (j <= (unsigned)s ? 1U : 0U));
        CHECK(deletes == (s == H1_GATEWAY_START_UART_CONFIG || s == H1_GATEWAY_START_UART_PINS ? 1U : 0U));
        CHECK(uninstalls == (s == H1_GATEWAY_START_CAN_START ? 1U : 0U));
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
        CHECK(last_marker == H1_MARKER_START_FAILED);
#endif
    }
}
static void progress(void) {
    reset(); h1_v2_guarded_runtime_t r;
    CHECK(h1_gateway_guarded_v2_start_diagnosed(&r, 21, 22, &diag));
    CHECK(diag.startup_complete && !diag.startup_pending && diag.startup_result == ESP_OK);
    CHECK(diag.startup_stage == H1_GATEWAY_START_COMPLETE && r.rx.state == H1_V2_FAILED);
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
    CHECK(last_marker == (unsigned)H1_GATEWAY_START_COMPLETE + 1U);
#endif
    h1_gateway_guarded_v2_step_diagnosed(&r, &diag);
    CHECK(diag.step_calls == 1U && diag.rx_bytes == 0U && diag.write_attempts == 0U);
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
    CHECK(last_marker == H1_MARKER_FIRST_STEP);
#endif
    discover(true); h1_gateway_guarded_v2_step_diagnosed(&r, &diag);
    CHECK(diag.prepared_requests == 0U && output_count == 0U);
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
    CHECK(last_marker == H1_MARKER_FIRST_RX);
#endif
    discover(false); size_t n = input_count; uint32_t previous = diag.rx_bytes;
    h1_gateway_guarded_v2_step_diagnosed(&r, &diag);
    CHECK(diag.rx_bytes == previous + n && diag.prepared_requests == 1U);
    CHECK(diag.write_attempts == 1U && diag.last_write_requested == output_count);
    CHECK(!diag.write_pending && diag.last_write_accepted == output_count);
    CHECK(diag.last_receive_result == H1_V2_RX_PREPARED);
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
    CHECK(last_marker == H1_MARKER_WRITE_ACCEPTED);
    unsigned old_frames = marker_frames;
#endif
    h1_gateway_v2_stream_t stream; h1_gateway_packet_v2_t p; h1_gateway_packet_result_t error;
    h1_gateway_v2_stream_init(&stream);
    for (size_t i = 0; i < output_count; ++i) {
        h1_gateway_packet_stream_result_t code = h1_gateway_v2_stream_push(&stream, output[i], &p, &error);
        CHECK(code == (i + 1U == output_count ? H1_GATEWAY_STREAM_PACKET : H1_GATEWAY_STREAM_NO_PACKET));
    }
    h1_v2_session_message_t report; CHECK(h1_gateway_v2_payload_decode(&p, &report) == H1_V2_PAYLOAD_OK);
    CHECK(report.type == H1_GATEWAY_V2_DISCOVERY_REPORT && report.request_id == 1U);
    CHECK(report.body.report.state == H1_V2_FAILED && report.body.report.capture_epoch == 0U);
    CHECK(!r.authority.armed && !r.controller_live);
    idle_read_result = -1;
    h1_gateway_guarded_v2_step_diagnosed(&r, &diag);
    CHECK(diag.last_read_result == -1 && r.rx.state == H1_V2_FAILED);
    CHECK(!r.authority.armed && diag.prepared_requests == 1U);
    idle_read_result = 0;
    diag.step_calls = UINT32_MAX; diag.read_calls = UINT32_MAX; diag.rx_bytes = UINT32_MAX;
    diag.prepared_requests = UINT32_MAX; diag.write_attempts = UINT32_MAX;
    discover(false); h1_gateway_guarded_v2_step_diagnosed(&r, &diag);
    CHECK(diag.step_calls == UINT32_MAX && diag.rx_bytes == UINT32_MAX);
    CHECK(diag.read_calls == UINT32_MAX);
    CHECK(diag.prepared_requests == UINT32_MAX && diag.write_attempts == UINT32_MAX);
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
    CHECK(marker_frames == old_frames); /* No repeated idle/per-byte trace. */
#endif
}
static void uncertain_write(void) {
    for (int n = 0; n < 2; ++n) {
        reset(); h1_v2_guarded_runtime_t r;
        CHECK(h1_gateway_guarded_v2_start_diagnosed(&r, 21, 22, &diag));
        write_limit = n; discover(false); h1_gateway_guarded_v2_step_diagnosed(&r, &diag);
        CHECK(diag.write_attempts == 1U && diag.last_write_accepted == (uint32_t)n);
        CHECK(!diag.write_pending);
        CHECK(!r.diagnostic_enabled && r.rx.state == H1_V2_FAILED);
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
        CHECK(last_marker == H1_MARKER_WRITE_UNCERTAIN);
#endif
        discover(false); h1_gateway_guarded_v2_step_diagnosed(&r, &diag);
        CHECK(diag.write_attempts == 1U && !r.authority.armed);
    }
}
int main(void) {
    startup_failures(); progress(); uncertain_write();
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
    /* GPIO observation failure must not prevent real UART startup/reporting. */
    reset(); marker_config_result = 0x1234; h1_v2_guarded_runtime_t r;
    CHECK(h1_gateway_guarded_v2_start_diagnosed(&r, 21, 22, &diag));
    CHECK(h1_gateway_marker_error == 0x1234 && diag.startup_complete);
    discover(false); h1_gateway_guarded_v2_step_diagnosed(&r, &diag);
    CHECK(output_count > 0U && marker_frames == 0U && last_marker == 0U);
    CHECK(r.rx.state == H1_V2_FAILED && !r.authority.armed);
#endif
    /* Null diagnostics keeps the existing real UART entrypoint usable. */
    reset(); inspect_trace = false; CHECK(h1_gateway_uart_start_protocol() == ESP_OK);
    puts("PASS: real startup stages/errors, read/prepare/write progress and closed uncertain writer");
    return 0;
}

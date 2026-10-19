/* Actual platform + UART adapter + progress producer + portable runtime.
 * External SDK I/O/time and TWAI observation seams only are scripted. These
 * synthetic interventions do NOT emulate electrical reset or an ESP scheduler. */
#include "h1_gateway_guarded_v2_espidf.h"
#include "h1_gateway_twai_espidf.h"
#include "h1_gateway_progress.h"
#include "driver/gpio.h"
#include "driver/uart.h"
#include "driver/twai.h"
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define CHECK(c) do { if (!(c)) { fprintf(stderr, "line %d: %s\n", __LINE__, #c); exit(1); } } while (0)
enum { PULSE_CAPACITY = 8192, BYTE_CAPACITY = 256 };
static struct { unsigned level, us; } pulses[PULSE_CAPACITY];
static unsigned pulse_count, gpio_calls, gpio_level, fault_at;
static bool interrupt_execution;
static jmp_buf interrupted;
static uint8_t input[BYTE_CAPACITY], output[BYTE_CAPACITY];
static size_t input_count, input_at, output_count, writes;
static unsigned alert_reads, uart_reads, enqueues;
static uint32_t alerts;
static int64_t now;
static h1_v2_guarded_runtime_t runtime;

esp_err_t gpio_config(const gpio_config_t *config) {
    CHECK(config->pin_bit_mask == (UINT64_C(1) << 25));
    CHECK(config->mode == GPIO_MODE_OUTPUT && config->pull_up_en == 0 &&
          config->pull_down_en == 0 && config->intr_type == 0);
    return ESP_OK;
}
esp_err_t gpio_set_level(int pin, uint32_t level) {
    CHECK(pin == 25 && level <= 1U);
    if (++gpio_calls == fault_at) {
        if (interrupt_execution) longjmp(interrupted, 1);
        return ESP_FAIL; /* Return-error case: actual observer disables itself. */
    }
    gpio_level = level;
    return ESP_OK;
}
void esp_rom_delay_us(uint32_t us) {
    CHECK(pulse_count < PULSE_CAPACITY);
    pulses[pulse_count].level = gpio_level;
    pulses[pulse_count++].us = us;
}
int64_t esp_timer_get_time(void) { return ++now; }
uint32_t esp_random(void) { return 7U; }
esp_err_t uart_driver_install(int port, int rx, int tx, int count, void *queue, int flags) {
    CHECK(port == 0 && rx == 1024 && tx == 0 && count == 0 && queue == NULL && flags == 0);
    return ESP_OK;
}
esp_err_t uart_driver_delete(int port) { CHECK(port == 0); return ESP_OK; }
esp_err_t uart_param_config(int port, const uart_config_t *config) {
    CHECK(port == 0 && config->baud_rate == 115200 && config->data_bits == UART_DATA_8_BITS &&
          config->parity == UART_PARITY_DISABLE && config->stop_bits == UART_STOP_BITS_1 &&
          config->flow_ctrl == UART_HW_FLOWCTRL_DISABLE);
    return ESP_OK;
}
esp_err_t uart_set_pin(int port, int tx, int rx, int rts, int cts) {
    CHECK(port == 0 && tx == 1 && rx == 3 && rts == -1 && cts == -1); return ESP_OK;
}
esp_err_t uart_flush_input(int port) { CHECK(port == 0); return ESP_OK; }
int uart_read_bytes(int port, void *byte, uint32_t count, TickType_t wait) {
    CHECK(port == 0 && count == 1U); (void)wait; ++uart_reads;
    if (input_at == input_count) return 0;
    *(uint8_t *)byte = input[input_at++]; return 1;
}
int uart_write_bytes(int port, const void *bytes, size_t count) {
    CHECK(port == 0 && output_count + count <= sizeof(output));
    memcpy(output + output_count, bytes, count); output_count += count; ++writes;
    return (int)count;
}
esp_err_t twai_driver_install(const twai_general_config_t *g,
    const twai_timing_config_t *t, const twai_filter_config_t *f) {
    (void)t; (void)f;
    CHECK(g->tx_io == 21 && g->rx_io == 22 && g->tx_queue_len == 0 && g->rx_queue_len == 16);
    return ESP_OK;
}
esp_err_t twai_start(void) { return ESP_OK; }
esp_err_t twai_driver_uninstall(void) { return ESP_OK; }
esp_err_t twai_transmit(const twai_message_t *message, TickType_t wait) {
    (void)message; (void)wait; ++enqueues; return ESP_OK;
}
esp_err_t h1_gateway_twai_wait_alerts(uint32_t *value, TickType_t wait) {
    CHECK(wait == 0U); ++alert_reads;
    *value = alerts; alerts = 0U;
    return *value == 0U ? ESP_ERR_TIMEOUT : ESP_OK;
}
bool h1_gateway_twai_try_receive(h1_gateway_twai_observation_t *value) {
    (void)value; return false;
}

/* Decode requested producer pulses, not sampled physical voltages. An absent
 * complement/trailer is never an operation receipt, even if the prefix fits. */
static unsigned code_at(unsigned at) {
    if (at + 24U > pulse_count || pulses[at].level != 1U || pulses[at].us != 36U ||
        pulses[at+1U].level != 0U || pulses[at+1U].us != 36U ||
        pulses[at+22U].level != 1U || pulses[at+22U].us != 18U ||
        pulses[at+23U].level != 0U || pulses[at+23U].us != 36U) return 0U;
    unsigned code = 0U, inverse = 0U;
    for (unsigned bit = 0U; bit < 10U; ++bit) {
        const unsigned high = at + 2U + bit*2U;
        if (pulses[high].level != 1U || pulses[high+1U].level != 0U ||
            pulses[high+1U].us != 6U ||
            (pulses[high].us != 6U && pulses[high].us != 18U)) return 0U;
        if (pulses[high].us == 18U) {
            if (bit < 5U) code |= 1U << bit;
            else inverse |= 1U << (bit-5U);
        }
    }
    return code != 0U && (code ^ inverse) == 31U ? code : 0U;
}
static unsigned count_code(unsigned code) {
    unsigned count = 0U;
    for (unsigned at = 0U; at < pulse_count; ++at) if (code_at(at) == code) ++count;
    return count;
}
static void cold(void) {
    pulse_count = gpio_calls = gpio_level = fault_at = 0U;
    input_count = input_at = output_count = writes = 0U;
    alert_reads = uart_reads = enqueues = alerts = 0U;
    now = 100; interrupt_execution = false;
    CHECK(h1_gateway_progress_start() == ESP_OK);
    CHECK(h1_gateway_guarded_v2_start(&runtime, 21, 22));
    gpio_calls = 0U; /* Fault positions below are relative to the first step. */
}
static void offer_discover(void) {
    h1_v2_session_message_t request = {0}; h1_gateway_packet_v2_t packet;
    request.type = H1_GATEWAY_V2_DISCOVER; request.request_id = 1U;
    CHECK(h1_gateway_v2_payload_encode(&request, &packet) == H1_V2_PAYLOAD_OK);
    CHECK(h1_gateway_v2_encode(&packet, input, sizeof(input), &input_count) == H1_GATEWAY_PACKET_OK);
    input_at = 0U;
}
static void check_report(bool failed) {
    h1_gateway_v2_stream_t stream; h1_gateway_packet_v2_t packet = {0};
    h1_gateway_packet_result_t error; h1_v2_session_message_t report;
    unsigned packets = 0U;
    h1_gateway_v2_stream_init(&stream);
    for (size_t at = 0U; at < output_count; ++at) {
        const h1_gateway_packet_stream_result_t result =
            h1_gateway_v2_stream_push(&stream, output[at], &packet, &error);
        CHECK(result == H1_GATEWAY_STREAM_NO_PACKET || result == H1_GATEWAY_STREAM_PACKET);
        if (result == H1_GATEWAY_STREAM_PACKET) ++packets;
    }
    CHECK(packets == 1U && h1_gateway_v2_payload_decode(&packet, &report) == H1_V2_PAYLOAD_OK);
    CHECK(report.type == H1_GATEWAY_V2_DISCOVERY_REPORT && report.request_id == 1U);
    CHECK(report.body.report.state == (failed ? H1_V2_FAILED : H1_V2_IDLE));
    CHECK(report.body.report.boot == runtime.rx.boot && report.body.report.capture_epoch == 0U);
    CHECK(input_at == input_count && writes == 1U);
    CHECK(runtime.rx.state == (failed ? H1_V2_FAILED : H1_V2_IDLE));
    CHECK(runtime.rx.failure == (failed ? H1_V2_RX_FAILURE_SOURCE : H1_V2_RX_FAILURE_NONE));
    CHECK(!runtime.authority.armed && !runtime.controller_live && !runtime.intent_pending && enqueues == 0U);
}
static void emit(const char *name, const uint8_t *bytes, size_t count) {
    printf("%s ", name);
    if (count == 0U) putchar('-');
    for (size_t at = 0U; at < count; ++at) printf("%02x", bytes[at]);
    putchar('\n');
}
int main(int argc, char **argv) {
    CHECK(argc == 1 || (argc == 2 && strcmp(argv[1], "--vectors") == 0));
    const bool vectors = argc == 2;
    uint8_t healthy[BYTE_CAPACITY]; size_t healthy_count;
    cold(); offer_discover();
    if (vectors) {
        puts("# cansim-fault-signatures-v2 synthetic actual platform/UART/GPIO output; not HIL causality");
        emit("discover_request", input, input_count);
    }
    h1_gateway_guarded_v2_step(&runtime); check_report(false);
    CHECK(count_code(H1_PROGRESS_STEP_ENTER) == 1U && count_code(H1_PROGRESS_STEP_EXIT) == 1U);
    CHECK(count_code(H1_PROGRESS_UART_WRITE_ENTER) == 1U && count_code(H1_PROGRESS_UART_WRITE_EXIT) == 1U);
    CHECK(h1_gateway_progress_error == ESP_OK && alert_reads == 2U);
    healthy_count = output_count; memcpy(healthy, output, healthy_count);
    if (vectors) emit("healthy", output, output_count);

    cold(); offer_discover(); fault_at = 29U;
    h1_gateway_guarded_v2_step(&runtime); check_report(false);
    CHECK(h1_gateway_progress_error == ESP_FAIL && gpio_calls == fault_at);
    CHECK(pulse_count == 28U && count_code(H1_PROGRESS_STEP_ENTER) == 1U);
    CHECK(count_code(H1_PROGRESS_ALERT_ENTER) == 0U && count_code(H1_PROGRESS_UART_WRITE_EXIT) == 0U);
    CHECK(output_count == healthy_count && memcmp(output, healthy, healthy_count) == 0);
    if (vectors) emit("observer_error", output, output_count);
    const unsigned frozen_pulses = pulse_count;
    h1_gateway_guarded_v2_step(&runtime);
    CHECK(pulse_count == frozen_pulses && runtime.rx.state == H1_V2_IDLE && enqueues == 0U);

    cold(); offer_discover(); fault_at = 29U; interrupt_execution = true;
    /* Escape inside the partial alert-entry marker BEFORE the SDK alert call.
     * Do not resume this synthetic runtime, fabricate a reply, or call it WDT. */
    if (setjmp(interrupted) == 0) {
        h1_gateway_guarded_v2_step(&runtime); CHECK(false);
    }
    CHECK(pulse_count == 28U && count_code(H1_PROGRESS_STEP_ENTER) == 1U);
    CHECK(count_code(H1_PROGRESS_ALERT_ENTER) == 0U && count_code(H1_PROGRESS_STEP_EXIT) == 0U);
    CHECK(alert_reads == 0U && uart_reads == 0U && input_at == 0U && output_count == 0U);
    CHECK(runtime.rx.state == H1_V2_IDLE && !runtime.authority.armed && enqueues == 0U);
    if (vectors) emit("execution_interrupted", output, output_count);

    cold(); offer_discover(); alerts = TWAI_ALERT_BUS_ERROR;
    h1_gateway_guarded_v2_step(&runtime); check_report(true);
    CHECK(count_code(H1_PROGRESS_ALERT_ENTER) == 1U && count_code(H1_PROGRESS_ALERT_EXIT) == 1U);
    CHECK(count_code(H1_PROGRESS_FAULT_RETURN) == 1U && count_code(H1_PROGRESS_STEP_EXIT) == 1U);
    if (vectors) emit("source_failed", output, output_count);
    else puts("PASS: composed healthy, observer-error, pre-request interruption and Source-fault signatures; synthetic only");
    return 0;
}

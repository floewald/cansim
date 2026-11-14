/* Explicit non-actuating commissioning fixture; no traffic at boot. */
#include "driver/uart.h"
#include "esp_app_desc.h"
#include "esp_mac.h"
#include "esp_random.h"
#include "esp_system.h"
#include "esp_timer.h"
#include "esp_twai.h"
#include "esp_twai_onchip.h"
#include "freertos/FreeRTOS.h"
#include "freertos/queue.h"
#include "freertos/task.h"
#include "protocol.h"
#include "telemetry.h"
#include <inttypes.h>
#include <stdatomic.h>
#include <stdio.h>
#include <string.h>
enum { IDLE, STARTING, READY, CLOSED, FAULT };
typedef struct {
  int phase, error, close_error;
  unsigned reserved, admitted, completed;
} snapshot_t;
typedef struct {
  bench_command_t command;
  uint64_t start;
} work_t;
static QueueHandle_t commands, snapshots;
static atomic_uint errors, tx_done, tx_ok, states;
static atomic_bool revoked, go;
enum { SUBMISSION_RESERVED = 1, SUBMISSION_CLOSED = 2 };
static atomic_uint submission_gate;
static void revoke(void) {
  atomic_fetch_or(&submission_gate, SUBMISSION_CLOSED);
  atomic_store(&revoked, true);
}
static void latch_error(void) {
  atomic_fetch_or(&submission_gate, SUBMISSION_CLOSED);
  atomic_fetch_add(&errors, 1);
}
/* Linearization is software reservation, NOT SDK/controller admission. A call
 * reserved before closure may enter/return from the SDK after closure. */
static bool reserve_submission(void) {
  unsigned expected = 0;
  return atomic_compare_exchange_strong(&submission_gate, &expected,
                                        SUBMISSION_RESERVED);
}

static _Atomic(const twai_frame_t *) pending_frame;
static uint32_t boot, selected_sequence;
static uint64_t deadline;
static bool used, go_used;
static uint64_t now_ms(void) { return (uint64_t)esp_timer_get_time() / 1000; }
static bool expired(uint64_t end) {
  if (now_ms() >= end)
    revoke();
  return atomic_load(&revoked);
}
static bool continuing(uint64_t end, uint64_t *last) {
  uint64_t now = now_ms();
  bool ok = !atomic_load(&revoked) && now >= *last && now < end;
  *last = now;
  if (!ok)
    revoke();
  return ok;
}
static bool on_tx(twai_node_handle_t node,
                  const twai_tx_done_event_data_t *event, void *ctx) {
  (void)node;
  (void)ctx;
  const twai_frame_t *expected = atomic_load(&pending_frame);
  if (!expected || expected != event->done_tx_frame ||
      !atomic_compare_exchange_strong(&pending_frame, &expected, NULL)) {
    latch_error();
    return false;
  }
  atomic_fetch_add(&tx_done, 1);
  if (event->is_tx_success)
    atomic_fetch_add(&tx_ok, 1);
  else
    latch_error();
  return false;
}
static bool on_error(twai_node_handle_t node, const twai_error_event_data_t *e,
                     void *ctx) {
  (void)node;
  (void)e;
  (void)ctx;
  latch_error();
  return false;
}
static bool on_state(twai_node_handle_t node,
                     const twai_state_change_event_data_t *e, void *ctx) {
  (void)node;
  (void)ctx;
  atomic_fetch_or(&states, 1u << e->new_sta);
  if (e->new_sta == TWAI_ERROR_BUS_OFF)
    latch_error();
  return false;
}
static void publish(const snapshot_t *s) { xQueueOverwrite(snapshots, s); }
static void worker(void *ctx) {
  (void)ctx;
  work_t w;
  xQueueReceive(commands, &w, portMAX_DELAY);
  telemetry_t policy = {0};
  snapshot_t s = {.phase = STARTING};
  twai_node_handle_t node = NULL;
  bool enable_attempted = false;
  /* SDK frame pointers and payloads survive even uncertain shutdown. */
  static telemetry_frame_t frames[TELEMETRY_COUNT];
  static twai_frame_t raw[TELEMETRY_COUNT];
  uint64_t last = w.start;
  if (!telemetry_prepare(&policy, w.command.sequence, w.command.value,
                         w.start)) {
    s.error = ESP_FAIL;
    goto closing;
  }
  if (!continuing(policy.deadline, &last)) {
    s.error = ESP_FAIL;
    goto closing;
  }
  const twai_onchip_node_config_t cfg = {.io_cfg = {.tx = 4,
                                                    .rx = 5,
                                                    .quanta_clk_out = -1,
                                                    .bus_off_indicator = -1},
                                         .bit_timing.bitrate = 500000,
                                         .data_timing.bitrate = 2000000,
                                         .tx_queue_depth = 1,
                                         .fail_retry_cnt = 0,
                                         .timestamp_resolution_hz = 1000000};
  s.error = twai_new_node_onchip(&cfg, &node);
  if (s.error)
    goto closing;
  if (!continuing(policy.deadline, &last)) {
    s.error = ESP_FAIL;
    goto closing;
  }
  const twai_mask_filter_config_t filter = {.id = 0, .mask = 0};
  s.error = twai_node_config_mask_filter(node, 0, &filter);
  if (s.error)
    goto closing;
  if (!continuing(policy.deadline, &last)) {
    s.error = ESP_FAIL;
    goto closing;
  }
  const twai_event_callbacks_t callbacks = {
      .on_tx_done = on_tx, .on_error = on_error, .on_state_change = on_state};
  s.error = twai_node_register_event_callbacks(node, &callbacks, NULL);
  if (s.error)
    goto closing;
  if (!continuing(policy.deadline, &last)) {
    s.error = ESP_FAIL;
    goto closing;
  }
  enable_attempted = true;
  s.error = twai_node_enable(node);
  if (s.error)
    goto closing;
  if (!continuing(policy.deadline, &last)) {
    s.error = ESP_FAIL;
    goto closing;
  }
  s.phase = READY;
  publish(&s);
  while (!expired(policy.deadline)) {
    uint64_t now = now_ms();
    if (now < last || atomic_load(&errors)) {
      s.error = ESP_FAIL;
      break;
    }
    last = now;
    if (atomic_exchange(&go, false) && !telemetry_go(&policy, now)) {
      s.error = ESP_FAIL;
      break;
    }
    unsigned done = atomic_load(&tx_done);
    if (done != policy.completed) {
      if (done != policy.completed + 1u ||
          !telemetry_complete(&policy, policy.pending_index, true, now)) {
        s.error = ESP_FAIL;
        break;
      }
      s.completed = policy.completed;
      publish(&s);
    }
    if (policy.completed == TELEMETRY_COUNT)
      break;
    if (policy.attempted < TELEMETRY_COUNT &&
        telemetry_next(&policy, now, &frames[policy.attempted])) {
      unsigned index = policy.pending_index;
      raw[index] = (twai_frame_t){.header = {.id = TELEMETRY_CAN_ID,
                                             .dlc = 15,
                                             .fdf = true,
                                             .brs = true},
                                  .buffer = frames[index].data,
                                  .buffer_len = TELEMETRY_LENGTH};
      if (!continuing(policy.deadline, &last) || atomic_load(&errors)) {
        s.error = ESP_FAIL;
        break;
      }
      if (!reserve_submission()) {
        s.error = ESP_FAIL;
        break;
      }
      s.reserved++;
      publish(&s);
      atomic_store(&pending_frame, &raw[index]);
      s.error = twai_node_transmit(node, &raw[index], 0);
      if (!s.error)
        s.admitted++;
      if (s.error)
        revoke();
      atomic_fetch_and(&submission_gate, ~SUBMISSION_RESERVED);
      publish(&s);
      if (s.error || !continuing(policy.deadline, &last) ||
          atomic_load(&errors)) {
        if (!s.error)
          s.error = ESP_FAIL;
        break;
      }
      /* Space from return, conservatively later than actual admission. No
       * catch-up if the SDK or scheduler delayed this submission. */
      policy.next_ms = last + TELEMETRY_INTERVAL_MS;
    }
    if (policy.failed) {
      s.error = ESP_FAIL;
      break;
    }
    vTaskDelay(pdMS_TO_TICKS(1));
  }
  if (policy.started && policy.completed < TELEMETRY_COUNT &&
      now_ms() >= policy.deadline && !s.error)
    s.error = ESP_FAIL;
closing:
  telemetry_revoke(&policy);
  revoke();
  if (enable_attempted)
    s.close_error = twai_node_disable(node);
  s.phase = (s.error || s.close_error || atomic_load(&errors)) ? FAULT : CLOSED;
  publish(&s);
  vTaskDelete(NULL);
}
static bool process_command(bench_command_t command) {
  if (command.kind == BENCH_PREP) {
    uint64_t now = now_ms();
    if (used || atomic_load(&revoked) || !command.sequence ||
        now > UINT64_MAX - 5000)
      return false;
    /* Burn the only window before the first fallible platform mutation. */
    used = true;
    selected_sequence = command.sequence;
    work_t work = {.command = command, .start = now};
    deadline = work.start + 5000;
    snapshot_t s = {.phase = STARTING};
    publish(&s);
    if (xQueueSend(commands, &work, 0) != pdTRUE) {
      revoke();
      return false;
    }
  } else if (command.kind == BENCH_GO) {
    snapshot_t s = {0};
    xQueuePeek(snapshots, &s, 0);
    if (!used || go_used || command.sequence != selected_sequence ||
        expired(deadline) || atomic_load(&errors) || s.phase != READY ||
        s.admitted)
      return false;
    go_used = true;
    atomic_store(&go, true);
  } else if (command.kind == BENCH_CLOSE)
    revoke();
  return true;
}
static void output(const char *reply, bool accepted) {
  snapshot_t s = {0};
  xQueuePeek(snapshots, &s, 0);
  uint8_t mac[6];
  esp_read_mac(mac, ESP_MAC_WIFI_STA);
  const esp_app_desc_t *app = esp_app_get_description();
  char hash[65];
  for (unsigned i = 0; i < 32; i++)
    snprintf(hash + 2 * i, 3, "%02x", app->app_elf_sha256[i]);
  char line[1000];
  int n = snprintf(
      line, sizeof(line),
      "{\"protocol\":2,\"profile\":\"fd-telemetry-20-v1\",\"reply\":\"%s\","
      "\"accepted\":%s,\"role\":\"ecu\",\"boot\":%" PRIu32
      ",\"mac\":\"%02x%02x%02x%02x%02x%02x\",\"elf\":\"%s\",\"reset\":%d,\"tx_"
      "gpio\":4,\"rx_gpio\":5,\"nominal\":500000,\"data\":2000000,\"used\":%s,"
      "\"revoked\":%s,\"phase\":%d,\"error\":%d,\"close_error\":%d,"
      "\"reserved\":%u,\"admitted\":%u,\"completed\":%u,\"tx_done\":%u,\"tx_"
      "ok\":%u,\"errors\":"
      "%u,\"states\":%u}\n",
      reply, accepted ? "true" : "false", boot, mac[0], mac[1], mac[2], mac[3],
      mac[4], mac[5], hash, esp_reset_reason(), used ? "true" : "false",
      atomic_load(&revoked) ? "true" : "false", s.phase, s.error, s.close_error,
      s.reserved, s.admitted, s.completed, atomic_load(&tx_done),
      atomic_load(&tx_ok), atomic_load(&errors), atomic_load(&states));
  if (n <= 0 || n >= (int)sizeof(line)) {
    revoke();
    return;
  }
  uint64_t end = now_ms() + 150;
  int offset = 0;
  for (; offset < n && now_ms() < end;) {
    int sent = uart_tx_chars(UART_NUM_0, line + offset, n - offset);
    if (sent < 0)
      break;
    if (sent > 0)
      offset += sent;
    vTaskDelay(pdMS_TO_TICKS(1));
  }
  if (offset != n)
    revoke();
}
void app_main(void) {
  vTaskPrioritySet(NULL, 6);
  boot = esp_random();
  if (!boot)
    boot = 1;
  commands = xQueueCreate(1, sizeof(work_t));
  snapshots = xQueueCreate(1, sizeof(snapshot_t));
  assert(commands && snapshots);
  snapshot_t s = {.phase = IDLE};
  publish(&s);
  const uart_config_t cfg = {.baud_rate = 115200,
                             .data_bits = UART_DATA_8_BITS,
                             .parity = UART_PARITY_DISABLE,
                             .stop_bits = UART_STOP_BITS_1,
                             .flow_ctrl = UART_HW_FLOWCTRL_DISABLE,
                             .source_clk = UART_SCLK_DEFAULT};
  ESP_ERROR_CHECK(uart_param_config(UART_NUM_0, &cfg));
  ESP_ERROR_CHECK(
      uart_set_pin(UART_NUM_0, 11, 12, UART_PIN_NO_CHANGE, UART_PIN_NO_CHANGE));
  ESP_ERROR_CHECK(uart_driver_install(UART_NUM_0, 1024, 0, 0, NULL, 0));
  assert(xTaskCreate(worker, "fd-telemetry", 4096, NULL, 4, NULL) == pdPASS);
  char line[96];
  size_t size = 0;
  bool overflow = false;
  for (;;) {
    if (used && now_ms() >= deadline)
      revoke();
    unsigned char ch;
    if (uart_read_bytes(UART_NUM_0, &ch, 1, pdMS_TO_TICKS(10)) != 1)
      continue;
    if (ch == '\n') {
      line[size] = 0;
      bench_command_t command;
      bool ok = !overflow && bench_parse(line, boot, &command);
      const char *reply = "INVALID";
      if (ok) {
        static const char *names[] = {"ID", "STATUS", "PREP", "GO", "CLOSE"};
        reply = names[command.kind];
        ok = process_command(command);
      }
      output(reply, ok);
      size = 0;
      overflow = false;
    } else if (ch == '\r' || ch == 0 || ch > 126 || ch < 32)
      overflow = true;
    else if (size < sizeof(line) - 1)
      line[size++] = (char)ch;
    else
      overflow = true;
  }
}

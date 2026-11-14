/* Explicit wire3 capture profile. No CAN application transmit path. */
#include "driver/uart.h"
#include "esp_app_desc.h"
#include "esp_random.h"
#include "esp_timer.h"
#include "esp_twai.h"
#include "esp_twai_onchip.h"
#include "freertos/FreeRTOS.h"
#include "freertos/queue.h"
#include "freertos/task.h"
#include "h1/gateway_rx_runtime_v3.h"
#include <stdatomic.h>
#include <string.h>

#ifdef CONFIG_FREERTOS_NUMBER_OF_CORES
_Static_assert(CONFIG_FREERTOS_NUMBER_OF_CORES == 1,
               "Receive gate requires single-core C5");
#endif

enum {
  DRIVER_COLD,
  DRIVER_STARTING,
  DRIVER_ACTIVE,
  DRIVER_DISABLING,
  DRIVER_DISABLED,
  DRIVER_FAULT
};
enum {
  CAUSE_NONE,
  CAUSE_DRIVER,
  CAUSE_RECEIVE,
  CAUSE_OVERFLOW,
  CAUSE_DEADLINE,
  CAUSE_UART,
  CAUSE_QUEUE
};
enum { WORK_START, WORK_STOP };
typedef struct {
  unsigned kind;
  uint64_t epoch, deadline;
} work_t;
typedef struct {
  uint64_t epoch;
  unsigned phase;
  int error;
} snapshot_t;
static QueueHandle_t commands, receives, snapshots;
static atomic_bool rx_gate, revoked;
static atomic_uint callback_fault;
static h1_v3_rx_runtime_t runtime;
static h1_gateway_v3_stream_t input;
static bool discard_prefix, stop_pending, transition;
static h1_gateway_packet_v3_t pending_stop;
static uint64_t transition_end, capture_end;
/* First platform cause is independent of the portable wire/source failure. */
static struct {
  unsigned cause;
  int error;
  uint64_t at;
} first_fault;
/* Only the controller worker touches the SDK handle and these fields. */
static twai_node_handle_t node;
static uint64_t worker_epoch;
static bool enable_attempted, disable_attempted, worker_failed;
static uint64_t now_us(void) { return (uint64_t)esp_timer_get_time(); }
static void callback_failed(unsigned cause) {
  unsigned expected = 0;
  atomic_compare_exchange_strong(&callback_fault, &expected, cause);
}
static bool on_rx(twai_node_handle_t n, const twai_rx_done_event_data_t *event,
                  void *ctx) {
  (void)event;
  (void)ctx;
  /* ESP32-C5 is single core: a callback that read true finishes its enqueue
     before the supervisor can gate false. No callback storage is recycled. */
  if (!atomic_load(&rx_gate))
    return false;
  h1_v3_can_frame_t f = {0};
  twai_frame_t raw = {.buffer = f.data, .buffer_len = sizeof(f.data)};
  if (twai_node_receive_from_isr(n, &raw) != ESP_OK) {
    callback_failed(CAUSE_RECEIVE);
    return false;
  }
  f.identifier = raw.header.id;
  f.dlc = raw.header.dlc;
  f.is_extended = raw.header.ide;
  f.is_remote = raw.header.rtr;
  f.is_fd = raw.header.fdf;
  f.bit_rate_switch = raw.header.brs;
  f.error_state_indicator = raw.header.esi;
  BaseType_t wake = pdFALSE;
  if (xQueueSendFromISR(receives, &f, &wake) != pdTRUE)
    callback_failed(CAUSE_OVERFLOW);
  return wake == pdTRUE;
}
static bool on_error(twai_node_handle_t n, const twai_error_event_data_t *event,
                     void *ctx) {
  (void)n;
  (void)event;
  (void)ctx;
  callback_failed(CAUSE_DRIVER);
  return false;
}
static bool on_state(twai_node_handle_t n,
                     const twai_state_change_event_data_t *event, void *ctx) {
  (void)n;
  (void)ctx;
  if (event->new_sta == TWAI_ERROR_BUS_OFF)
    callback_failed(CAUSE_DRIVER);
  return false;
}
static void publish(unsigned phase, int error) {
  snapshot_t s = {.epoch = worker_epoch, .phase = phase, .error = error};
  xQueueOverwrite(snapshots, &s);
}
static void controller_work(work_t work) {
  int error = 0;
  if (work.kind == WORK_START) {
    if (worker_failed || atomic_load(&revoked)) {
      worker_epoch = work.epoch;
      publish(DRIVER_FAULT, ESP_FAIL);
      return;
    }
    worker_epoch = work.epoch;
    publish(DRIVER_STARTING, 0);
    if (node == NULL) {
      const twai_onchip_node_config_t cfg = {
          .io_cfg = {.tx = 4,
                     .rx = 5,
                     .quanta_clk_out = -1,
                     .bus_off_indicator = -1},
          .bit_timing.bitrate = 500000,
          .data_timing.bitrate = 2000000,
          .tx_queue_depth = 1,
          .fail_retry_cnt = 0,
          .timestamp_resolution_hz = 1000000};
      error = twai_new_node_onchip(&cfg, &node);
      if (error)
        goto failed;
      if (atomic_load(&revoked) || now_us() >= work.deadline) {
        error = ESP_FAIL;
        goto failed;
      }
      const twai_mask_filter_config_t filter = {.id = 0, .mask = 0};
      error = twai_node_config_mask_filter(node, 0, &filter);
      if (error)
        goto failed;
      const twai_event_callbacks_t cb = {.on_rx_done = on_rx,
                                         .on_error = on_error,
                                         .on_state_change = on_state};
      error = twai_node_register_event_callbacks(node, &cb, NULL);
      if (error)
        goto failed;
    }
    if (atomic_load(&revoked) || now_us() >= work.deadline) {
      error = ESP_FAIL;
      goto failed;
    }
    enable_attempted = true;
    disable_attempted = false;
    error = twai_node_enable(node);
    if (error || atomic_load(&revoked) || now_us() >= work.deadline) {
      if (!error)
        error = ESP_FAIL;
      goto failed;
    }
    publish(DRIVER_ACTIVE, 0);
    return;
  }
  if (work.epoch != worker_epoch || worker_failed)
    return;
closing:
  atomic_store(&rx_gate, false);
  if (enable_attempted && !disable_attempted) {
    disable_attempted = true;
    publish(DRIVER_DISABLING, error);
    int close_error = twai_node_disable(node);
    if (!error)
      error = close_error;
    if (!close_error)
      enable_attempted = false;
  }
  if (error || atomic_load(&callback_fault) || atomic_load(&revoked))
    worker_failed = true;
  publish(worker_failed ? DRIVER_FAULT : DRIVER_DISABLED, error);
  return;
failed:
  worker_failed = true;
  goto closing;
}
static void controller_worker(void *ctx) {
  (void)ctx;
  work_t work;
  for (;;)
    if (xQueueReceive(commands, &work, portMAX_DELAY) == pdTRUE)
      controller_work(work);
}
static void source_failed(unsigned cause, int error) {
  if (first_fault.cause == CAUSE_NONE) {
    first_fault.cause = cause;
    first_fault.error = error;
    first_fault.at = now_us();
    discard_prefix =
        input.encoded_length != 0U || input.discarding_until_delimiter;
    h1_gateway_v3_stream_reset(&input);
    atomic_store(&rx_gate, false);
    atomic_store(&revoked, true);
    /* Never a concurrent SDK call. A busy Start worker observes revoked after
       returning; a free worker receives this best-effort close request. */
    work_t stop = {.kind = WORK_STOP, .epoch = runtime.capture_epoch};
    (void)xQueueSend(commands, &stop, 0);
  }
  (void)h1_v3_rx_runtime_source_failed(&runtime);
}
static bool active_stop(const h1_gateway_packet_v3_t *p) {
  h1_v3_session_message_t m;
  return runtime.state == H1_V2_CAPTURING &&
         h1_gateway_v3_payload_decode(p, &m) == H1_V2_PAYLOAD_OK &&
         m.type == H1_GATEWAY_V3_STOP &&
         m.body.identity.boot == runtime.identity.boot &&
         m.body.identity.capture_epoch == runtime.identity.capture_epoch &&
         memcmp(m.body.identity.nonce, runtime.identity.nonce, 16) == 0;
}
static void ingest_byte(uint8_t byte) {
  if (discard_prefix) {
    if (!byte)
      discard_prefix = false;
    return;
  }
  h1_gateway_packet_v3_t p;
  h1_gateway_packet_result_t error;
  if (h1_gateway_v3_stream_push(&input, byte, &p, &error) !=
      H1_GATEWAY_STREAM_PACKET)
    return;
  if (stop_pending && runtime.state != H1_V2_FAILED)
    return;
  if (active_stop(&p)) {
    atomic_store(&rx_gate, false);
    pending_stop = p;
    stop_pending = true;
    transition = true;
    transition_end = now_us() + 1000000;
    work_t work = {.kind = WORK_STOP,
                   .epoch = runtime.capture_epoch,
                   .deadline = transition_end};
    if (xQueueSend(commands, &work, 0) != pdTRUE)
      source_failed(CAUSE_QUEUE, 0);
    return;
  }
  h1_v2_capture_state_t previous = runtime.state;
  (void)h1_v3_rx_runtime_receive(&runtime, &p, now_us());
  if (previous != H1_V2_STARTING && runtime.state == H1_V2_STARTING) {
    transition = true;
    transition_end = now_us() + 1000000;
    capture_end = now_us() + 30000000;
    work_t work = {.kind = WORK_START,
                   .epoch = runtime.capture_epoch,
                   .deadline = transition_end};
    if (xQueueSend(commands, &work, 0) != pdTRUE)
      source_failed(CAUSE_QUEUE, 0);
  }
}
static size_t write_uart(void *ctx, const uint8_t *bytes, size_t length) {
  (void)ctx;
  size_t sent = 0;
  uint64_t end = now_us() + 150000;
  if (runtime.state != H1_V2_FAILED) {
    if (transition && transition_end < end)
      end = transition_end;
    if (capture_end && capture_end < end)
      end = capture_end;
  }
  while (sent < length && now_us() < end) {
    if (runtime.state != H1_V2_FAILED && atomic_load(&callback_fault))
      return 0;
    int n =
        uart_tx_chars(UART_NUM_0, (const char *)bytes + sent, length - sent);
    if (n < 0 || (size_t)n > length - sent)
      return 0;
    sent += (size_t)n;
    if (sent < length)
      vTaskDelay(pdMS_TO_TICKS(1));
  }
  /* Even full local acceptance after the deadline is uncertain. */
  if (runtime.state != H1_V2_FAILED && atomic_load(&callback_fault))
    return 0;
  return now_us() < end ? sent : 0;
}
static void supervise(void) {
  snapshot_t s = {0};
  (void)xQueuePeek(snapshots, &s, 0);
  bool current = s.epoch == runtime.capture_epoch;
  if (atomic_load(&callback_fault))
    source_failed(atomic_load(&callback_fault), 0);
  if (current && s.phase == DRIVER_FAULT)
    source_failed(CAUSE_DRIVER, s.error);
  if (runtime.state != H1_V2_FAILED &&
      (runtime.state == H1_V2_STARTING || runtime.state == H1_V2_CAPTURING ||
       runtime.state == H1_V2_STOPPING)) {
    if ((transition && now_us() >= transition_end) || now_us() >= capture_end)
      source_failed(CAUSE_DEADLINE, 0);
  }
  if (runtime.state == H1_V2_FAILED) {
    if (first_fault.cause == CAUSE_NONE)
      source_failed(CAUSE_UART, 0);
    (void)h1_v3_rx_runtime_write_next(&runtime, write_uart, NULL);
    return;
  }
  if (runtime.state == H1_V2_STARTING && (!current || s.phase != DRIVER_ACTIVE))
    return;
  h1_v3_can_frame_t f;
  bool have_frame = false;
  if (runtime.state == H1_V2_CAPTURING) {
    have_frame = xQueueReceive(receives, &f, 0) == pdTRUE;
    if (have_frame && !h1_v3_rx_runtime_observe(&runtime, &f, now_us()))
      source_failed(CAUSE_RECEIVE, 0);
  }
  if (stop_pending && current && s.phase == DRIVER_DISABLED && !have_frame &&
      runtime.state == H1_V2_CAPTURING) {
    /* Single core + intake gate false + completed disable establishes no future
       producer for this queue. All earlier entries have now been admitted. */
    (void)h1_v3_rx_runtime_receive(&runtime, &pending_stop, now_us());
    stop_pending = false;
  }
  h1_v2_capture_state_t before = runtime.state;
  (void)h1_v3_rx_runtime_write_next(&runtime, write_uart, NULL);
  if (runtime.state == H1_V2_FAILED) {
    source_failed(CAUSE_UART, 0);
    return;
  }
  if (before == H1_V2_STARTING && runtime.state == H1_V2_CAPTURING) {
    if (atomic_load(&callback_fault))
      source_failed(atomic_load(&callback_fault), 0);
    else {
      transition = false;
      atomic_store(&rx_gate, true);
    }
  }
  if (runtime.state == H1_V2_STOPPED)
    transition = false;
}
static void bridge_init(uint64_t boot, uint64_t configuration) {
  commands = xQueueCreate(1, sizeof(work_t));
  receives = xQueueCreate(16, sizeof(h1_v3_can_frame_t));
  snapshots = xQueueCreate(1, sizeof(snapshot_t));
  assert(commands && receives && snapshots);
  const h1_v3_capabilities_t profile = {true, true, 500000, 2000000};
  assert(h1_v3_rx_runtime_init(&runtime, boot, configuration, profile));
  h1_gateway_v3_stream_init(&input);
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
}
static void process_input_batch(const uint8_t *bytes, int count,
                                bool failed_before_read) {
  for (int i = 0; i < count; i++) {
    supervise();
    if (!failed_before_read && first_fault.cause != CAUSE_NONE) {
      /* The whole consumed batch predates our fault boundary. Discard its
         remainder, carrying an unfinished tail through a later delimiter. */
      h1_gateway_v3_stream_reset(&input);
      discard_prefix = bytes[i] != 0U;
      continue;
    }
    ingest_byte(bytes[i]);
  }
}
void app_main(void) {
  vTaskPrioritySet(NULL, 6);
  uint64_t boot = ((uint64_t)esp_random() << 32) | esp_random();
  if (!boot)
    boot = 1;
  uint64_t configuration = 0;
  memcpy(&configuration, esp_app_get_description()->app_elf_sha256,
         sizeof(configuration));
  bridge_init(boot, configuration);
  assert(xTaskCreate(controller_worker, "wire3-can", 4096, NULL, 4, NULL) ==
         pdPASS);
  for (;;) {
    supervise();
    uint8_t bytes[64];
    bool failed_before_read = first_fault.cause != CAUSE_NONE;
    int count =
        uart_read_bytes(UART_NUM_0, bytes, sizeof(bytes), pdMS_TO_TICKS(1));
    if (count < 0 || count > (int)sizeof(bytes))
      source_failed(CAUSE_UART, 0);
    else
      process_input_batch(bytes, count, failed_before_read);
    vTaskDelay(pdMS_TO_TICKS(1));
  }
}

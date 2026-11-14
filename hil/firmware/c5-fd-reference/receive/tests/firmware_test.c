#include "../app_main.c"
#include <stdio.h>
static uint64_t fake_now = 1000;
static const char *scenario;
static unsigned enables, disables;
static twai_event_callbacks_t callbacks;
static uint8_t uart_bytes[8192];
static size_t uart_size;
static bool is(const char *name) { return !strcmp(scenario, name); }
typedef struct {
  unsigned capacity, size, head, count;
  uint8_t data[4096];
} fake_queue_t;
static fake_queue_t queues[3];
static unsigned queue_count;
QueueHandle_t xQueueCreate(unsigned n, unsigned size) {
  assert(queue_count < 3 && n * size <= 4096);
  fake_queue_t *q = &queues[queue_count++];
  q->capacity = n;
  q->size = size;
  return q;
}
int xQueueSend(QueueHandle_t q, const void *p, unsigned t) {
  fake_queue_t *f = q;
  if (f->count == f->capacity)
    return 0;
  memcpy(f->data + ((f->head + f->count) % f->capacity) * f->size, p, f->size);
  f->count++;
  return 1;
}
int xQueueSendFromISR(QueueHandle_t q, const void *p, BaseType_t *w) {
  return xQueueSend(q, p, 0);
}
int xQueueReceive(QueueHandle_t q, void *p, unsigned t) {
  fake_queue_t *f = q;
  if (!f->count)
    return 0;
  memcpy(p, f->data + f->head * f->size, f->size);
  f->count--;
  f->head = (f->head + 1) % f->capacity;
  return 1;
}
int xQueuePeek(QueueHandle_t q, void *p, unsigned t) {
  fake_queue_t *f = q;
  if (!f->count)
    return 0;
  memcpy(p, f->data + f->head * f->size, f->size);
  return 1;
}
int xQueueOverwrite(QueueHandle_t q, const void *p) {
  fake_queue_t *f = q;
  assert(f->capacity == 1);
  f->head = 0;
  f->count = 1;
  memcpy(f->data, p, f->size);
  return 1;
}
int64_t esp_timer_get_time(void) { return (int64_t)fake_now; }
void vTaskDelay(unsigned n) { fake_now += n * 1000; }
void vTaskDelete(void *p) {}
void vTaskPrioritySet(void *p, unsigned n) { assert(n == 6); }
int xTaskCreate(void (*f)(void *), const char *n, unsigned s, void *a,
                unsigned pr, void *h) {
  return 1;
}
int uart_param_config(int n, const uart_config_t *c) {
  assert(c->baud_rate == 115200);
  return 0;
}
int uart_set_pin(int n, int tx, int rx, int rts, int cts) {
  assert(tx == 11 && rx == 12);
  return 0;
}
int uart_driver_install(int n, int rx, int tx, int q, void *h, int flags) {
  assert(rx == 1024 && tx == 0);
  return 0;
}
int uart_read_bytes(int n, void *p, unsigned l, unsigned t) { return 0; }
int uart_tx_chars(int n, const char *p, unsigned size) {
  if (is("partial-write") && uart_size)
    return -1;
  unsigned sent = is("partial-write") ? 1 : size;
  assert(uart_size + sent < sizeof(uart_bytes));
  memcpy(uart_bytes + uart_size, p, sent);
  uart_size += sent;
  if (is("ready-error"))
    callbacks.on_error((void *)9, NULL, NULL);
  if (is("late-write"))
    fake_now += 200000;
  return (int)sent;
}
uint32_t esp_random(void) { return 42; }
const esp_app_desc_t *esp_app_get_description(void) {
  static esp_app_desc_t desc;
  return &desc;
}
esp_err_t twai_new_node_onchip(const twai_onchip_node_config_t *c,
                               twai_node_handle_t *n) {
  assert(c->io_cfg.tx == 4 && c->io_cfg.rx == 5 &&
         c->bit_timing.bitrate == 500000 && c->data_timing.bitrate == 2000000 &&
         !c->flags.enable_listen_only && !c->flags.enable_loopback &&
         c->fail_retry_cnt == 0);
  *n = (void *)9;
  return 0;
}
esp_err_t twai_node_config_mask_filter(twai_node_handle_t n, uint8_t i,
                                       const twai_mask_filter_config_t *f) {
  return 0;
}
esp_err_t twai_node_register_event_callbacks(twai_node_handle_t n,
                                             const twai_event_callbacks_t *c,
                                             void *p) {
  callbacks = *c;
  assert(!c->on_tx_done);
  return 0;
}
esp_err_t twai_node_enable(twai_node_handle_t n) {
  enables++;
  callbacks.on_rx_done(n, NULL, NULL); /* Intentionally outside capture. */
  if (is("late-enable"))
    fake_now = transition_end;
  return is("enable-fail") ? 7 : 0;
}
esp_err_t twai_node_disable(twai_node_handle_t n) {
  disables++;
  if (is("late-disable"))
    fake_now = transition_end;
  assert(!atomic_load(&rx_gate));
  callbacks.on_rx_done(n, NULL, NULL);
  if (is("error-at-disable"))
    callbacks.on_error(n, NULL, NULL);
  return is("disable-fail") ? 9 : 0;
}
esp_err_t twai_node_receive_from_isr(twai_node_handle_t n, twai_frame_t *f) {
  if (is("rx-error"))
    return 4;
  assert(f->buffer_len >= 64);
  f->header =
      (twai_frame_header_t){.id = 0x512, .dlc = 15, .fdf = true, .brs = true};
  for (unsigned i = 0; i < 64; i++)
    f->buffer[i] = (uint8_t)i;
  return 0;
}
static void emit(const char *name, const uint8_t *bytes, size_t length) {
  printf("%s ", name);
  for (size_t i = 0; i < length; i++)
    printf("%02x", bytes[i]);
  puts("");
}
static void command(h1_gateway_v3_type_t type, uint64_t epoch, uint8_t nonce) {
  h1_v3_session_message_t m = {.type = type,
                               .request_id = type == H1_GATEWAY_V3_DISCOVER ? 2
                                             : type == H1_GATEWAY_V3_START ? 1
                                                                           : 3};
  if (type == H1_GATEWAY_V3_START) {
    m.body.proposal.boot = 11;
    m.body.proposal.predecessor_epoch = epoch;
    memset(m.body.proposal.nonce, nonce, 16);
  } else {
    m.body.identity.boot = 11;
    m.body.identity.capture_epoch = epoch;
    memset(m.body.identity.nonce, nonce, 16);
  }
  h1_gateway_packet_v3_t p;
  uint8_t bytes[259];
  size_t len;
  assert(h1_gateway_v3_payload_encode(&m, &p) == H1_V2_PAYLOAD_OK);
  assert(h1_gateway_v3_encode(&p, bytes, sizeof(bytes), &len) ==
         H1_GATEWAY_PACKET_OK);
  for (size_t i = 0; i < len; i++)
    ingest_byte(bytes[i]);
}
static void run_worker(void) {
  work_t w;
  assert(xQueueReceive(commands, &w, 0));
  controller_work(w);
}
static void poll(unsigned n) {
  for (unsigned i = 0; i < n; i++) {
    fake_now += 1000;
    supervise();
  }
}
int main(int argc, char **argv) {
  assert(argc == 2);
  scenario = argv[1];
  bridge_init(11, 22);
  assert(enables == 0 && runtime.state == H1_V2_IDLE && !atomic_load(&rx_gate));
  if (is("success")) {
    command(H1_GATEWAY_V3_DISCOVER, 0, 0);
    poll(1);
    emit("sdk_report", uart_bytes, uart_size);
    uart_size = 0;
  }
  command(H1_GATEWAY_V3_START, 0, 0x11);
  assert(runtime.state == H1_V2_STARTING && !atomic_load(&rx_gate));
  poll(1);
  assert(uart_size == 0);
  if (is("stale-worker")) {
    snapshot_t stale = {.epoch = 99, .phase = DRIVER_ACTIVE};
    xQueueOverwrite(snapshots, &stale);
    poll(1);
    assert(uart_size == 0);
  }
  if (is("startup-expiry")) {
    fake_now = transition_end;
    supervise();
    assert(runtime.state == H1_V2_FAILED && !atomic_load(&rx_gate));
    run_worker();
    poll(1);
    assert(enables == 0 && uart_size == 0 && runtime.state == H1_V2_FAILED);
    return 0;
  }
  run_worker();
  poll(1);
  if (is("ready-error") || is("late-enable") || is("enable-fail") ||
      is("partial-write") || is("late-write")) {
    assert(runtime.state == H1_V2_FAILED && !atomic_load(&rx_gate));
    return 0;
  }
  assert(runtime.state == H1_V2_CAPTURING && atomic_load(&rx_gate));
  if (is("expiry")) {
    fake_now = capture_end;
    supervise();
    assert(runtime.state == H1_V2_FAILED && !atomic_load(&rx_gate));
    run_worker();
    assert(disables == 1);
    return 0;
  }
  if (is("overflow")) {
    for (unsigned i = 0; i < 17; i++)
      callbacks.on_rx_done((void *)9, NULL, NULL);
    poll(1);
    assert(runtime.state == H1_V2_FAILED);
    return 0;
  }
  if (is("rx-error")) {
    callbacks.on_rx_done((void *)9, NULL, NULL);
    poll(1);
    assert(runtime.state == H1_V2_FAILED);
    return 0;
  }
  if (is("fault-batch")) {
    h1_v3_session_message_t m = {.type = H1_GATEWAY_V3_DISCOVER,
                                 .request_id = 2};
    h1_gateway_packet_v3_t p;
    uint8_t b[259], batch[518];
    size_t n;
    assert(h1_gateway_v3_payload_encode(&m, &p) == H1_V2_PAYLOAD_OK);
    assert(h1_gateway_v3_encode(&p, b, sizeof(b), &n) == H1_GATEWAY_PACKET_OK);
    memcpy(batch, b, n);
    memcpy(batch + n, b, 3);
    size_t before = uart_size;
    callbacks.on_error((void *)9, NULL, NULL);
    process_input_batch(batch, (int)n + 3, false);
    poll(1);
    assert(uart_size == before && runtime.state == H1_V2_FAILED);
    process_input_batch(b + 3, (int)n - 3, true);
    poll(1);
    assert(uart_size == before);
    process_input_batch(b, (int)n, true);
    poll(1);
    assert(uart_size > before && runtime.state == H1_V2_FAILED);
    return 0;
  }
  if (is("fault-prefix")) {
    h1_v3_session_message_t m = {.type = H1_GATEWAY_V3_DISCOVER,
                                 .request_id = 2};
    h1_gateway_packet_v3_t p;
    uint8_t b[259];
    size_t n;
    assert(h1_gateway_v3_payload_encode(&m, &p) == H1_V2_PAYLOAD_OK);
    assert(h1_gateway_v3_encode(&p, b, sizeof(b), &n) == H1_GATEWAY_PACKET_OK);
    ingest_byte(b[0]);
    callbacks.on_error((void *)9, NULL, NULL);
    poll(1);
    size_t before = uart_size;
    for (size_t i = 1; i < n; i++)
      ingest_byte(b[i]);
    poll(1);
    assert(uart_size == before);
    for (size_t i = 0; i < n; i++)
      ingest_byte(b[i]);
    poll(1);
    assert(uart_size > before && runtime.state == H1_V2_FAILED);
    return 0;
  }
  callbacks.on_rx_done((void *)9, NULL, NULL);
  callbacks.on_rx_done((void *)9, NULL, NULL);
  command(H1_GATEWAY_V3_STOP, 1, 0x11);
  assert(stop_pending && !atomic_load(&rx_gate) &&
         runtime.state == H1_V2_CAPTURING);
  run_worker();
  poll(8);
  if (is("disable-fail") || is("error-at-disable") || is("late-disable")) {
    assert(runtime.state == H1_V2_FAILED && !runtime.have_stopped);
    return 0;
  }
  assert(runtime.state == H1_V2_STOPPED && runtime.next_sequence == 2 &&
         disables == 1 && !atomic_load(&rx_gate));
  h1_gateway_v3_stream_t scanner;
  h1_gateway_v3_stream_init(&scanner);
  unsigned frames = 0, stops = 0;
  size_t packet_begin = 0;
  for (size_t i = 0; i < uart_size; i++) {
    h1_gateway_packet_v3_t p;
    h1_gateway_packet_result_t err;
    if (h1_gateway_v3_stream_push(&scanner, uart_bytes[i], &p, &err) ==
        H1_GATEWAY_STREAM_PACKET) {
      if (is("success")) {
        const char *name = p.type == H1_GATEWAY_V3_READY     ? "sdk_ready"
                           : p.type == H1_GATEWAY_V3_STOPPED ? "sdk_stopped"
                           : frames == 0                     ? "sdk_frame0"
                                                             : "sdk_frame1";
        emit(name, uart_bytes + packet_begin, i + 1 - packet_begin);
      }
      packet_begin = i + 1;
      if (p.type == H1_GATEWAY_V3_EVIDENCE) {
        h1_v3_evidence_t e;
        assert(h1_gateway_v3_evidence_decode(&p, &e) == H1_V2_PAYLOAD_OK);
        assert(e.body.observation.frame.dlc == 15 &&
               e.body.observation.frame.data[63] == 63);
        frames++;
      }
      if (p.type == H1_GATEWAY_V3_STOPPED) {
        assert(frames == 2);
        stops++;
      }
    }
  }
  assert(frames == 2 && stops == 1);
  command(H1_GATEWAY_V3_START, 1, 0x22);
  run_worker();
  poll(1);
  assert(runtime.state == H1_V2_CAPTURING && enables == 2);
  return 0;
}

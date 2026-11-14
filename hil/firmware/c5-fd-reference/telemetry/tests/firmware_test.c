#include "../app_main.c"
static const char *scenario;
static uint64_t clock_ms = 1000;
static snapshot_t last;
static work_t queued;
static unsigned sends, disables;
static twai_event_callbacks_t callbacks;
static uint8_t saved[20][64];
static const twai_frame_t *pointers[20];
static uint64_t sent_at[20];
static bool is(const char *s) { return !strcmp(scenario, s); }
int64_t esp_timer_get_time(void) { return clock_ms * 1000; }
void vTaskDelay(unsigned ticks) {
  static bool regressed;
  if (is("clock-regression") && sends && !regressed) {
    clock_ms -= 10;
    regressed = true;
  } else
    clock_ms += ticks;
}
void vTaskDelete(void *p) {}
void vTaskPrioritySet(void *p, unsigned n) {}
int xTaskCreate(void (*f)(void *), const char *n, unsigned z, void *a,
                unsigned b, void *c) {
  return 1;
}
QueueHandle_t xQueueCreate(unsigned n, unsigned size) { return (void *)1; }
int xQueueReceive(QueueHandle_t q, void *p, unsigned t) {
  *(work_t *)p = queued;
  return 1;
}
int xQueuePeek(QueueHandle_t q, void *p, unsigned t) {
  *(snapshot_t *)p = last;
  return 1;
}
int xQueueOverwrite(QueueHandle_t q, const void *p) {
  last = *(const snapshot_t *)p;
  if (last.phase == READY && !go_used && !is("no-go")) {
    assert(
        !process_command((bench_command_t){.kind = BENCH_GO, .sequence = 124}));
    assert(
        process_command((bench_command_t){.kind = BENCH_GO, .sequence = 123}));
    assert(
        !process_command((bench_command_t){.kind = BENCH_GO, .sequence = 123}));
  }
  if (is("revoke-after-reserve") && last.reserved == 1 && !last.admitted)
    revoke();
  return 1;
}
int xQueueSend(QueueHandle_t q, const void *p, unsigned t) {
  queued = *(const work_t *)p;
  return 1;
}
esp_err_t twai_new_node_onchip(const twai_onchip_node_config_t *c,
                               twai_node_handle_t *n) {
  assert(c->io_cfg.tx == 4 && c->io_cfg.rx == 5 &&
         c->bit_timing.bitrate == 500000 && c->data_timing.bitrate == 2000000 &&
         c->fail_retry_cnt == 0 && !c->flags.enable_self_test &&
         !c->flags.enable_loopback && !c->flags.enable_listen_only);
  *n = (void *)1;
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
  return 0;
}
esp_err_t twai_node_enable(twai_node_handle_t n) {
  if (is("late-enable"))
    clock_ms = 6000;
  return is("enable-fail") ? 7 : 0;
}
esp_err_t twai_node_disable(twai_node_handle_t n) {
  disables++;
  for (unsigned i = 0; i < sends; i++)
    assert(!memcmp(pointers[i]->buffer, saved[i], 64));
  return is("disable-fail") ? 9 : 0;
}
esp_err_t twai_node_transmit(twai_node_handle_t n, const twai_frame_t *f,
                             int timeout) {
  assert(sends < 20 && timeout == 0 && f->header.id == 0x512 &&
         f->header.dlc == 15 && f->header.fdf && f->header.brs &&
         f->buffer_len == 64);
  if (sends)
    assert(clock_ms - sent_at[sends - 1] >= 100);
  assert(f->buffer[8] == sends);
  pointers[sends] = f;
  sent_at[sends] = clock_ms;
  memcpy(saved[sends], f->buffer, 64);
  sends++;
  if (is("revoke-inflight"))
    assert(process_command((bench_command_t){.kind = BENCH_CLOSE}));
  if (is("slow-tx"))
    clock_ms += 50;
  if (is("sdk-clock-regression"))
    clock_ms -= 1;
  if (is("late-tx"))
    clock_ms += 5000;
  if (is("missing-completion"))
    return 0;
  if (is("submit-fail"))
    return 8;
  twai_tx_done_event_data_t e = {.is_tx_success = !is("completion-fail"),
                                 .done_tx_frame =
                                     is("wrong-completion") ? NULL : f};
  callbacks.on_tx_done(n, &e, NULL);
  if (is("duplicate-completion"))
    callbacks.on_tx_done(n, &e, NULL);
  return 0;
}
int esp_read_mac(uint8_t *m, int i) {
  memset(m, 1, 6);
  return 0;
}
const esp_app_desc_t *esp_app_get_description(void) {
  static esp_app_desc_t a;
  return &a;
}
uint32_t esp_random(void) { return 42; }
int esp_reset_reason(void) { return 1; }
int uart_param_config(int n, const uart_config_t *c) { return 0; }
int uart_set_pin(int a, int b, int c, int d, int e) { return 0; }
int uart_driver_install(int a, int b, int c, int d, void *e, int f) {
  return 0;
}
int uart_tx_chars(int n, const char *p, unsigned l) {
  if (is("uart-fail"))
    return -1;
  fwrite(p, 1, l, stdout);
  return (int)l;
}
int uart_read_bytes(int n, void *p, unsigned l, unsigned t) { return 0; }
int main(int argc, char **argv) {
  assert(argc == 2);
  scenario = argv[1];
  commands = (void *)1;
  snapshots = (void *)2;
  boot = 42;
  assert(
      !process_command((bench_command_t){.kind = BENCH_GO, .sequence = 123}));
  assert(!sends && !used);
  if (is("revoke-before-reserve") || is("error-before-reserve")) {
    uint64_t previous = clock_ms;
    assert(continuing(clock_ms + 5000, &previous));
    if (is("revoke-before-reserve"))
      process_command((bench_command_t){.kind = BENCH_CLOSE});
    else
      on_error(NULL, NULL, NULL);
    assert(!reserve_submission() && !sends);
    output("STATUS", true);
    return 0;
  }
  if (is("uart-fail")) {
    output("ID", true);
    assert(atomic_load(&revoked));
    return 0;
  }
  assert(process_command(
      (bench_command_t){.kind = BENCH_PREP, .sequence = 123, .value = 677}));
  assert(used && !process_command((bench_command_t){
                     .kind = BENCH_PREP, .sequence = 123, .value = 677}));
  assert(
      !process_command((bench_command_t){.kind = BENCH_GO, .sequence = 123}));
  /* Fake queue publication schedules the real supervisor GO only at READY. */
  worker(NULL);
  if (is("success") || is("slow-tx")) {
    assert(sends == 20 && last.completed == 20 && last.phase == CLOSED);
  } else if (is("revoke-inflight") || is("revoke-after-reserve")) {
    assert(sends == 1 && last.admitted == 1 && last.phase == FAULT);
  } else if (is("no-go")) {
    assert(sends == 0);
  } else {
    assert(last.phase == FAULT && (sends <= 1 || is("disable-fail")));
  }
  assert(!process_command(
      (bench_command_t){.kind = BENCH_PREP, .sequence = 124, .value = 677}));
  assert(
      !process_command((bench_command_t){.kind = BENCH_GO, .sequence = 123}));
  output("STATUS", true);
  return 0;
}

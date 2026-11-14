#include "h1/gateway_rx_runtime_v3.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define CHECK(x)                                                               \
  do {                                                                         \
    if (!(x)) {                                                                \
      fprintf(stderr, "line %d: %s\n", __LINE__, #x);                          \
      exit(1);                                                                 \
    }                                                                          \
  } while (0)
static h1_v3_capabilities_t caps(void) {
  return (h1_v3_capabilities_t){true, true, 500000, 2000000};
}
static h1_v3_can_frame_t frame(void) {
  h1_v3_can_frame_t f = {0};
  f.identifier = 0x123;
  f.is_fd = true;
  f.bit_rate_switch = true;
  f.dlc = 15;
  for (size_t i = 0; i < 64; i++)
    f.data[i] = (uint8_t)i;
  return f;
}
static h1_gateway_packet_v3_t request(h1_gateway_v3_type_t type, uint32_t id,
                                      uint64_t epoch, uint8_t nonce) {
  h1_v3_session_message_t m = {0};
  h1_gateway_packet_v3_t p;
  m.type = type;
  m.request_id = id;
  if (type == H1_GATEWAY_V3_START) {
    m.body.proposal.boot = 11;
    m.body.proposal.predecessor_epoch = epoch;
    memset(m.body.proposal.nonce, nonce, 16);
  }
  if (type == H1_GATEWAY_V3_STOP) {
    m.body.identity.boot = 11;
    m.body.identity.capture_epoch = epoch;
    memset(m.body.identity.nonce, nonce, 16);
  }
  CHECK(h1_gateway_v3_payload_encode(&m, &p) == H1_V2_PAYLOAD_OK);
  return p;
}
static h1_v3_rx_receive_result_t
receive(h1_v3_rx_runtime_t *r, h1_gateway_packet_v3_t p, uint64_t now) {
  return h1_v3_rx_runtime_receive(r, &p, now);
}
typedef struct {
  uint8_t bytes[259];
  size_t length, short_by, calls;
  h1_v3_rx_runtime_t *reenter;
} writer_t;
static size_t write_bytes(void *context, const uint8_t *bytes, size_t length) {
  writer_t *w = context;
  CHECK(length <= sizeof(w->bytes));
  w->calls++;
  memcpy(w->bytes, bytes, length);
  w->length = length;
  if (w->reenter) {
    h1_v3_rx_runtime_t before = *w->reenter;
    h1_v3_can_frame_t f = frame();
    CHECK(receive(w->reenter, request(H1_GATEWAY_V3_DISCOVER, 9, 0, 0), 0) ==
          H1_V3_RX_BUSY);
    CHECK(h1_v3_rx_runtime_receive_byte(w->reenter, 0, 0) == H1_V3_RX_BUSY);
    CHECK(!h1_v3_rx_runtime_observe(w->reenter, &f, 0));
    CHECK(!h1_v3_rx_runtime_source_failed(w->reenter));
    CHECK(h1_v3_rx_runtime_write_next(w->reenter, write_bytes, w) ==
          H1_V3_RX_WRITE_BUSY);
    CHECK(memcmp(&before, w->reenter, sizeof(before)) == 0);
  }
  return length - w->short_by;
}
static h1_gateway_packet_v3_t written(writer_t *w) {
  h1_gateway_packet_v3_t p;
  CHECK(h1_gateway_v3_decode(w->bytes, w->length, &p) == H1_GATEWAY_PACKET_OK);
  return p;
}
static h1_v3_session_message_t control(writer_t *w) {
  h1_v3_session_message_t m;
  h1_gateway_packet_v3_t p = written(w);
  CHECK(h1_gateway_v3_payload_decode(&p, &m) == H1_V2_PAYLOAD_OK);
  return m;
}
static void flush(h1_v3_rx_runtime_t *r, writer_t *w) {
  CHECK(h1_v3_rx_runtime_write_next(r, write_bytes, w) ==
        H1_V3_RX_WRITE_COMPLETE);
}
static void init(h1_v3_rx_runtime_t *r) {
  CHECK(h1_v3_rx_runtime_init(r, 11, 22, caps()));
}
static void start(h1_v3_rx_runtime_t *r, writer_t *w) {
  init(r);
  CHECK(receive(r, request(H1_GATEWAY_V3_START, 1, 0, 0x11), 1000) ==
        H1_V3_RX_PREPARED);
  CHECK(r->state == H1_V2_STARTING);
  h1_v3_can_frame_t f = frame();
  CHECK(!h1_v3_rx_runtime_observe(r, &f, 1001));
  flush(r, w);
  CHECK(r->state == H1_V2_CAPTURING);
  CHECK(control(w).type == H1_GATEWAY_V3_READY);
}
static void emit(const char *name, const uint8_t *bytes, size_t n) {
  printf("%s ", name);
  for (size_t i = 0; i < n; i++)
    printf("%02x", bytes[i]);
  puts("");
}
static void emit_request(const char *name, h1_gateway_packet_v3_t p) {
  uint8_t bytes[259];
  size_t n;
  CHECK(h1_gateway_v3_encode(&p, bytes, sizeof(bytes), &n) ==
        H1_GATEWAY_PACKET_OK);
  emit(name, bytes, n);
}
static void transcript(void) {
  h1_v3_rx_runtime_t r;
  writer_t w = {0};
  h1_v3_can_frame_t f = frame();
  init(&r);
  h1_gateway_packet_v3_t p = request(H1_GATEWAY_V3_DISCOVER, 2, 0, 0);
  emit_request("runtime_discover", p);
  CHECK(receive(&r, p, 100) == H1_V3_RX_PREPARED);
  flush(&r, &w);
  emit("runtime_report", w.bytes, w.length);
  p = request(H1_GATEWAY_V3_START, 1, 0, 0x11);
  emit_request("runtime_start", p);
  CHECK(receive(&r, p, 1000) == H1_V3_RX_PREPARED);
  flush(&r, &w);
  emit("runtime_ready", w.bytes, w.length);
  CHECK(h1_v3_rx_runtime_observe(&r, &f, 2000));
  p = request(H1_GATEWAY_V3_STOP, 3, 1, 0x11);
  emit_request("runtime_stop", p);
  CHECK(receive(&r, p, 3000) == H1_V3_RX_PREPARED);
  flush(&r, &w);
  emit("runtime_fd64", w.bytes, w.length);
  flush(&r, &w);
  emit("runtime_stopped", w.bytes, w.length);
  CHECK(r.state == H1_V2_STOPPED);
  init(&r);
  CHECK(h1_v3_rx_runtime_source_failed(&r));
  CHECK(receive(&r, request(H1_GATEWAY_V3_DISCOVER, 2, 0, 0), 4000) ==
        H1_V3_RX_PREPARED);
  flush(&r, &w);
  emit("runtime_failed_report", w.bytes, w.length);
}
static void prefix_and_duplicates(void) {
  h1_v3_rx_runtime_t r;
  writer_t w = {0};
  h1_v3_can_frame_t f = frame();
  init(&r);
  CHECK(receive(&r, request(H1_GATEWAY_V3_START, 1, 0, 0x11), 1000) ==
        H1_V3_RX_PREPARED);
  h1_v3_rx_runtime_t before = r;
  CHECK(receive(&r, request(H1_GATEWAY_V3_START, 1, 0, 0x11), 1001) ==
        H1_V3_RX_DUPLICATE_PENDING);
  CHECK(memcmp(&before, &r, sizeof(r)) == 0);
  CHECK(receive(&r, request(H1_GATEWAY_V3_START, 2, 0, 0x22), 1001) ==
        H1_V3_RX_BUSY);
  w.reenter = &r;
  flush(&r, &w);
  w.reenter = NULL;
  uint8_t ready[259];
  size_t ready_length = w.length;
  memcpy(ready, w.bytes, w.length);
  CHECK(h1_v3_rx_runtime_observe(&r, &f, 2000));
  CHECK(receive(&r, request(H1_GATEWAY_V3_START, 1, 0, 0x11), 2500) ==
        H1_V3_RX_PREPARED);
  CHECK(h1_v3_rx_runtime_observe(&r, &f, 2600));
  flush(&r, &w);
  CHECK(written(&w).type == H1_GATEWAY_V3_EVIDENCE);
  flush(&r, &w);
  CHECK(w.length == ready_length && memcmp(ready, w.bytes, w.length) == 0);
  CHECK(r.next_sequence == 2);
  CHECK(receive(&r, request(H1_GATEWAY_V3_START, 4, 1, 0x22), 2700) ==
        H1_V3_RX_PREPARED);
  flush(&r, &w);
  flush(&r, &w);
  CHECK(control(&w).body.refused.reason == H1_V2_REFUSAL_BUSY);
  CHECK(r.capture_epoch == 1);
  CHECK(h1_v3_rx_runtime_observe(&r, &f, 2800));
  CHECK(receive(&r, request(H1_GATEWAY_V3_STOP, 3, 1, 0x11), 3000) ==
        H1_V3_RX_PREPARED);
  CHECK(!h1_v3_rx_runtime_observe(&r, &f, 3001));
  CHECK(r.state == H1_V2_STOPPING);
  CHECK(receive(&r, request(H1_GATEWAY_V3_STOP, 3, 1, 0x11), 3002) ==
        H1_V3_RX_DUPLICATE_PENDING);
  flush(&r, &w);
  CHECK(written(&w).type == H1_GATEWAY_V3_EVIDENCE);
  CHECK(r.state == H1_V2_STOPPING);
  flush(&r, &w);
  CHECK(r.state == H1_V2_STOPPED);
  CHECK(control(&w).body.stopped.next_sequence == 3);
  uint8_t stopped[259];
  size_t n = w.length;
  memcpy(stopped, w.bytes, n);
  CHECK(receive(&r, request(H1_GATEWAY_V3_STOP, 3, 1, 0x11), 4000) ==
        H1_V3_RX_PREPARED);
  flush(&r, &w);
  CHECK(w.length == n && memcmp(stopped, w.bytes, n) == 0);
  CHECK(receive(&r, request(H1_GATEWAY_V3_START, 1, 1, 0x22), 4001) ==
        H1_V3_RX_PREPARED);
  flush(&r, &w);
  CHECK(r.capture_epoch == 2 && r.next_sequence == 3);
  CHECK(receive(&r, request(H1_GATEWAY_V3_STOP, 3, 1, 0x11), 4002) ==
        H1_V3_RX_PREPARED);
  flush(&r, &w);
  CHECK(control(&w).type == H1_GATEWAY_V3_REFUSED);
  CHECK(r.state == H1_V2_CAPTURING);
}
static void failures(void) {
  h1_v3_rx_runtime_t r;
  writer_t w = {0};
  h1_v3_can_frame_t f = frame();
  start(&r, &w);
  for (size_t i = 0; i < H1_V3_RX_QUEUE_CAPACITY; i++)
    CHECK(h1_v3_rx_runtime_observe(&r, &f, 2000 + i));
  h1_gateway_packet_v3_t prefix[H1_V3_RX_QUEUE_CAPACITY];
  memcpy(prefix, r.queue, sizeof(prefix));
  CHECK(!h1_v3_rx_runtime_observe(&r, &f, 2010));
  CHECK(r.failure == H1_V3_RX_FAILURE_CAPACITY);
  CHECK(h1_v3_rx_runtime_source_failed(&r));
  CHECK(r.failure == H1_V3_RX_FAILURE_CAPACITY);
  CHECK(h1_v3_rx_runtime_write_next(&r, write_bytes, &w) ==
        H1_V3_RX_WRITE_FAILED);
  CHECK(receive(&r, request(H1_GATEWAY_V3_DISCOVER, 2, 0, 0), 3000) ==
        H1_V3_RX_PREPARED);
  flush(&r, &w);
  CHECK(control(&w).body.report.state == H1_V2_FAILED);
  CHECK(r.count == 4 && memcmp(prefix, r.queue, sizeof(prefix)) == 0);
  CHECK(receive(&r, request(H1_GATEWAY_V3_START, 1, 1, 0x22), 3001) ==
        H1_V3_RX_INVALID);
  CHECK(receive(&r, request(H1_GATEWAY_V3_STOP, 3, 1, 0x11), 3001) ==
        H1_V3_RX_INVALID);
  CHECK(receive(&r, request(H1_GATEWAY_V3_DISCOVER, 2, 0, 0), 3002) ==
        H1_V3_RX_PREPARED);
  w.short_by = 1;
  CHECK(h1_v3_rx_runtime_write_next(&r, write_bytes, &w) ==
        H1_V3_RX_WRITE_FAILED);
  size_t calls = w.calls;
  CHECK(receive(&r, request(H1_GATEWAY_V3_DISCOVER, 2, 0, 0), 3003) ==
        H1_V3_RX_INVALID);
  CHECK(h1_v3_rx_runtime_write_next(&r, write_bytes, &w) ==
        H1_V3_RX_WRITE_FAILED);
  CHECK(w.calls == calls);
  CHECK(r.failure == H1_V3_RX_FAILURE_CAPACITY);
  w = (writer_t){0};
  start(&r, &w);
  CHECK(!h1_v3_rx_runtime_observe(&r, &f, 999));
  CHECK(r.failure == H1_V3_RX_FAILURE_CLOCK);
  start(&r, &w);
  r.next_sequence = UINT64_MAX;
  CHECK(!h1_v3_rx_runtime_observe(&r, &f, 2000));
  CHECK(r.failure == H1_V3_RX_FAILURE_SEQUENCE);
  start(&r, &w);
  f.identifier = 0x800;
  CHECK(!h1_v3_rx_runtime_observe(&r, &f, 2000));
  CHECK(r.failure == H1_V3_RX_FAILURE_SOURCE);
  init(&r);
  r.capabilities.supports_can_fd = false;
  r.capabilities.data_bitrate_bps = 0;
  CHECK(receive(&r, request(H1_GATEWAY_V3_START, 1, 0, 0x11), 1000) ==
        H1_V3_RX_PREPARED);
  flush(&r, &w);
  f = frame();
  CHECK(!h1_v3_rx_runtime_observe(&r, &f, 2000));
  CHECK(r.failure == H1_V3_RX_FAILURE_SOURCE);
  init(&r);
  CHECK(receive(&r, request(H1_GATEWAY_V3_START, 1, 0, 0x11), 1000) ==
        H1_V3_RX_PREPARED);
  h1_gateway_packet_v3_t reply = r.reply;
  CHECK(h1_v3_rx_runtime_source_failed(&r));
  CHECK(receive(&r, request(H1_GATEWAY_V3_DISCOVER, 2, 0, 0), 2000) ==
        H1_V3_RX_PREPARED);
  flush(&r, &w);
  CHECK(control(&w).body.report.state == H1_V2_FAILED);
  CHECK(r.reply_pending && memcmp(&r.reply, &reply, sizeof(reply)) == 0);
}
static void stream_and_write(void) {
  h1_v3_rx_runtime_t r;
  writer_t w = {0};
  init(&r);
  uint8_t bytes[259];
  size_t n;
  h1_gateway_packet_v3_t p = request(H1_GATEWAY_V3_START, 1, 0, 0x11);
  CHECK(h1_gateway_v3_encode(&p, bytes, sizeof(bytes), &n) ==
        H1_GATEWAY_PACKET_OK);
  for (size_t i = 0; i < 300; i++)
    (void)h1_v3_rx_runtime_receive_byte(&r, 0xaa, 1);
  CHECK(h1_v3_rx_runtime_receive_byte(&r, 0, 1) == H1_V3_RX_WAITING);
  for (size_t i = 0; i < n; i++)
    CHECK(h1_v3_rx_runtime_receive_byte(&r, bytes[i], 1000) ==
          (i + 1 == n ? H1_V3_RX_PREPARED : H1_V3_RX_WAITING));
  w.short_by = 1;
  CHECK(h1_v3_rx_runtime_write_next(&r, write_bytes, &w) ==
        H1_V3_RX_WRITE_FAILED);
  CHECK(r.failure == H1_V3_RX_FAILURE_WRITE);
  CHECK(r.reply_pending && !r.have_ready);
  size_t calls = w.calls;
  CHECK(h1_v3_rx_runtime_write_next(&r, write_bytes, &w) ==
        H1_V3_RX_WRITE_FAILED);
  CHECK(w.calls == calls);
  CHECK(!h1_v3_rx_runtime_init(&r, 11, 22, (h1_v3_capabilities_t){0}));
  CHECK(r.failure == H1_V3_RX_FAILURE_CONFIG);
  CHECK(receive(&r, request(H1_GATEWAY_V3_DISCOVER, 2, 0, 0), 1) ==
        H1_V3_RX_INVALID);
}
static void fault_prefix_and_boundaries(void) {
  h1_v3_rx_runtime_t r;
  writer_t w = {0};
  h1_v3_can_frame_t f = frame();
  uint8_t bytes[259];
  size_t n;
  h1_gateway_packet_v3_t discover = request(H1_GATEWAY_V3_DISCOVER, 2, 0, 0);
  CHECK(h1_gateway_v3_encode(&discover, bytes, sizeof(bytes), &n) ==
        H1_GATEWAY_PACKET_OK);
  for (size_t split = 1; split < n; split++) {
    start(&r, &w);
    for (size_t i = 0; i < split; i++)
      CHECK(h1_v3_rx_runtime_receive_byte(&r, bytes[i], 2000) ==
            H1_V3_RX_WAITING);
    CHECK(h1_v3_rx_runtime_source_failed(&r));
    /* Direct packet ingress cannot bypass a stale partial byte request. */
    CHECK(receive(&r, discover, 2001) == H1_V3_RX_INVALID);
    CHECK(!r.failed_report_pending);
    CHECK(h1_v3_rx_runtime_write_next(&r, write_bytes, &w) ==
          H1_V3_RX_WRITE_FAILED);
    for (size_t i = split; i < n; i++)
      CHECK(h1_v3_rx_runtime_receive_byte(&r, bytes[i], 2001) ==
            H1_V3_RX_WAITING);
    CHECK(!r.failed_report_pending);
    for (size_t i = 0; i < n; i++)
      CHECK(h1_v3_rx_runtime_receive_byte(&r, bytes[i], 2002) ==
            (i + 1 == n ? H1_V3_RX_PREPARED : H1_V3_RX_WAITING));
    h1_gateway_packet_v3_t preserved = r.failed_report;
    CHECK(receive(&r, request(H1_GATEWAY_V3_DISCOVER, 99, 0, 0), 2003) ==
          H1_V3_RX_BUSY);
    CHECK(memcmp(&r.failed_report, &preserved, sizeof(preserved)) == 0);
    w.reenter = &r;
    flush(&r, &w);
    w.reenter = NULL;
    CHECK(control(&w).type == H1_GATEWAY_V3_DISCOVERY_REPORT &&
          r.state == H1_V2_FAILED);
  }
  start(&r, &w);
  CHECK(h1_v3_rx_runtime_observe(&r, &f, 2000));
  CHECK(receive(&r, request(H1_GATEWAY_V3_STOP, 3, 1, 0x11), 3000) ==
        H1_V3_RX_PREPARED);
  h1_gateway_packet_v3_t pending = r.reply, queued = r.queue[r.head];
  CHECK(h1_v3_rx_runtime_source_failed(&r));
  CHECK(receive(&r, discover, 3001) == H1_V3_RX_PREPARED);
  flush(&r, &w);
  CHECK(control(&w).body.report.state == H1_V2_FAILED && !r.have_stopped);
  CHECK(memcmp(&pending, &r.reply, sizeof(pending)) == 0 &&
        memcmp(&queued, &r.queue[r.head], sizeof(queued)) == 0);
  CHECK(r.count == 1 && r.reply_pending && r.reply_prefix_remaining == 1);
  start(&r, &w);
  CHECK(receive(&r, request(H1_GATEWAY_V3_STOP, 3, 1, 0x11), 999) ==
        H1_V3_RX_INVALID);
  CHECK(r.failure == H1_V3_RX_FAILURE_CLOCK);
  init(&r);
  r.next_sequence = UINT64_MAX;
  CHECK(receive(&r, request(H1_GATEWAY_V3_START, 1, 0, 0x11), 1000) ==
        H1_V3_RX_PREPARED);
  flush(&r, &w);
  CHECK(control(&w).body.refused.reason == H1_V2_REFUSAL_EXHAUSTED &&
        r.capture_epoch == 0);
  init(&r);
  r.capture_epoch = UINT64_MAX;
  r.state = H1_V2_STOPPED;
  CHECK(receive(&r, request(H1_GATEWAY_V3_START, 1, UINT64_MAX, 0x11), 1000) ==
        H1_V3_RX_PREPARED);
  flush(&r, &w);
  CHECK(control(&w).body.refused.reason == H1_V2_REFUSAL_EXHAUSTED &&
        r.capture_epoch == UINT64_MAX);
  start(&r, &w);
  CHECK(receive(&r, request(H1_GATEWAY_V3_START, 1, 1, 0x11), 2000) ==
        H1_V3_RX_PREPARED);
  flush(&r, &w);
  CHECK(control(&w).body.refused.reason == H1_V2_REFUSAL_MALFORMED);
  CHECK(receive(&r, request(H1_GATEWAY_V3_STOP, 3, 1, 0x11), 3000) ==
        H1_V3_RX_PREPARED);
  flush(&r, &w);
  CHECK(receive(&r, request(H1_GATEWAY_V3_START, 1, 0, 0x11), 3001) ==
        H1_V3_RX_PREPARED);
  flush(&r, &w);
  CHECK(control(&w).body.refused.reason == H1_V2_REFUSAL_STALE &&
        r.state == H1_V2_STOPPED);
}
int main(void) {
  prefix_and_duplicates();
  failures();
  stream_and_write();
  fault_prefix_and_boundaries();
  transcript();
  return 0;
}

/* Actual portable runtime drives real codecs/writer; no alternate fake state
 * machine. */
#include "h1/gateway_rx_runtime_v2.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define CHECK(c)                                                               \
  do {                                                                         \
    if (!(c)) {                                                                \
      fprintf(stderr, "check failed line %d: %s\n", __LINE__, #c);             \
      exit(1);                                                                 \
    }                                                                          \
  } while (0)
typedef struct {
  uint8_t frames[40][H1_GATEWAY_MAX_FRAMED_BYTES];
  size_t lengths[40], count;
  bool short_write, zero_write;
  h1_v2_rx_runtime_t *reenter;
} sink_t;
static h1_can_frame_t frame(void) {
  h1_can_frame_t f = {0};
  f.identifier = 0x101U;
  f.dlc = 2U;
  f.data[0] = 0x55U;
  f.data[1] = 0xaaU;
  return f;
}
static h1_v2_session_message_t start(bool second) {
  h1_v2_session_message_t m = {0};
  m.type = H1_GATEWAY_V2_START;
  m.request_id = 99U;
  m.body.proposal.boot = 7U;
  m.body.proposal.predecessor_epoch = second ? 1U : 0U;
  memset(m.body.proposal.nonce, second ? 0x22 : 0x11, 16U);
  return m;
}
static h1_v2_session_message_t stop(bool second) {
  h1_v2_session_message_t m = {0};
  m.type = H1_GATEWAY_V2_STOP;
  m.request_id = 100U;
  m.body.identity.boot = 7U;
  m.body.identity.capture_epoch = second ? 2U : 1U;
  memset(m.body.identity.nonce, second ? 0x22 : 0x11, 16U);
  return m;
}
static size_t write_bytes(void *context, const uint8_t *bytes, size_t length) {
  sink_t *s = context;
  size_t accepted =
      s->zero_write ? 0U : (s->short_write ? length - 1U : length);
  CHECK(s->count < 40U && length <= H1_GATEWAY_MAX_FRAMED_BYTES);
  if (s->reenter != NULL) {
    h1_can_frame_t f = frame();
    h1_gateway_packet_v2_t p = {0};
    CHECK(!h1_v2_rx_runtime_observe(s->reenter, &f, 110U));
    CHECK(h1_v2_rx_runtime_receive(s->reenter, &p, 110U) == H1_V2_RX_BUSY);
    CHECK(!h1_v2_rx_runtime_source_failed(s->reenter));
  }
  memcpy(s->frames[s->count], bytes, accepted);
  s->lengths[s->count++] = accepted;
  return accepted;
}
static void flush(h1_v2_rx_runtime_t *r, sink_t *s) {
  unsigned bound;
  for (bound = 0U; bound < 10U; ++bound) {
    h1_v2_rx_write_result_t result =
        h1_v2_rx_runtime_write_next(r, write_bytes, s);
    if (result == H1_V2_RX_WRITE_IDLE) {
      return;
    }
    CHECK(result == H1_V2_RX_WRITE_COMPLETE);
  }
  CHECK(false);
}
static h1_v2_rx_receive_result_t
receive(h1_v2_rx_runtime_t *r, h1_v2_session_message_t m, uint64_t now) {
  h1_gateway_packet_v2_t p;
  uint8_t bytes[H1_GATEWAY_MAX_FRAMED_BYTES];
  size_t length, i;
  h1_v2_rx_receive_result_t result = H1_V2_RX_WAITING;
  CHECK(h1_gateway_v2_payload_encode(&m, &p) == H1_V2_PAYLOAD_OK);
  CHECK(h1_gateway_v2_encode(&p, bytes, sizeof(bytes), &length) ==
        H1_GATEWAY_PACKET_OK);
  for (i = 0U; i < length; ++i) {
    result = h1_v2_rx_runtime_receive_byte(r, bytes[i], now);
    if (i + 1U < length) {
      CHECK(result ==
            (r->state == H1_V2_FAILED ? H1_V2_RX_INVALID : H1_V2_RX_WAITING));
    }
  }
  return result;
}
static void init(h1_v2_rx_runtime_t *r) {
  CHECK(h1_v2_rx_runtime_init(r, 7U, 11U, 500000U));
}
static void emit(const char *scenario, const sink_t *s) {
  size_t i, j;
  for (i = 0U; i < s->count; ++i) {
    printf("%s.%zu ", scenario, i);
    for (j = 0U; j < s->lengths[i]; ++j) {
      printf("%02x", s->frames[i][j]);
    }
    putchar('\n');
  }
}
static void cold(void) {
  h1_v2_rx_runtime_t r;
  sink_t s = {0};
  h1_v2_session_message_t discover = {0};
  h1_can_frame_t f = frame();
  init(&r);
  discover.type = H1_GATEWAY_V2_DISCOVER;
  discover.request_id = 1U;
  CHECK(receive(&r, discover, 90U) == H1_V2_RX_PREPARED);
  CHECK(r.state == H1_V2_IDLE && r.next_sequence == 0U);
  CHECK(!h1_v2_rx_runtime_observe(&r, &f, 95U));
  flush(&r, &s);
  CHECK(receive(&r, start(false), 100U) == H1_V2_RX_PREPARED);
  CHECK(r.state == H1_V2_STARTING && r.capture_epoch == 1U);
  CHECK(!h1_v2_rx_runtime_observe(&r, &f, 101U));
  flush(&r, &s);
  CHECK(r.state == H1_V2_CAPTURING && r.next_sequence == 0U);
  CHECK(h1_v2_rx_runtime_observe(&r, &f, 110U));
  flush(&r, &s);
  CHECK(s.count == 3U);
  emit("cold", &s);
}
static void warm(void) {
  h1_v2_rx_runtime_t r;
  sink_t s = {0};
  h1_can_frame_t f = frame();
  init(&r);
  CHECK(receive(&r, start(false), 100U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(h1_v2_rx_runtime_observe(&r, &f, 110U));
  CHECK(h1_v2_rx_runtime_observe(&r, &f, 120U));
  CHECK(receive(&r, start(true), 200U) == H1_V2_RX_PREPARED);
  CHECK(r.count == 2U && r.next_sequence == 2U && r.capture_epoch == 2U);
  CHECK(!h1_v2_rx_runtime_observe(&r, &f, 201U));
  flush(&r, &s);
  CHECK(h1_v2_rx_runtime_observe(&r, &f, 210U));
  flush(&r, &s);
  CHECK(receive(&r, start(true), 220U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(r.capture_epoch == 2U && r.next_sequence == 3U);
  CHECK(h1_v2_rx_runtime_observe(&r, &f, 230U));
  flush(&r, &s);
  CHECK(receive(&r, stop(true), 240U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(r.state == H1_V2_STOPPED);
  CHECK(receive(&r, stop(true), 245U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(receive(&r, start(true), 250U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(r.state == H1_V2_STOPPED);
  CHECK(receive(&r, stop(false), 260U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(s.count == 11U);
  emit("warm", &s);
}
static void lost_ready(void) {
  h1_v2_rx_runtime_t r;
  sink_t s = {0};
  h1_can_frame_t f = frame();
  init(&r);
  CHECK(receive(&r, start(false), 100U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(h1_v2_rx_runtime_observe(&r, &f, 110U));
  flush(&r, &s);
  CHECK(receive(&r, start(false), 120U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(h1_v2_rx_runtime_observe(&r, &f, 130U));
  flush(&r, &s);
  CHECK(s.count == 4U);
  emit("lost", &s);
}
static void stop_prefix(void) {
  h1_v2_rx_runtime_t r;
  sink_t s = {0};
  h1_can_frame_t f = frame();
  init(&r);
  CHECK(receive(&r, start(false), 100U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(h1_v2_rx_runtime_observe(&r, &f, 110U));
  CHECK(receive(&r, stop(false), 120U) == H1_V2_RX_PREPARED);
  CHECK(r.state == H1_V2_STOPPING && !h1_v2_rx_runtime_observe(&r, &f, 121U));
  flush(&r, &s);
  CHECK(s.count == 3U);
  emit("stop", &s);
}
static void retry_before_stop(void) {
  h1_v2_rx_runtime_t r;
  sink_t s = {0};
  init(&r);
  CHECK(receive(&r, start(false), 100U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  /* An earlier host retry can reach the device before its following Stop,
   * although the host has already accepted Ready and is waiting for Stopped. */
  CHECK(receive(&r, start(false), 110U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(s.lengths[0] == s.lengths[1]);
  CHECK(memcmp(s.frames[0], s.frames[1], s.lengths[0]) == 0);
  CHECK(receive(&r, stop(false), 120U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(r.state == H1_V2_STOPPED && s.count == 3U);
  emit("retry_stop", &s);
}
static void failure_and_dedup_checks(void) {
  h1_v2_rx_runtime_t r;
  h1_can_frame_t f = frame(), bad;
  h1_v2_session_message_t changed;
  h1_gateway_packet_v2_t p;
  h1_v2_session_message_t reply;
  sink_t s = {0};
  size_t calls;
  unsigned i;
  init(&r);
  CHECK(receive(&r, start(false), 100U) == H1_V2_RX_PREPARED);
  CHECK(receive(&r, start(false), 101U) == H1_V2_RX_DUPLICATE_PENDING);
  CHECK(r.capture_epoch == 1U);
  changed = start(true);
  CHECK(receive(&r, changed, 102U) == H1_V2_RX_BUSY);
  CHECK(r.capture_epoch == 1U);
  s.short_write = true;
  CHECK(h1_v2_rx_runtime_write_next(&r, write_bytes, &s) ==
        H1_V2_RX_WRITE_FAILED);
  CHECK(r.state == H1_V2_FAILED && r.failure == H1_V2_RX_FAILURE_WRITE &&
        r.reply_pending);
  calls = s.count;
  CHECK(h1_v2_rx_runtime_write_next(&r, write_bytes, &s) ==
        H1_V2_RX_WRITE_FAILED);
  CHECK(s.count == calls);
  CHECK(!h1_v2_rx_runtime_observe(&r, &f, 110U));
  init(&r);
  memset(&s, 0, sizeof(s));
  CHECK(receive(&r, start(false), 100U) == H1_V2_RX_PREPARED);
  s.reenter = &r;
  flush(&r, &s);
  s.reenter = NULL;
  CHECK(r.state == H1_V2_CAPTURING);
  bad = f;
  bad.dlc = 9U;
  CHECK(!h1_v2_rx_runtime_observe(&r, &bad, 200U));
  CHECK(r.next_sequence == 0U && r.last_time_us == 100U);
  for (i = 0U; i < 4U; ++i) {
    CHECK(h1_v2_rx_runtime_observe(&r, &f, 110U + i));
  }
  CHECK(receive(&r, start(true), 200U) == H1_V2_RX_PREPARED);
  CHECK(r.count == 4U);
  flush(&r, &s);
  CHECK(r.state == H1_V2_CAPTURING && r.next_sequence == 4U);
  /* Discovery is passive even during capture; newer frames cannot starve it. */
  changed = (h1_v2_session_message_t){0};
  changed.type = H1_GATEWAY_V2_DISCOVER;
  changed.request_id = 1U;
  CHECK(receive(&r, changed, 210U) == H1_V2_RX_PREPARED);
  CHECK(h1_v2_rx_runtime_observe(&r, &f, 211U));
  CHECK(h1_v2_rx_runtime_write_next(&r, write_bytes, &s) ==
        H1_V2_RX_WRITE_COMPLETE);
  CHECK(h1_gateway_v2_decode(s.frames[s.count - 1U], s.lengths[s.count - 1U],
                             &p) == H1_GATEWAY_PACKET_OK);
  CHECK(p.type == H1_GATEWAY_V2_DISCOVERY_REPORT);
  flush(&r, &s);
  init(&r);
  memset(&s, 0, sizeof(s));
  CHECK(receive(&r, start(false), 100U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  for (i = 0U; i < 4U; ++i) {
    CHECK(h1_v2_rx_runtime_observe(&r, &f, 110U + i));
  }
  p = r.queue[r.head];
  CHECK(!h1_v2_rx_runtime_observe(&r, &f, 115U));
  CHECK(r.failure == H1_V2_RX_FAILURE_CAPACITY && r.state == H1_V2_FAILED &&
        r.count == 4U && r.next_sequence == 4U && r.omitted_observations == 1U);
  CHECK(memcmp(&p, &r.queue[r.head], sizeof(p)) == 0);
  CHECK(receive(&r, start(true), 120U) == H1_V2_RX_INVALID);
  CHECK(r.state == H1_V2_FAILED && r.capture_epoch == 1U);
  init(&r);
  memset(&s, 0, sizeof(s));
  CHECK(receive(&r, start(false), 100U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(!h1_v2_rx_runtime_observe(&r, &f, 99U));
  CHECK(r.failure == H1_V2_RX_FAILURE_CLOCK);
  init(&r);
  r.next_sequence = UINT64_MAX;
  CHECK(receive(&r, start(false), 100U) == H1_V2_RX_PREPARED);
  CHECK(r.capture_epoch == 0U);
  CHECK(h1_gateway_v2_payload_decode(&r.reply, &reply) == H1_V2_PAYLOAD_OK);
  CHECK(reply.body.refused.reason == H1_V2_REFUSAL_EXHAUSTED);
  init(&r);
  r.capture_epoch = UINT64_MAX;
  changed = start(false);
  changed.body.proposal.predecessor_epoch = UINT64_MAX;
  CHECK(receive(&r, changed, 100U) == H1_V2_RX_PREPARED);
  CHECK(r.capture_epoch == UINT64_MAX);
  CHECK(h1_gateway_v2_payload_decode(&r.reply, &reply) == H1_V2_PAYLOAD_OK);
  CHECK(reply.body.refused.reason == H1_V2_REFUSAL_EXHAUSTED);
  init(&r);
  memset(&s, 0, sizeof(s));
  CHECK(receive(&r, start(false), 100U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  r.next_sequence = UINT64_MAX - 1U;
  CHECK(h1_v2_rx_runtime_observe(&r, &f, 110U));
  CHECK(!h1_v2_rx_runtime_observe(&r, &f, 111U));
  CHECK(r.failure == H1_V2_RX_FAILURE_SEQUENCE &&
        r.next_sequence == UINT64_MAX && r.count == 1U);
  /* Closed Stop replay cannot affect a newer active capture. */
  init(&r);
  memset(&s, 0, sizeof(s));
  CHECK(receive(&r, start(false), 100U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(receive(&r, stop(false), 110U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(receive(&r, start(true), 120U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(receive(&r, stop(false), 130U) == H1_V2_RX_PREPARED);
  CHECK(r.state == H1_V2_CAPTURING);
  flush(&r, &s);
  CHECK(r.capture_epoch == 2U && r.state == H1_V2_CAPTURING);
  changed = start(true);
  changed.body.proposal.predecessor_epoch = 2U;
  CHECK(receive(&r, changed, 140U) == H1_V2_RX_PREPARED);
  CHECK(r.capture_epoch == 2U);
  CHECK(h1_gateway_v2_payload_decode(&r.reply, &reply) == H1_V2_PAYLOAD_OK);
  CHECK(reply.body.refused.reason == H1_V2_REFUSAL_MALFORMED);
  flush(&r, &s);
  changed.request_id = 101U;
  CHECK(receive(&r, changed, 150U) == H1_V2_RX_PREPARED);
  CHECK(h1_gateway_v2_payload_decode(&r.reply, &reply) == H1_V2_PAYLOAD_OK);
  CHECK(reply.body.refused.reason == H1_V2_REFUSAL_STALE);
}
static void failed_transition_writes(void) {
  unsigned closing, cut, zero, index;
  for (closing = 0U; closing < 2U; ++closing) {
    for (cut = 0U; cut < 3U; ++cut) {
      for (zero = 0U; zero < 2U; ++zero) {
        h1_v2_rx_runtime_t r;
        sink_t s = {0};
        h1_can_frame_t f = frame();
        size_t calls;
        init(&r);
        CHECK(receive(&r, start(false), 100U) == H1_V2_RX_PREPARED);
        flush(&r, &s);
        CHECK(h1_v2_rx_runtime_observe(&r, &f, 110U));
        CHECK(h1_v2_rx_runtime_observe(&r, &f, 120U));
        CHECK(receive(&r, closing ? stop(false) : start(true), 200U) ==
              H1_V2_RX_PREPARED);
        for (index = 0U; index < cut; ++index) {
          CHECK(h1_v2_rx_runtime_write_next(&r, write_bytes, &s) ==
                H1_V2_RX_WRITE_COMPLETE);
        }
        s.short_write = true;
        s.zero_write = zero != 0U;
        CHECK(h1_v2_rx_runtime_write_next(&r, write_bytes, &s) ==
              H1_V2_RX_WRITE_FAILED);
        CHECK(r.state == H1_V2_FAILED && r.failure == H1_V2_RX_FAILURE_WRITE &&
              r.reply_pending);
        CHECK(r.count == 2U - cut && r.next_sequence == 2U);
        calls = s.count;
        CHECK(h1_v2_rx_runtime_write_next(&r, write_bytes, &s) ==
              H1_V2_RX_WRITE_FAILED);
        CHECK(s.count == calls);
      }
    }
  }
}
int main(void) {
  {
    h1_v2_rx_runtime_t r;
    sink_t s = {0};
    init(&r);
    CHECK(receive(&r, start(false), 100U) == H1_V2_RX_PREPARED);
    CHECK(h1_v2_rx_runtime_source_failed(&r));
    CHECK(r.state == H1_V2_FAILED && r.failure == H1_V2_RX_FAILURE_SOURCE);
    CHECK(r.reply_pending && h1_v2_rx_runtime_write_next(&r, write_bytes, &s) ==
                                 H1_V2_RX_WRITE_FAILED);
    CHECK(s.count == 0U); /* A source fault cannot publish a clean Ready. */
  }
  failed_transition_writes();
  failure_and_dedup_checks();
  puts("# cansim-gateway-rx-runtime-v2");
  cold();
  warm();
  lost_ready();
  stop_prefix();
  retry_before_stop();
  return 0;
}

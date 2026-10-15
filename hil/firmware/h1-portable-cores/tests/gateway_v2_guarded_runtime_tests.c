#include "h1/gateway_guarded_runtime_v2.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define CHECK(c)                                                               \
  do {                                                                         \
    if (!(c)) {                                                                \
      fprintf(stderr, "line %d: %s\n", __LINE__, #c);                          \
      exit(1);                                                                 \
    }                                                                          \
  } while (0)
typedef struct {
  uint8_t bytes[40][H1_GATEWAY_MAX_FRAMED_BYTES];
  size_t lengths[40], count, enqueues;
  bool short_write, decline;
  h1_v2_guarded_runtime_t *reenter;
} sink_t;
static size_t writer(void *context, const uint8_t *bytes, size_t length) {
  sink_t *s = context;
  CHECK(s->count < 40U);
  memcpy(s->bytes[s->count], bytes, length);
  s->lengths[s->count++] = length;
  return s->short_write ? length - 1U : length;
}
static bool enqueue(void *context, const h1_can_frame_t *frame) {
  sink_t *s = context;
  CHECK(!frame->is_extended && !frame->is_remote &&
        frame->identifier == 0x100U);
  CHECK(frame->dlc == 3U && frame->data[0] == 0xd5U && frame->data[1] == 2U &&
        frame->data[2] == 1U);
  ++s->enqueues;
  if (s->reenter != NULL) {
    CHECK(!h1_v2_guarded_dispatch(s->reenter, 130U, enqueue, s));
    CHECK(!h1_v2_guarded_complete(s->reenter, 1U, false, 0U, 130U));
  }
  return !s->decline;
}
static void flush(h1_v2_guarded_runtime_t *r, sink_t *s) {
  unsigned i;
  for (i = 0U; i < 10U; ++i) {
    h1_v2_rx_write_result_t result = h1_v2_guarded_write_next(r, writer, s);
    if (result == H1_V2_RX_WRITE_IDLE)
      return;
    CHECK(result == H1_V2_RX_WRITE_COMPLETE);
  }
  CHECK(false);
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
static h1_v2_rx_receive_result_t
control(h1_v2_guarded_runtime_t *r, h1_v2_session_message_t m, uint64_t now) {
  h1_gateway_packet_v2_t packet;
  CHECK(h1_gateway_v2_payload_encode(&m, &packet) == H1_V2_PAYLOAD_OK);
  return h1_v2_guarded_receive(r, &packet, now);
}
static h1_v2_tx_request_t request(h1_v2_guarded_runtime_t *r,
                                  h1_v2_tx_operation_t op) {
  h1_v2_tx_request_t q = {0};
  q.request_id =
      op == H1_V2_TX_ARM ? 10U : (op == H1_V2_TX_MOVE_TO ? 11U : 12U);
  q.scope.identity = r->rx.identity;
  q.scope.configuration = r->rx.configuration;
  q.operation = op;
  q.target_ticks = 725U;
  memcpy(q.grant_id, r->authority.grant_id, 16U);
  return q;
}
static h1_v2_rx_receive_result_t tx(h1_v2_guarded_runtime_t *r,
                                    h1_v2_tx_request_t q, uint64_t now) {
  h1_gateway_packet_v2_t p;
  CHECK(h1_gateway_v2_tx_request_encode(&q, &p) == H1_V2_PAYLOAD_OK);
  return h1_v2_guarded_receive(r, &p, now);
}
static h1_v2_session_message_t stop(h1_v2_guarded_runtime_t *r) {
  h1_v2_session_message_t m = {0};
  m.type = H1_GATEWAY_V2_STOP;
  m.request_id = 100U;
  m.body.identity = r->rx.identity;
  return m;
}
static void init(h1_v2_guarded_runtime_t *r, sink_t *s) {
  memset(s, 0, sizeof(*s));
  CHECK(h1_v2_guarded_init(r, 7U, 11U, 500000U));
  CHECK(control(r, start(false), 100U) == H1_V2_RX_PREPARED);
  flush(r, s);
}
static void arm_move(h1_v2_guarded_runtime_t *r, sink_t *s) {
  CHECK(tx(r, request(r, H1_V2_TX_ARM), 110U) == H1_V2_RX_PREPARED);
  CHECK(tx(r, request(r, H1_V2_TX_MOVE_TO), 120U) == H1_V2_RX_PREPARED);
  CHECK(r->intent_pending && s->enqueues == 0U);
}
static void emit(const char *name, const sink_t *s) {
  size_t i, j;
  for (i = 0U; i < s->count; ++i) {
    printf("%s.%zu ", name, i);
    for (j = 0U; j < s->lengths[i]; ++j)
      printf("%02x", s->bytes[i][j]);
    putchar('\n');
  }
}
static void pending_fence(bool replacement) {
  h1_v2_guarded_runtime_t r;
  sink_t s;
  init(&r, &s);
  arm_move(&r, &s);
  CHECK(control(&r, replacement ? start(true) : stop(&r), 130U) ==
        H1_V2_RX_PREPARED);
  CHECK(!r.intent_pending && !r.authority.armed);
  CHECK(!h1_v2_guarded_dispatch(&r, 140U, enqueue, &s));
  CHECK(s.enqueues == 0U);
  flush(&r, &s);
  CHECK(s.count == 4U);
  emit(replacement ? "replace" : "cancel", &s);
}
static void accepted_stop(bool uncertain) {
  h1_v2_guarded_runtime_t r;
  sink_t s;
  h1_v2_session_message_t m;
  init(&r, &s);
  arm_move(&r, &s);
  s.reenter = &r;
  CHECK(h1_v2_guarded_dispatch(&r, 130U, enqueue, &s));
  CHECK(s.enqueues == 1U && r.controller_live);
  flush(&r, &s);
  CHECK(control(&r, start(true), 140U) == H1_V2_RX_PREPARED);
  CHECK(r.rx.capture_epoch == 1U && r.controller_live);
  flush(&r, &s);
  m = stop(&r);
  CHECK(control(&r, m, 150U) == H1_V2_RX_PREPARED);
  CHECK(r.stop_pending && r.rx.state == H1_V2_STOPPING && !r.authority.armed);
  CHECK(control(&r, m, 151U) == H1_V2_RX_DUPLICATE_PENDING);
  CHECK(control(&r, start(true), 152U) == H1_V2_RX_BUSY);
  CHECK(!h1_v2_guarded_complete(&r, 2U, false, 0U, 155U));
  flush(&r, &s);
  CHECK(r.rx.state == H1_V2_STOPPING);
  if (uncertain) {
    CHECK(h1_v2_guarded_complete(&r, 1U, true, 0U, 160U));
    CHECK(r.controller_live && r.stop_pending);
    flush(&r, &s);
    CHECK(r.rx.state == H1_V2_STOPPING);
  }
  CHECK(h1_v2_guarded_complete(&r, 1U, false, 0U, 170U));
  CHECK(!r.controller_live && !r.stop_pending);
  flush(&r, &s);
  CHECK(r.rx.state == H1_V2_STOPPED);
  CHECK(!h1_v2_guarded_complete(&r, 1U, false, 0U, 180U));
  emit(uncertain ? "unknown" : "terminal", &s);
}
static void guards(void) {
  h1_v2_guarded_runtime_t r;
  sink_t s;
  h1_v2_tx_request_t q;
  h1_gateway_packet_v2_t p;
  init(&r, &s);
  arm_move(&r, &s);
  CHECK(!h1_v2_guarded_dispatch(&r, 30000110U, enqueue, &s));
  CHECK(!r.intent_pending && s.enqueues == 0U);
  flush(&r, &s);
  emit("expired", &s);
  init(&r, &s);
  arm_move(&r, &s);
  CHECK(tx(&r, request(&r, H1_V2_TX_DISARM), 125U) == H1_V2_RX_PREPARED);
  CHECK(!h1_v2_guarded_dispatch(&r, 130U, enqueue, &s));
  CHECK(s.enqueues == 0U);
  flush(&r, &s);
  emit("disarm", &s);
  init(&r, &s);
  arm_move(&r, &s);
  s.decline = true;
  CHECK(!h1_v2_guarded_dispatch(&r, 130U, enqueue, &s));
  CHECK(!h1_v2_guarded_dispatch(&r, 131U, enqueue, &s));
  CHECK(s.enqueues == 1U && !r.controller_live);
  flush(&r, &s);
  emit("declined", &s);
  init(&r, &s);
  q = request(&r, H1_V2_TX_ARM);
  q.scope.configuration = 12U;
  CHECK(tx(&r, q, 110U) == H1_V2_RX_PREPARED);
  CHECK(!r.authority.armed);
  flush(&r, &s);
  emit("stale", &s);
  init(&r, &s);
  arm_move(&r, &s);
  q = request(&r, H1_V2_TX_MOVE_TO);
  CHECK(h1_gateway_v2_tx_request_encode(&q, &p) == H1_V2_PAYLOAD_OK);
  p.payload[p.payload_length - 1U] = 0U;
  CHECK(h1_v2_guarded_receive(&r, &p, 125U) == H1_V2_RX_INVALID);
  CHECK(r.intent_pending && s.enqueues == 0U);
  s.short_write = true;
  CHECK(h1_v2_guarded_write_next(&r, writer, &s) == H1_V2_RX_WRITE_FAILED);
  CHECK(!h1_v2_guarded_dispatch(&r, 130U, enqueue, &s));
  CHECK(s.enqueues == 0U && r.rx.state == H1_V2_FAILED && !r.authority.armed);
}
static void transition_near_misses(void) {
  h1_v2_guarded_runtime_t r;
  sink_t s;
  h1_v2_session_message_t m;
  h1_v2_tx_request_t q;
  h1_gateway_packet_v2_t reply;
  h1_v2_session_message_t decoded;
  init(&r, &s);
  arm_move(&r, &s);
  CHECK(h1_v2_guarded_dispatch(&r, 130U, enqueue, &s));
  flush(&r, &s);
  /* An active exact Start retry is discovery of the immutable receipt, not
   * replacement, even when the controller has accepted a command. */
  CHECK(control(&r, start(false), 140U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(h1_gateway_v2_decode(s.bytes[s.count - 1U], s.lengths[s.count - 1U],
                             &reply) == H1_GATEWAY_PACKET_OK);
  CHECK(h1_gateway_v2_payload_decode(&reply, &decoded) == H1_V2_PAYLOAD_OK);
  CHECK(decoded.type == H1_GATEWAY_V2_READY &&
        decoded.body.ready.next_sequence == 0U);
  CHECK(r.controller_live && r.authority.armed);
  /* Unknown blocks new grants/targets, but explicit grant invalidation stays
   * available and cannot retire controller work. */
  q = request(&r, H1_V2_TX_DISARM);
  CHECK(h1_v2_guarded_complete(&r, 1U, true, 0U, 150U));
  flush(&r, &s);
  CHECK(tx(&r, q, 160U) == H1_V2_RX_PREPARED);
  CHECK(r.controller_live && !r.authority.armed);
  flush(&r, &s);
  CHECK(h1_gateway_v2_decode(s.bytes[s.count - 1U], s.lengths[s.count - 1U],
                             &reply) == H1_GATEWAY_PACKET_OK);
  {
    h1_v2_tx_result_t v;
    CHECK(h1_gateway_v2_tx_result_decode(&reply, &v) == H1_V2_PAYLOAD_OK);
    CHECK(v.kind == H1_V2_TX_RESULT_DISARMED);
  }
  CHECK(control(&r, start(true), 170U) == H1_V2_RX_PREPARED);
  CHECK(r.controller_live && r.rx.capture_epoch == 1U);
  flush(&r, &s);
  CHECK(h1_v2_guarded_complete(&r, 1U, false, 0U, 180U));
  flush(&r, &s);
  CHECK(!r.controller_live && r.uncertain && !r.authority.armed);
  CHECK(control(&r, start(true), 200U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(r.rx.capture_epoch == 2U && !r.uncertain && !r.authority.armed);
  init(&r, &s);
  arm_move(&r, &s);
  m = start(true);
  m.body.proposal.predecessor_epoch = 9U;
  CHECK(control(&r, m, 130U) == H1_V2_RX_PREPARED);
  CHECK(r.intent_pending && r.authority.armed && r.rx.capture_epoch == 1U);
  flush(&r, &s);
  CHECK(h1_v2_guarded_dispatch(&r, 140U, enqueue, &s));
  CHECK(s.enqueues == 1U);
  init(&r, &s);
  arm_move(&r, &s);
  CHECK(control(&r, start(true), 99U) == H1_V2_RX_INVALID);
  CHECK(r.rx.state == H1_V2_FAILED && !r.authority.armed);
}
static void mixed_evidence(void) {
  h1_v2_guarded_runtime_t r;
  sink_t s;
  h1_can_frame_t f = {0};
  f.identifier = 0x101U;
  f.dlc = 2U;
  f.data[0] = 0x55U;
  f.data[1] = 0xaaU;
  init(&r, &s);
  CHECK(tx(&r, request(&r, H1_V2_TX_ARM), 110U) == H1_V2_RX_PREPARED);
  CHECK(h1_v2_guarded_observe(&r, &f, 115U));
  CHECK(tx(&r, request(&r, H1_V2_TX_MOVE_TO), 120U) == H1_V2_RX_PREPARED);
  CHECK(h1_v2_guarded_dispatch(&r, 130U, enqueue, &s));
  CHECK(h1_v2_guarded_observe(&r, &f, 140U));
  flush(&r, &s);
  CHECK(h1_v2_guarded_complete(&r, 1U, false, 0U, 150U));
  CHECK(tx(&r, request(&r, H1_V2_TX_DISARM), 160U) == H1_V2_RX_PREPARED);
  CHECK(control(&r, stop(&r), 170U) == H1_V2_RX_PREPARED);
  flush(&r, &s);
  CHECK(r.rx.state == H1_V2_STOPPED && r.rx.next_sequence == 6U &&
        s.count == 8U);
  emit("mixed", &s);
}
static void capacity_and_failure(void) {
  h1_v2_guarded_runtime_t r;
  sink_t s;
  h1_can_frame_t f = {0};
  h1_v2_tx_request_t accepted;
  unsigned i;
  f.identifier = 0x101U;
  init(&r, &s);
  arm_move(&r, &s);
  CHECK(h1_v2_guarded_observe(&r, &f, 121U));
  CHECK(h1_v2_guarded_observe(&r, &f, 122U));
  CHECK(!h1_v2_guarded_dispatch(&r, 130U, enqueue, &s));
  CHECK(s.enqueues == 0U && r.rx.failure == H1_V2_RX_FAILURE_CAPACITY &&
        r.intent_pending && !r.authority.armed);
  init(&r, &s);
  arm_move(&r, &s);
  r.rx.next_sequence = UINT64_MAX - 1U;
  CHECK(!h1_v2_guarded_dispatch(&r, 130U, enqueue, &s));
  CHECK(s.enqueues == 0U && r.rx.failure == H1_V2_RX_FAILURE_SEQUENCE);
  init(&r, &s);
  arm_move(&r, &s);
  r.next_tx_id = UINT64_MAX;
  CHECK(!h1_v2_guarded_dispatch(&r, 130U, enqueue, &s));
  CHECK(s.enqueues == 0U && r.rx.failure == H1_V2_RX_FAILURE_SEQUENCE);
  init(&r, &s);
  r.next_grant = UINT64_MAX;
  CHECK(tx(&r, request(&r, H1_V2_TX_ARM), 110U) == H1_V2_RX_INVALID);
  CHECK(!r.authority.armed && r.rx.state == H1_V2_FAILED);
  init(&r, &s);
  CHECK(tx(&r, request(&r, H1_V2_TX_ARM), UINT64_MAX - 1U) == H1_V2_RX_INVALID);
  CHECK(!r.authority.armed && r.rx.state == H1_V2_FAILED);
  // After irreversible acceptance, both write failure and a full terminal
  // outbox retain the exact work record and pending Stop, never "canceled".
  for (i = 0U; i < 2U; ++i) {
    init(&r, &s);
    arm_move(&r, &s);
    CHECK(h1_v2_guarded_dispatch(&r, 130U, enqueue, &s));
    accepted = r.accepted;
    if (i == 1U) {
      flush(&r, &s);
      CHECK(h1_v2_guarded_observe(&r, &f, 140U));
      CHECK(h1_v2_guarded_observe(&r, &f, 141U));
      CHECK(h1_v2_guarded_observe(&r, &f, 142U));
      CHECK(h1_v2_guarded_observe(&r, &f, 143U));
    }
    CHECK(control(&r, stop(&r), 150U) == H1_V2_RX_PREPARED);
    if (i == 0U) {
      s.short_write = true;
      CHECK(h1_v2_guarded_write_next(&r, writer, &s) == H1_V2_RX_WRITE_FAILED);
    } else
      CHECK(!h1_v2_guarded_complete(&r, 1U, false, 0U, 160U));
    CHECK(r.controller_live && r.controller_tx_id == 1U && r.stop_pending);
    CHECK(memcmp(&r.accepted, &accepted, sizeof(accepted)) == 0);
    CHECK(r.rx.state == H1_V2_FAILED && !r.authority.armed);
    CHECK(!h1_v2_guarded_dispatch(&r, 170U, enqueue, &s) && s.enqueues == 1U);
  }
  init(&r, &s);
  arm_move(&r, &s);
  CHECK(tx(&r, request(&r, H1_V2_TX_MOVE_TO), 125U) == H1_V2_RX_PREPARED);
  CHECK(r.intent_pending);
  CHECK(h1_v2_guarded_dispatch(&r, 130U, enqueue, &s));
  CHECK(!h1_v2_guarded_dispatch(&r, 131U, enqueue, &s) && s.enqueues == 1U);
}
static void expiry_cannot_orphan_pending_intent(void) {
  h1_v2_guarded_runtime_t r;
  sink_t s;
  h1_v2_tx_request_t a, b;
  h1_gateway_packet_v2_t p;
  h1_v2_tx_result_t v;
  init(&r, &s);
  arm_move(&r, &s);
  a = r.intent;
  flush(&r, &s);
  b = request(&r, H1_V2_TX_MOVE_TO);
  b.request_id = 12U;
  CHECK(tx(&r, b, 30000110U) == H1_V2_RX_PREPARED);
  // Both the original pending command and the triggering expired ingress
  // need their own outcome before a new grant can replace either context.
  CHECK(!r.intent_pending && !r.authority.armed && r.rx.count == 2U);
  flush(&r, &s);
  CHECK(h1_gateway_v2_decode(s.bytes[2], s.lengths[2], &p) ==
        H1_GATEWAY_PACKET_OK);
  CHECK(h1_gateway_v2_tx_result_decode(&p, &v) == H1_V2_PAYLOAD_OK);
  CHECK(v.kind == H1_V2_TX_RESULT_REJECTED && v.request_id == a.request_id &&
        v.body.rejected.reason == H1_V2_TX_EXPIRED);
  CHECK(tx(&r, request(&r, H1_V2_TX_ARM), 30000120U) == H1_V2_RX_PREPARED);
  b = request(&r, H1_V2_TX_MOVE_TO);
  b.request_id = 20U;
  CHECK(tx(&r, b, 30000130U) == H1_V2_RX_PREPARED);
  CHECK(r.intent_pending && r.intent.request_id == 20U && s.enqueues == 0U);
}
static void transition_reserves_cancellation_before_mutation(void) {
  h1_v2_guarded_runtime_t r;
  sink_t s;
  h1_v2_session_message_t m;
  h1_v2_tx_request_t original;
  unsigned full, i;
  h1_can_frame_t f = {0};
  f.identifier = 0x101U;
  for (full = 0U; full < 2U; ++full) {
    init(&r, &s);
    arm_move(&r, &s);
    original = r.intent;
    if (full == 0U)
      r.rx.next_sequence = UINT64_MAX - 1U;
    else
      for (i = 0U; i < 3U; ++i)
        CHECK(h1_v2_guarded_observe(&r, &f, 121U + i));
    CHECK(control(&r, start(true), 130U) == H1_V2_RX_PREPARED);
    CHECK(r.rx.state == H1_V2_CAPTURING && r.authority.armed &&
          r.intent_pending && r.rx.capture_epoch == 1U);
    CHECK(memcmp(&r.intent, &original, sizeof(original)) == 0);
    CHECK(h1_gateway_v2_payload_decode(&r.rx.reply, &m) == H1_V2_PAYLOAD_OK);
    CHECK(m.type == H1_GATEWAY_V2_REFUSED &&
          m.body.refused.reason ==
              (full ? H1_V2_REFUSAL_CAPACITY : H1_V2_REFUSAL_EXHAUSTED));
  }
}
int main(void) {
  puts("# cansim-gateway-guarded-runtime-v2");
  pending_fence(false);
  pending_fence(true);
  accepted_stop(false);
  accepted_stop(true);
  guards();
  transition_near_misses();
  mixed_evidence();
  capacity_and_failure();
  expiry_cannot_orphan_pending_intent();
  transition_reserves_cancellation_before_mutation();
  return 0;
}

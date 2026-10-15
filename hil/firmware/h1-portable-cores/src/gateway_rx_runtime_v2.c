#include "h1/gateway_rx_runtime_v2.h"
#include "gateway_runtime_v2_internal.h"
#include <string.h>

static void fail(h1_v2_rx_runtime_t *r, h1_v2_rx_failure_t failure) {
  if (r->failure == H1_V2_RX_FAILURE_NONE) {
    r->failure = failure;
  }
  r->state = H1_V2_FAILED; /* Never clear queues/receipts or retry to green. */
}
static bool identity_equal(h1_v2_identity_t a, h1_v2_identity_t b) {
  return a.boot == b.boot && a.capture_epoch == b.capture_epoch &&
         memcmp(a.nonce, b.nonce, 16U) == 0;
}
bool h1_v2_rx_runtime_source_failed(h1_v2_rx_runtime_t *r) {
  if (r == NULL || r->writing) return false;
  fail(r, H1_V2_RX_FAILURE_SOURCE);
  return true;
}
static bool proposal_equal(h1_v2_proposal_t a, h1_v2_proposal_t b) {
  return a.boot == b.boot && a.predecessor_epoch == b.predecessor_epoch &&
         memcmp(a.nonce, b.nonce, 16U) == 0;
}
static bool advance_clock(h1_v2_rx_runtime_t *r, uint64_t now) {
  if (r->have_clock && now < r->last_time_us) {
    fail(r, H1_V2_RX_FAILURE_CLOCK);
    return false;
  }
  r->last_time_us = now;
  r->have_clock = true;
  return true;
}
static h1_v2_rx_receive_result_t prepare(h1_v2_rx_runtime_t *r,
                                         h1_v2_session_message_t message,
                                         uint8_t effect) {
  h1_gateway_packet_v2_t p;
  if (h1_gateway_v2_payload_encode(&message, &p) != H1_V2_PAYLOAD_OK) {
    return H1_V2_RX_INVALID;
  }
  r->reply = p;
  r->pending_message = message;
  r->reply_effect = effect;
  /* Newer observations cannot starve a passive report/immutable retry. */
  r->reply_prefix_remaining = r->count;
  r->reply_pending = true;
  return H1_V2_RX_PREPARED;
}
static h1_v2_rx_receive_result_t refuse(h1_v2_rx_runtime_t *r,
                                        const h1_v2_session_message_t *request,
                                        h1_v2_refusal_reason_t reason) {
  h1_v2_session_message_t m = {0};
  m.type = H1_GATEWAY_V2_REFUSED;
  m.request_id = request->request_id;
  m.body.refused.operation = request->type;
  m.body.refused.reason = reason;
  if (request->type == H1_GATEWAY_V2_START) {
    m.body.refused.context = H1_V2_CONTEXT_PROPOSAL;
    m.body.refused.value.proposal = request->body.proposal;
  } else if (request->type == H1_GATEWAY_V2_STOP) {
    m.body.refused.context = H1_V2_CONTEXT_IDENTITY;
    m.body.refused.value.identity = request->body.identity;
  }
  return prepare(r, m, 0U);
}
void h1_v2_runtime_fail(h1_v2_rx_runtime_t *r, h1_v2_rx_failure_t reason) {
  fail(r, reason);
}
h1_v2_rx_receive_result_t h1_v2_runtime_prepare(h1_v2_rx_runtime_t *r,
                                                h1_v2_session_message_t m,
                                                uint8_t effect) {
  if (r->reply_pending || r->writing || r->state == H1_V2_FAILED)
    return H1_V2_RX_BUSY;
  return prepare(r, m, effect);
}
h1_v2_rx_receive_result_t h1_v2_runtime_refuse(h1_v2_rx_runtime_t *r,
                                               const h1_v2_session_message_t *m,
                                               h1_v2_refusal_reason_t reason) {
  if (r->reply_pending || r->writing || r->state == H1_V2_FAILED)
    return H1_V2_RX_BUSY;
  return refuse(r, m, reason);
}
bool h1_v2_runtime_append(h1_v2_rx_runtime_t *r,
                          const h1_gateway_packet_v2_t *p, uint64_t now) {
  size_t tail;
  if (r->writing || (r->state != H1_V2_CAPTURING && r->state != H1_V2_STOPPING))
    return false;
  if (!advance_clock(r, now)) return false;
  if (r->count == H1_V2_RX_QUEUE_CAPACITY) {
    fail(r, H1_V2_RX_FAILURE_CAPACITY);
    return false;
  }
  if (r->next_sequence == UINT64_MAX) {
    fail(r, H1_V2_RX_FAILURE_SEQUENCE);
    return false;
  }
  tail = (r->head + r->count) % H1_V2_RX_QUEUE_CAPACITY;
  r->queue[tail] = *p;
  ++r->count;
  ++r->next_sequence;
  return true;
}
bool h1_v2_rx_runtime_init(h1_v2_rx_runtime_t *r, uint64_t boot,
                           uint64_t configuration, uint32_t bitrate) {
  if (r == NULL) {
    return false;
  }
  memset(r, 0, sizeof(*r));
  h1_gateway_v2_stream_init(&r->stream);
  r->boot = boot;
  r->configuration = configuration;
  r->nominal_bitrate_bps = bitrate;
  if (bitrate == 0U) {
    fail(r, H1_V2_RX_FAILURE_CONFIG);
    return false;
  }
  return true;
}
h1_v2_rx_receive_result_t
h1_v2_rx_runtime_receive(h1_v2_rx_runtime_t *r,
                         const h1_gateway_packet_v2_t *packet, uint64_t now) {
  h1_v2_session_message_t request, m = {0};
  if (r == NULL || packet == NULL) {
    return H1_V2_RX_INVALID;
  }
  if (r->writing) {
    return H1_V2_RX_BUSY;
  }
  if (r->state == H1_V2_FAILED ||
      h1_gateway_v2_payload_decode(packet, &request) != H1_V2_PAYLOAD_OK) {
    return H1_V2_RX_INVALID;
  }
  if (r->reply_pending) {
    if (request.request_id == r->pending_message.request_id &&
        ((request.type == H1_GATEWAY_V2_START &&
          r->pending_message.type == H1_GATEWAY_V2_READY &&
          proposal_equal(request.body.proposal,
                         r->pending_message.body.ready.proposal)) ||
         (request.type == H1_GATEWAY_V2_STOP &&
          r->pending_message.type == H1_GATEWAY_V2_STOPPED &&
          identity_equal(request.body.identity,
                         r->pending_message.body.stopped.identity)))) {
      return H1_V2_RX_DUPLICATE_PENDING;
    }
    return H1_V2_RX_BUSY; /* Slot is reserved; never overwrite its receipt. */
  }
  m.request_id = request.request_id;
  if (request.type == H1_GATEWAY_V2_DISCOVER) {
    m.type = H1_GATEWAY_V2_DISCOVERY_REPORT;
    m.body.report.boot = r->boot;
    m.body.report.configuration = r->configuration;
    m.body.report.capture_epoch = r->capture_epoch;
    m.body.report.state = r->state;
    m.body.report.nominal_bitrate_bps = r->nominal_bitrate_bps;
    return prepare(r, m, 0U);
  }
  if (request.type == H1_GATEWAY_V2_START) {
    h1_v2_proposal_t p = request.body.proposal;
    if (r->have_ready && request.request_id == r->cached_ready.request_id &&
        p.boot == r->cached_ready.body.ready.proposal.boot &&
        memcmp(p.nonce, r->cached_ready.body.ready.proposal.nonce, 16U) == 0) {
      if (!proposal_equal(p, r->cached_ready.body.ready.proposal)) {
        return refuse(r, &request, H1_V2_REFUSAL_MALFORMED);
      }
      if (r->state == H1_V2_CAPTURING) {
        return prepare(r, r->cached_ready, 0U);
      }
      return refuse(r, &request, H1_V2_REFUSAL_STALE);
    }
    if (p.boot != r->boot || p.predecessor_epoch != r->capture_epoch ||
        (r->capture_epoch != 0U &&
         memcmp(p.nonce, r->identity.nonce, 16U) == 0)) {
      return refuse(r, &request, H1_V2_REFUSAL_STALE);
    }
    if (r->capture_epoch == UINT64_MAX || r->next_sequence == UINT64_MAX) {
      return refuse(r, &request, H1_V2_REFUSAL_EXHAUSTED);
    }
    m.type = H1_GATEWAY_V2_READY;
    m.body.ready.proposal = p;
    m.body.ready.capture_epoch = r->capture_epoch + 1U;
    m.body.ready.configuration = r->configuration;
    m.body.ready.next_sequence = r->next_sequence;
    m.body.ready.device_time_us = now;
    m.body.ready.nominal_bitrate_bps = r->nominal_bitrate_bps;
    /* Validate/reserve reply capacity before mutating capture identity. */
    if (!advance_clock(r, now)) {
      return H1_V2_RX_INVALID;
    }
    if (prepare(r, m, 1U) != H1_V2_RX_PREPARED) {
      fail(r, H1_V2_RX_FAILURE_CAPACITY);
      return H1_V2_RX_INVALID;
    }
    r->capture_epoch = m.body.ready.capture_epoch;
    r->identity.boot = r->boot;
    r->identity.capture_epoch = r->capture_epoch;
    memcpy(r->identity.nonce, p.nonce, 16U);
    r->state = H1_V2_STARTING;
    return H1_V2_RX_PREPARED;
  }
  if (request.type == H1_GATEWAY_V2_STOP) {
    if (r->have_stopped && request.request_id == r->cached_stopped.request_id &&
        identity_equal(request.body.identity,
                       r->cached_stopped.body.stopped.identity)) {
      return prepare(r, r->cached_stopped, 0U);
    }
    if (r->state != H1_V2_CAPTURING ||
        !identity_equal(request.body.identity, r->identity)) {
      return refuse(r, &request, H1_V2_REFUSAL_STALE);
    }
    m.type = H1_GATEWAY_V2_STOPPED;
    m.body.stopped.identity = r->identity;
    m.body.stopped.next_sequence = r->next_sequence;
    m.body.stopped.device_time_us = now;
    m.body.stopped.disposition = H1_V2_TX_NONE;
    if (!advance_clock(r, now)) {
      return H1_V2_RX_INVALID;
    }
    if (prepare(r, m, 2U) != H1_V2_RX_PREPARED) {
      fail(r, H1_V2_RX_FAILURE_CAPACITY);
      return H1_V2_RX_INVALID;
    }
    r->state = H1_V2_STOPPING;
    return H1_V2_RX_PREPARED;
  }
  return H1_V2_RX_INVALID; /* No TX admission or accidental legacy fallback. */
}
h1_v2_rx_receive_result_t h1_v2_rx_runtime_receive_byte(h1_v2_rx_runtime_t *r,
                                                        uint8_t byte,
                                                        uint64_t now) {
  h1_gateway_packet_v2_t packet;
  h1_gateway_packet_result_t error;
  h1_gateway_packet_stream_result_t result;
  if (r == NULL || r->state == H1_V2_FAILED) {
    return H1_V2_RX_INVALID;
  }
  if (r->writing) {
    return H1_V2_RX_BUSY;
  }
  result = h1_gateway_v2_stream_push(&r->stream, byte, &packet, &error);
  if (result == H1_GATEWAY_STREAM_NO_PACKET) {
    return H1_V2_RX_WAITING;
  }
  if (result != H1_GATEWAY_STREAM_PACKET) {
    return H1_V2_RX_INVALID;
  }
  return h1_v2_rx_runtime_receive(r, &packet, now);
}
bool h1_v2_rx_runtime_observe(h1_v2_rx_runtime_t *r,
                              const h1_can_frame_t *frame, uint64_t now) {
  h1_v2_evidence_t value = {0};
  h1_gateway_packet_v2_t p;
  if (r == NULL || frame == NULL || r->writing || r->state != H1_V2_CAPTURING) {
    return false;
  }
  value.metadata.identity = r->identity;
  value.metadata.configuration = r->configuration;
  value.metadata.stream_sequence = r->next_sequence;
  value.metadata.device_time_us = now;
  value.kind = H1_V2_EVIDENCE_FRAME;
  value.body.observation.capture_point = H1_V2_CAPTURE_BUS;
  value.body.observation.frame = *frame;
  if (h1_gateway_v2_evidence_encode(&value, &p) != H1_V2_PAYLOAD_OK) {
    return false;
  }
  if (!h1_v2_runtime_append(r, &p, now)) {
    r->omitted_observations = 1U;
    return false;
  }
  return true;
}
h1_v2_rx_write_result_t
h1_v2_rx_runtime_write_next(h1_v2_rx_runtime_t *r,
                            h1_v2_rx_write_fn write_bytes, void *context) {
  h1_gateway_packet_v2_t *p;
  uint8_t bytes[H1_GATEWAY_MAX_FRAMED_BYTES];
  size_t length, accepted;
  bool reply;
  if (r == NULL) {
    return H1_V2_RX_WRITE_FAILED;
  }
  if (r->writing) {
    return H1_V2_RX_WRITE_BUSY;
  }
  if (r->state == H1_V2_FAILED) {
    return H1_V2_RX_WRITE_FAILED;
  }
  reply = r->reply_pending && r->reply_prefix_remaining == 0U;
  if (!reply && r->count == 0U) {
    return H1_V2_RX_WRITE_IDLE;
  }
  p = reply ? &r->reply : &r->queue[r->head];
  if (write_bytes == NULL ||
      h1_gateway_v2_encode(p, bytes, sizeof(bytes), &length) !=
          H1_GATEWAY_PACKET_OK) {
    fail(r, H1_V2_RX_FAILURE_WRITE);
    return H1_V2_RX_WRITE_FAILED;
  }
  r->writing = true;
  accepted = write_bytes(context, bytes, length);
  r->writing = false;
  if (accepted != length) {
    fail(r, H1_V2_RX_FAILURE_WRITE);
    return H1_V2_RX_WRITE_FAILED;
  }
  if (reply) {
    /* Full local write is the activation gate, never proof of peer receipt. */
    if (r->reply_effect == 1U) {
      r->cached_ready = r->pending_message;
      r->have_ready = true;
      r->state = H1_V2_CAPTURING;
    } else if (r->reply_effect == 2U) {
      r->cached_stopped = r->pending_message;
      r->have_stopped = true;
      r->state = H1_V2_STOPPED;
    }
    r->reply_pending = false;
    r->reply_effect = 0U;
  } else {
    r->head = (r->head + 1U) % H1_V2_RX_QUEUE_CAPACITY;
    --r->count;
    if (r->reply_pending && r->reply_prefix_remaining != 0U) {
      --r->reply_prefix_remaining;
    }
  }
  return H1_V2_RX_WRITE_COMPLETE;
}

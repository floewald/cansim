#include "h1/gateway_guarded_runtime_v2.h"
#include "gateway_runtime_v2_internal.h"
#include <string.h>
enum { LEASE_US = 30U * 1000U * 1000U };
static bool identity_equal(h1_v2_identity_t a, h1_v2_identity_t b) {
  return a.boot == b.boot && a.capture_epoch == b.capture_epoch &&
         memcmp(a.nonce, b.nonce, 16U) == 0;
}
static bool scope_matches(const h1_v2_guarded_runtime_t *r,
                          h1_v2_tx_scope_t s) {
  return identity_equal(r->rx.identity, s.identity) &&
         r->rx.configuration == s.configuration;
}
static void invalidate(h1_v2_guarded_runtime_t *r) {
  h1_gateway_tx_session_invalidate(&r->authority);
}
bool h1_v2_guarded_source_failed(h1_v2_guarded_runtime_t *r) {
  if (r == NULL || r->busy || r->rx.writing)
    return false;
  const bool first_failure = r->rx.state != H1_V2_FAILED &&
                             r->rx.failure == H1_V2_RX_FAILURE_NONE;
  if (!h1_v2_rx_runtime_source_failed(&r->rx))
    return false;
  invalidate(r);
  if (first_failure) {
    h1_gateway_v2_stream_init(&r->diagnostic_stream);
    /* Never complete a request that began before the failure boundary. An
     * empty parser must still accept the first complete post-fault Discover. */
    r->diagnostic_stream.discarding_until_delimiter =
        r->rx.stream.encoded_length != 0U || r->rx.stream.discarding_until_delimiter;
    r->diagnostic_enabled = true;
  }
  return true;
}
static h1_v2_rx_receive_result_t failed_discover(h1_v2_guarded_runtime_t *r,
                                                const h1_gateway_packet_v2_t *p) {
  h1_v2_session_message_t q, m = {0};
  if (!r->diagnostic_enabled || r->rx.failure != H1_V2_RX_FAILURE_SOURCE ||
      h1_gateway_v2_payload_decode(p, &q) != H1_V2_PAYLOAD_OK ||
      q.type != H1_GATEWAY_V2_DISCOVER)
    return H1_V2_RX_INVALID;
  if (r->diagnostic_pending)
    return H1_V2_RX_BUSY;
  m.type = H1_GATEWAY_V2_DISCOVERY_REPORT;
  m.request_id = q.request_id;
  m.body.report.boot = r->rx.boot;
  m.body.report.configuration = r->rx.configuration;
  m.body.report.capture_epoch = r->rx.capture_epoch;
  m.body.report.state = H1_V2_FAILED;
  m.body.report.nominal_bitrate_bps = r->rx.nominal_bitrate_bps;
  if (h1_gateway_v2_payload_encode(&m, &r->diagnostic_reply) != H1_V2_PAYLOAD_OK) {
    r->diagnostic_enabled = false;
    return H1_V2_RX_INVALID;
  }
  r->diagnostic_pending = true;
  return H1_V2_RX_PREPARED;
}
static h1_v2_rx_receive_result_t receive_rx(h1_v2_guarded_runtime_t *r,
                                            const h1_gateway_packet_v2_t *p,
                                            uint64_t now) {
  h1_v2_rx_receive_result_t code = h1_v2_rx_runtime_receive(&r->rx, p, now);
  if (r->rx.state == H1_V2_FAILED)
    invalidate(r);
  return code;
}
static bool reserve(h1_v2_guarded_runtime_t *r, size_t count, uint64_t now) {
  h1_v2_rx_failure_t failure = H1_V2_RX_FAILURE_NONE;
  if (r->rx.state == H1_V2_FAILED)
    return false;
  if (r->rx.have_clock && now < r->rx.last_time_us)
    failure = H1_V2_RX_FAILURE_CLOCK;
  else if (count > H1_V2_RX_QUEUE_CAPACITY - r->rx.count)
    failure = H1_V2_RX_FAILURE_CAPACITY;
  else if (count > UINT64_MAX - r->rx.next_sequence)
    failure = H1_V2_RX_FAILURE_SEQUENCE;
  if (failure != H1_V2_RX_FAILURE_NONE) {
    h1_v2_runtime_fail(&r->rx, failure);
    invalidate(r);
    return false;
  }
  return true;
}
static bool result(h1_v2_guarded_runtime_t *r, h1_v2_tx_result_t value,
                   uint64_t now) {
  h1_gateway_packet_v2_t p;
  value.metadata.identity = r->rx.identity;
  value.metadata.configuration = r->rx.configuration;
  value.metadata.stream_sequence = r->rx.next_sequence;
  value.metadata.device_time_us = now;
  if (!reserve(r, 1U, now))
    return false;
  if (h1_gateway_v2_tx_result_encode(&value, &p) != H1_V2_PAYLOAD_OK ||
      !h1_v2_runtime_append(&r->rx, &p, now)) {
    h1_v2_runtime_fail(&r->rx, H1_V2_RX_FAILURE_CONFIG);
    invalidate(r);
    return false;
  }
  return true;
}
static bool reject(h1_v2_guarded_runtime_t *r, h1_v2_tx_request_t q,
                   h1_v2_tx_rejection_t why, uint64_t now) {
  h1_v2_tx_result_t v = {0};
  v.request_id = q.request_id;
  v.kind = H1_V2_TX_RESULT_REJECTED;
  v.body.rejected.reason = why;
  v.body.rejected.has_context = true;
  v.body.rejected.scope = q.scope;
  v.body.rejected.operation = q.operation;
  return result(r, v, now);
}
static bool retire_intent(h1_v2_guarded_runtime_t *r,
                          h1_v2_tx_rejection_t reason, uint64_t now) {
  if (!r->intent_pending)
    return true;
  if (!reject(r, r->intent, reason, now))
    return false;
  r->intent_pending = false;
  return true;
}
static bool cancel(h1_v2_guarded_runtime_t *r, uint64_t now) {
  return retire_intent(r, H1_V2_TX_SESSION_FENCED, now);
}
static h1_v2_tx_rejection_t policy_reason(h1_gateway_tx_session_result_t code) {
  switch (code) {
  case H1_GATEWAY_TX_SESSION_REJECTED_EXPIRED:
    return H1_V2_TX_EXPIRED;
  case H1_GATEWAY_TX_SESSION_REJECTED_GRANT_MISMATCH:
    return H1_V2_TX_GRANT_MISMATCH;
  case H1_GATEWAY_TX_SESSION_REJECTED_ALREADY_ADMITTED:
    return H1_V2_TX_CONSUMED;
  case H1_GATEWAY_TX_SESSION_REJECTED_CONTROLLER_QUEUE:
    return H1_V2_TX_QUEUE_UNAVAILABLE;
  case H1_GATEWAY_TX_SESSION_REJECTED_INVALID_CONTROL:
    return H1_V2_TX_INVALID_REQUEST;
  default:
    return H1_V2_TX_NOT_ARMED;
  }
}
bool h1_v2_guarded_init(h1_v2_guarded_runtime_t *r, uint64_t boot,
                        uint64_t configuration, uint32_t bitrate) {
  if (r == NULL)
    return false;
  memset(r, 0, sizeof(*r));
  r->next_grant = 1U;
  r->next_tx_id = 1U;
  if (!h1_v2_rx_runtime_init(&r->rx, boot, configuration, bitrate))
    return false;
  if (bitrate != 500000U) {
    h1_v2_runtime_fail(&r->rx, H1_V2_RX_FAILURE_CONFIG);
    return false;
  }
  return true;
}
static h1_v2_rx_receive_result_t tx_request(h1_v2_guarded_runtime_t *r,
                                            const h1_gateway_packet_v2_t *p,
                                            uint64_t now) {
  h1_v2_tx_request_t q;
  h1_v2_tx_result_t v = {0};
  h1_gateway_tx_control_t control = {0};
  h1_gateway_tx_session_result_t code;
  unsigned i;
  if (h1_gateway_v2_tx_request_decode(p, &q) != H1_V2_PAYLOAD_OK)
    return H1_V2_RX_INVALID;
  if (r->rx.state != H1_V2_CAPTURING)
    return H1_V2_RX_BUSY;
  if (!scope_matches(r, q.scope))
    return reject(r, q, H1_V2_TX_STALE_SCOPE, now) ? H1_V2_RX_PREPARED
                                                   : H1_V2_RX_INVALID;
  if ((r->uncertain && q.operation != H1_V2_TX_DISARM) ||
      (q.operation == H1_V2_TX_ARM && r->controller_live))
    return reject(r, q, H1_V2_TX_CONTROLLER_FAULT, now) ? H1_V2_RX_PREPARED
                                                        : H1_V2_RX_INVALID;
  /* Validate/reserve before mutating the reusable one-use policy. */
  if (!reserve(r,
               r->intent_pending && q.operation != H1_V2_TX_ARM &&
                       (q.operation == H1_V2_TX_DISARM ||
                        now >= r->authority.expires_at_us)
                   ? 2U
                   : 1U,
               now))
    return H1_V2_RX_INVALID;
  v.request_id = q.request_id;
  if (r->uncertain && q.operation == H1_V2_TX_DISARM) {
    // Unknown already invalidated authority. Confirm only this exact revoked
    // token, without making any claim about the still-live controller work.
    if (memcmp(q.grant_id, r->accepted.grant_id, 16U) != 0)
      return reject(r, q, H1_V2_TX_GRANT_MISMATCH, now) ? H1_V2_RX_PREPARED
                                                        : H1_V2_RX_INVALID;
    v.kind = H1_V2_TX_RESULT_DISARMED;
    memcpy(v.body.grant_id, q.grant_id, 16U);
    return result(r, v, now) ? H1_V2_RX_PREPARED : H1_V2_RX_INVALID;
  }
  if (q.operation == H1_V2_TX_ARM) {
    if (r->next_grant == UINT64_MAX || now > UINT64_MAX - LEASE_US) {
      h1_v2_runtime_fail(&r->rx, H1_V2_RX_FAILURE_SEQUENCE);
      invalidate(r);
      return H1_V2_RX_INVALID;
    }
    for (i = 0U; i < 8U; ++i) {
      v.body.grant.grant_id[i] = (uint8_t)(r->next_grant >> (8U * i));
      v.body.grant.grant_id[8U + i] =
          (uint8_t)(r->rx.capture_epoch >> (8U * i));
    }
    v.body.grant.expires_at_us = now + LEASE_US;
    code = h1_gateway_tx_session_arm(&r->authority, v.body.grant.grant_id, now,
                                     v.body.grant.expires_at_us);
    if (code == H1_GATEWAY_TX_SESSION_ARMED) {
      ++r->next_grant;
      v.kind = H1_V2_TX_RESULT_GRANT;
    }
  } else {
    control.kind = q.operation == H1_V2_TX_MOVE_TO
                       ? H1_GATEWAY_TX_CONTROL_MOVE_TO
                       : H1_GATEWAY_TX_CONTROL_DISARM;
    memcpy(control.grant_id, q.grant_id, 16U);
    control.target_ticks = q.target_ticks;
    code = h1_gateway_tx_session_apply(&r->authority, &control, now);
    // The policy may invalidate itself on expiry. Retire the separately owned
    // queued intent too, with its original correlation, before re-arm can
    // permit a later MoveTo to replace it. Reserve both outcomes above.
    if (code == H1_GATEWAY_TX_SESSION_REJECTED_EXPIRED &&
        !retire_intent(r, H1_V2_TX_EXPIRED, now))
      return H1_V2_RX_INVALID;
    if (code == H1_GATEWAY_TX_SESSION_MOVE_TO_ADMITTED) {
      r->intent = q;
      r->intent_pending = true;
      r->rx.last_time_us = now;
      r->rx.have_clock = true;
      return H1_V2_RX_PREPARED; /* Intent is not controller acceptance. */
    }
    if (code == H1_GATEWAY_TX_SESSION_DISARMED) {
      if (!cancel(r, now))
        return H1_V2_RX_INVALID;
      v.kind = H1_V2_TX_RESULT_DISARMED;
      memcpy(v.body.grant_id, q.grant_id, 16U);
    }
  }
  if (v.kind == 0)
    return reject(r, q, policy_reason(code), now) ? H1_V2_RX_PREPARED
                                                  : H1_V2_RX_INVALID;
  return result(r, v, now) ? H1_V2_RX_PREPARED : H1_V2_RX_INVALID;
}
static bool prepare_stopped(h1_v2_guarded_runtime_t *r, uint64_t now) {
  h1_v2_session_message_t m = {0};
  m.type = H1_GATEWAY_V2_STOPPED;
  m.request_id = r->pending_stop.request_id;
  m.body.stopped = r->disposition;
  m.body.stopped.identity = r->rx.identity;
  m.body.stopped.next_sequence = r->rx.next_sequence;
  m.body.stopped.device_time_us = now;
  if (h1_v2_runtime_prepare(&r->rx, m, 2U) != H1_V2_RX_PREPARED)
    return false;
  r->stop_pending = false;
  return true;
}
h1_v2_rx_receive_result_t h1_v2_guarded_receive(h1_v2_guarded_runtime_t *r,
                                                const h1_gateway_packet_v2_t *p,
                                                uint64_t now) {
  h1_v2_session_message_t q;
  h1_v2_rx_runtime_t staged;
  h1_v2_rx_receive_result_t code;
  if (r == NULL || p == NULL)
    return H1_V2_RX_INVALID;
  if (r->busy || r->rx.writing)
    return H1_V2_RX_BUSY;
  if (r->rx.state == H1_V2_FAILED)
    return failed_discover(r, p);
  if (r->stop_pending) {
    if (h1_gateway_v2_payload_decode(p, &q) == H1_V2_PAYLOAD_OK &&
        q.type == H1_GATEWAY_V2_STOP &&
        q.request_id == r->pending_stop.request_id &&
        identity_equal(q.body.identity, r->pending_stop.body.identity))
      return H1_V2_RX_DUPLICATE_PENDING;
    return H1_V2_RX_BUSY;
  }
  if (p->type == H1_GATEWAY_V2_TX_REQUEST)
    return tx_request(r, p, now);
  if (h1_gateway_v2_payload_decode(p, &q) != H1_V2_PAYLOAD_OK)
    return H1_V2_RX_INVALID;
  if (q.type != H1_GATEWAY_V2_START && q.type != H1_GATEWAY_V2_STOP)
    return receive_rx(r, p, now);
  /* Use the real transition for preflight, then recompute its boundary after
   * cancellation advances the old evidence horizon. Never publish this copy. */
  staged = r->rx;
  code = h1_v2_rx_runtime_receive(&staged, p, now);
  if (r->controller_live && q.type == H1_GATEWAY_V2_START &&
      code == H1_V2_RX_PREPARED && staged.reply_effect == 1U)
    return h1_v2_runtime_refuse(&r->rx, &q, H1_V2_REFUSAL_BUSY);
  if (code != H1_V2_RX_PREPARED || staged.reply_effect == 0U)
    return receive_rx(r, p, now);
  // The staged boundary did not yet include the old intent's rejection.
  // A fresh Start needs its cancellation position AND an available Ready
  // floor; refuse before canceling/revoking, not after consuming that floor.
  if (q.type == H1_GATEWAY_V2_START && r->intent_pending) {
    if (r->rx.next_sequence >= UINT64_MAX - 1U)
      return h1_v2_runtime_refuse(&r->rx, &q, H1_V2_REFUSAL_EXHAUSTED);
    if (r->rx.count == H1_V2_RX_QUEUE_CAPACITY)
      return h1_v2_runtime_refuse(&r->rx, &q, H1_V2_REFUSAL_CAPACITY);
  }
  if (!cancel(r, now))
    return H1_V2_RX_INVALID;
  invalidate(r);
  if (q.type == H1_GATEWAY_V2_STOP && r->controller_live) {
    if (!reserve(r, 0U, now))
      return H1_V2_RX_INVALID;
    r->pending_stop = q;
    r->stop_pending = true;
    r->rx.state = H1_V2_STOPPING;
    r->rx.last_time_us = now;
    r->rx.have_clock = true;
    return H1_V2_RX_PREPARED;
  }
  code = receive_rx(r, p, now);
  if (code == H1_V2_RX_PREPARED && q.type == H1_GATEWAY_V2_STOP) {
    /* RX prepared None before it knew the guarded disposition. Replace only
     * the unsent reply, preserving its already-snapshotted prefix and floor. */
    h1_v2_session_message_t m = r->rx.pending_message;
    m.body.stopped.disposition = r->disposition.disposition;
    m.body.stopped.tx_id = r->disposition.tx_id;
    m.body.stopped.terminal_outcome = r->disposition.terminal_outcome;
    if (h1_gateway_v2_payload_encode(&m, &r->rx.reply) != H1_V2_PAYLOAD_OK) {
      h1_v2_runtime_fail(&r->rx, H1_V2_RX_FAILURE_CONFIG);
      return H1_V2_RX_INVALID;
    }
    r->rx.pending_message = m;
  } else if (code == H1_V2_RX_PREPARED && q.type == H1_GATEWAY_V2_START) {
    memset(&r->disposition, 0, sizeof(r->disposition));
    r->uncertain = false;
  }
  return code;
}
h1_v2_rx_receive_result_t h1_v2_guarded_receive_byte(h1_v2_guarded_runtime_t *r,
                                                     uint8_t byte,
                                                     uint64_t now) {
  h1_gateway_packet_v2_t p;
  h1_gateway_packet_result_t error;
  h1_gateway_packet_stream_result_t code;
  if (r == NULL)
    return H1_V2_RX_INVALID;
  if (r->busy || r->rx.writing)
    return H1_V2_RX_BUSY;
  if (r->rx.state == H1_V2_FAILED && !r->diagnostic_enabled)
    return H1_V2_RX_INVALID;
  code = h1_gateway_v2_stream_push(r->rx.state == H1_V2_FAILED
                                     ? &r->diagnostic_stream : &r->rx.stream,
                                  byte, &p, &error);
  if (code == H1_GATEWAY_STREAM_NO_PACKET)
    return H1_V2_RX_WAITING;
  return code == H1_GATEWAY_STREAM_PACKET ? h1_v2_guarded_receive(r, &p, now)
                                          : H1_V2_RX_INVALID;
}
bool h1_v2_guarded_dispatch(h1_v2_guarded_runtime_t *r, uint64_t now,
                            h1_gateway_tx_enqueue_fn enqueue, void *context) {
  h1_gateway_tx_session_result_t code;
  h1_v2_tx_result_t v = {0};
  if (r == NULL || r->busy || r->rx.writing || !r->intent_pending ||
      r->controller_live || r->rx.state != H1_V2_CAPTURING || enqueue == NULL)
    return false;
  if (!scope_matches(r, r->intent.scope)) {
    h1_v2_runtime_fail(&r->rx, H1_V2_RX_FAILURE_CONFIG);
    invalidate(r);
    return false;
  }
  /* Two positions before irreversible enqueue: acceptance and a terminal.
   * Later RX overflow still fails closed; no lossless throughput claim. */
  if (!reserve(r, 2U, now) || r->next_tx_id == UINT64_MAX) {
    h1_v2_runtime_fail(&r->rx, H1_V2_RX_FAILURE_SEQUENCE);
    invalidate(r);
    return false;
  }
  r->busy = true;
  code = h1_gateway_tx_session_enqueue_motor_target(
      &r->authority, r->intent.target_ticks, now, enqueue, context);
  r->busy = false;
  r->intent_pending = false;
  if (code != H1_GATEWAY_TX_SESSION_MOVE_TO_ENQUEUE_AUTHORIZED) {
    (void)reject(r, r->intent, policy_reason(code), now);
    return false;
  }
  r->accepted = r->intent;
  r->controller_tx_id = r->next_tx_id++;
  r->controller_live = true;
  v.request_id = r->accepted.request_id;
  v.kind = H1_V2_TX_RESULT_ACCEPTED;
  v.body.tx_id = r->controller_tx_id;
  return result(r, v, now);
}
bool h1_v2_guarded_complete(h1_v2_guarded_runtime_t *r, uint64_t id,
                            bool unknown, uint8_t outcome, uint64_t now) {
  h1_v2_tx_result_t v = {0};
  if (r == NULL || r->busy || r->rx.writing || !r->controller_live ||
      id != r->controller_tx_id || (!unknown && outcome > 4U) ||
      (unknown && r->uncertain) || r->rx.state == H1_V2_FAILED)
    return false;
  v.request_id = r->accepted.request_id;
  if (unknown) {
    v.kind = H1_V2_TX_RESULT_UNCERTAIN;
    v.body.tx_id = id;
  } else {
    v.kind = H1_V2_TX_RESULT_TERMINAL;
    v.body.terminal.tx_id = id;
    v.body.terminal.outcome = outcome;
  }
  if (!result(r, v, now))
    return false;
  if (unknown) {
    r->uncertain = true;
    invalidate(r);
    return true;
  }
  r->controller_live = false;
  r->disposition.disposition = H1_V2_TX_TERMINAL;
  r->disposition.tx_id = id;
  r->disposition.terminal_outcome = outcome;
  if (r->stop_pending && !prepare_stopped(r, now)) {
    h1_v2_runtime_fail(&r->rx, H1_V2_RX_FAILURE_CONFIG);
    invalidate(r);
    return false;
  }
  return true;
}
bool h1_v2_guarded_observe(h1_v2_guarded_runtime_t *r,
                           const h1_can_frame_t *frame, uint64_t now) {
  bool accepted;
  if (r == NULL || r->busy)
    return false;
  accepted = h1_v2_rx_runtime_observe(&r->rx, frame, now);
  if (r->rx.state == H1_V2_FAILED)
    invalidate(r);
  return accepted;
}
h1_v2_rx_write_result_t h1_v2_guarded_write_next(h1_v2_guarded_runtime_t *r,
                                                 h1_v2_rx_write_fn write,
                                                 void *context) {
  h1_v2_rx_write_result_t code;
  if (r == NULL)
    return H1_V2_RX_WRITE_FAILED;
  if (r->busy || r->rx.writing)
    return H1_V2_RX_WRITE_BUSY;
  if (r->rx.state == H1_V2_FAILED) {
    uint8_t bytes[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t length;
    if (!r->diagnostic_enabled || r->rx.failure != H1_V2_RX_FAILURE_SOURCE)
      return H1_V2_RX_WRITE_FAILED;
    if (!r->diagnostic_pending)
      return H1_V2_RX_WRITE_IDLE;
    if (write == NULL || h1_gateway_v2_encode(&r->diagnostic_reply, bytes,
            sizeof(bytes), &length) != H1_GATEWAY_PACKET_OK) {
      r->diagnostic_enabled = false;
      return H1_V2_RX_WRITE_FAILED;
    }
    r->busy = true;
    const size_t accepted = write(context, bytes, length);
    r->busy = false;
    if (accepted != length) {
      /* Keep the original Source reason and unconfirmed reply. Never append
       * another frame after an uncertain write or retry this packet. */
      r->diagnostic_enabled = false;
      return H1_V2_RX_WRITE_FAILED;
    }
    r->diagnostic_pending = false;
    return H1_V2_RX_WRITE_COMPLETE;
  }
  code = h1_v2_rx_runtime_write_next(&r->rx, write, context);
  if (r->rx.state == H1_V2_FAILED)
    invalidate(r);
  return code;
}

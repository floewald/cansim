#include "h1/gateway_evidence_payload_v2.h"

/* Fixed cursors retain failure rather than reading/writing beyond a packet.
 * They deliberately know nothing about session ownership or event horizons. */
typedef struct {
  const uint8_t *bytes;
  size_t length, position;
  bool valid;
} reader_t;
typedef struct {
  uint8_t *bytes;
  size_t position;
  bool valid;
} writer_t;
static uint8_t get_byte(reader_t *r) {
  if (!r->valid || r->position >= r->length) {
    r->valid = false;
    return 0U;
  }
  return r->bytes[r->position++];
}
static uint64_t get_integer(reader_t *r, size_t width) {
  uint64_t v = 0U;
  size_t i;
  for (i = 0U; i < width; ++i) {
    v |= (uint64_t)get_byte(r) << (8U * i);
  }
  return v;
}
static void put_byte(writer_t *w, uint8_t byte) {
  if (!w->valid || w->position >= H1_GATEWAY_MAX_PAYLOAD_BYTES) {
    w->valid = false;
    return;
  }
  w->bytes[w->position++] = byte;
}
static void put_integer(writer_t *w, uint64_t v, size_t width) {
  size_t i;
  for (i = 0U; i < width; ++i) {
    put_byte(w, (uint8_t)(v >> (8U * i)));
  }
}
static bool valid(const h1_v2_evidence_t *v) {
  size_t i;
  bool nonzero_nonce = false;
  for (i = 0U; i < 16U; ++i) {
    nonzero_nonce = nonzero_nonce || v->metadata.identity.nonce[i] != 0U;
  }
  if (!nonzero_nonce || v->metadata.identity.capture_epoch == 0U) {
    return false;
  }
  /* Validate enum width before narrowing: e.g. 0x100 must not become Bus. */
  switch (v->kind) {
  case H1_V2_EVIDENCE_FRAME: {
    const h1_can_frame_t *f = &v->body.observation.frame;
    return (unsigned)v->body.observation.capture_point <= 1U && f->dlc <= 8U &&
           f->identifier <= (f->is_extended ? 0x1fffffffU : 0x7ffU);
  }
  case H1_V2_EVIDENCE_CAPABILITIES:
    return v->body.nominal_bitrate_bps != 0U;
  case H1_V2_EVIDENCE_HEALTH:
    return (unsigned)v->body.health <= 2U;
  case H1_V2_EVIDENCE_CONTROLLER:
    return (unsigned)v->body.controller <= 3U;
  case H1_V2_EVIDENCE_LOSS:
    return (unsigned)v->body.loss.reason <= 1U &&
           (v->body.loss.count_is_exact ? v->body.loss.count != 0U
                                        : v->body.loss.count == 0U);
  default:
    return false;
  }
}
h1_v2_payload_result_t
h1_gateway_v2_evidence_encode(const h1_v2_evidence_t *value,
                              h1_gateway_packet_v2_t *out_packet) {
  h1_gateway_packet_v2_t p = {0};
  writer_t w = {p.payload, 0U, true};
  const h1_v2_evidence_metadata_t *m;
  size_t i;
  if (value == NULL || out_packet == NULL || !valid(value)) {
    return H1_V2_PAYLOAD_INVALID;
  }
  p.type = H1_GATEWAY_V2_EVIDENCE; /* Unsolicited request ID stays zero. */
  m = &value->metadata;
  put_integer(&w, m->identity.boot, 8U);
  put_integer(&w, m->identity.capture_epoch, 8U);
  for (i = 0U; i < 16U; ++i) {
    put_byte(&w, m->identity.nonce[i]);
  }
  put_integer(&w, m->configuration, 8U);
  put_integer(&w, m->stream_sequence, 8U);
  put_integer(&w, m->device_time_us, 8U);
  put_byte(&w, 0U);
  put_byte(&w, (uint8_t)value->kind);
  switch (value->kind) {
  case H1_V2_EVIDENCE_FRAME: {
    const h1_can_frame_t *f = &value->body.observation.frame;
    put_byte(&w, (uint8_t)value->body.observation.capture_point);
    put_byte(&w,
             (uint8_t)((f->is_extended ? 1U : 0U) | (f->is_remote ? 2U : 0U)));
    put_integer(&w, f->identifier, 4U);
    put_byte(&w, f->dlc);
    /* Remote DLC requests data; it does not carry that many payload bytes. */
    if (!f->is_remote) {
      for (i = 0U; i < f->dlc; ++i) {
        put_byte(&w, f->data[i]);
      }
    }
    break;
  }
  case H1_V2_EVIDENCE_CAPABILITIES:
    put_integer(&w, value->body.nominal_bitrate_bps, 4U);
    put_byte(&w, 1U);
    break;
  case H1_V2_EVIDENCE_HEALTH:
    put_byte(&w, (uint8_t)value->body.health);
    break;
  case H1_V2_EVIDENCE_CONTROLLER:
    put_byte(&w, (uint8_t)value->body.controller);
    break;
  case H1_V2_EVIDENCE_LOSS:
    put_byte(&w, value->body.loss.count_is_exact ? 1U : 0U);
    put_integer(&w, value->body.loss.count, 4U);
    put_byte(&w, (uint8_t)value->body.loss.reason);
    break;
  default:
    return H1_V2_PAYLOAD_INVALID;
  }
  if (!w.valid) {
    return H1_V2_PAYLOAD_INVALID;
  }
  p.payload_length = (uint16_t)w.position;
  *out_packet = p;
  return H1_V2_PAYLOAD_OK;
}
h1_v2_payload_result_t
h1_gateway_v2_evidence_decode(const h1_gateway_packet_v2_t *packet,
                              h1_v2_evidence_t *out_value) {
  h1_v2_evidence_t v = {0};
  h1_v2_evidence_metadata_t *m = &v.metadata;
  reader_t r;
  size_t i;
  if (packet == NULL || out_value == NULL ||
      packet->payload_length > H1_GATEWAY_MAX_PAYLOAD_BYTES) {
    return H1_V2_PAYLOAD_INVALID;
  }
  if (packet->type != H1_GATEWAY_V2_EVIDENCE) {
    return H1_V2_PAYLOAD_UNSUPPORTED_OPERATION;
  }
  if (packet->request_id != 0U) {
    return H1_V2_PAYLOAD_INVALID_REQUEST_ID;
  }
  r = (reader_t){packet->payload, packet->payload_length, 0U, true};
  m->identity.boot = get_integer(&r, 8U);
  m->identity.capture_epoch = get_integer(&r, 8U);
  for (i = 0U; i < 16U; ++i) {
    m->identity.nonce[i] = get_byte(&r);
  }
  m->configuration = get_integer(&r, 8U);
  m->stream_sequence = get_integer(&r, 8U);
  m->device_time_us = get_integer(&r, 8U);
  if (get_byte(&r) != 0U) {
    r.valid = false;
  }
  v.kind = (h1_v2_evidence_kind_t)get_byte(&r);
  switch (v.kind) {
  case H1_V2_EVIDENCE_FRAME: {
    h1_can_frame_t *f = &v.body.observation.frame;
    uint8_t flags;
    v.body.observation.capture_point = (h1_v2_capture_point_t)get_byte(&r);
    flags = get_byte(&r);
    if ((flags & ~3U) != 0U) {
      r.valid = false;
    }
    f->is_extended = (flags & 1U) != 0U;
    f->is_remote = (flags & 2U) != 0U;
    f->identifier = (uint32_t)get_integer(&r, 4U);
    f->dlc = get_byte(&r);
    if (f->dlc > 8U) {
      return H1_V2_PAYLOAD_INVALID;
    }
    if (!f->is_remote) {
      for (i = 0U; i < f->dlc; ++i) {
        f->data[i] = get_byte(&r);
      }
    }
    break;
  }
  case H1_V2_EVIDENCE_CAPABILITIES:
    v.body.nominal_bitrate_bps = (uint32_t)get_integer(&r, 4U);
    if (get_byte(&r) != 1U) {
      r.valid = false;
    }
    break;
  case H1_V2_EVIDENCE_HEALTH:
    v.body.health = (h1_v2_health_t)get_byte(&r);
    break;
  case H1_V2_EVIDENCE_CONTROLLER:
    v.body.controller = (h1_v2_controller_t)get_byte(&r);
    break;
  case H1_V2_EVIDENCE_LOSS: {
    uint8_t tag = get_byte(&r);
    if (tag > 1U) {
      r.valid = false;
    }
    v.body.loss.count_is_exact = tag == 1U;
    v.body.loss.count = (uint32_t)get_integer(&r, 4U);
    v.body.loss.reason = (h1_v2_loss_reason_t)get_byte(&r);
    break;
  }
  default:
    return H1_V2_PAYLOAD_INVALID;
  }
  if (!r.valid || r.position != r.length || !valid(&v)) {
    return H1_V2_PAYLOAD_INVALID;
  }
  *out_value = v;
  return H1_V2_PAYLOAD_OK;
}

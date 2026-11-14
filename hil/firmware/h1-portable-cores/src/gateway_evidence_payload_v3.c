#include "h1/gateway_evidence_payload_v3.h"

#include "gateway_payload_io_v2.h"
static size_t data_length(const h1_v3_can_frame_t *f) {
  static const uint8_t lengths[16] = {0,1,2,3,4,5,6,7,8,12,16,20,24,32,48,64};
  return f->is_remote ? 0U : lengths[f->dlc]; /* caller validates DLC first */
}
static bool valid(const h1_v3_evidence_t *v) {
  if (!valid_identity(v->metadata.identity)) {
    return false;
  }
  /* Validate enum width before narrowing: e.g. 0x100 must not become Bus. */
  switch (v->kind) {
  case H1_V2_EVIDENCE_FRAME: {
    const h1_v3_can_frame_t *f = &v->body.observation.frame;
    return (unsigned)v->body.observation.capture_point <= 1U && f->dlc <= (f->is_fd ? 15U : 8U) &&
           !(f->is_fd && f->is_remote) &&
           !(!f->is_fd && (f->bit_rate_switch || f->error_state_indicator)) &&
           f->identifier <= (f->is_extended ? 0x1fffffffU : 0x7ffU);
  }
  case H1_V2_EVIDENCE_CAPABILITIES:
    return v->body.capabilities.nominal_bitrate_bps != 0U &&
           v->body.capabilities.supports_classic_can &&
           v->body.capabilities.supports_can_fd == (v->body.capabilities.data_bitrate_bps != 0U);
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
h1_gateway_v3_evidence_encode(const h1_v3_evidence_t *value,
                              h1_gateway_packet_v3_t *out_packet) {
  h1_gateway_packet_v3_t p = {0};
  writer_t w = {p.payload, 0U, true, sizeof(p.payload)};
  size_t i;
  if (value == NULL || out_packet == NULL || !valid(value)) {
    return H1_V2_PAYLOAD_INVALID;
  }
  p.type = H1_GATEWAY_V3_EVIDENCE; /* Unsolicited request ID stays zero. */
  put_metadata(&w, value->metadata);
  put_byte(&w, (uint8_t)value->kind);
  switch (value->kind) {
  case H1_V2_EVIDENCE_FRAME: {
    const h1_v3_can_frame_t *f = &value->body.observation.frame;
    put_byte(&w, (uint8_t)value->body.observation.capture_point);
    put_byte(&w,
             (uint8_t)((f->is_extended ? 1U : 0U) | (f->is_remote ? 2U : 0U) |
                       (f->is_fd ? 4U : 0U) | (f->bit_rate_switch ? 8U : 0U) |
                       (f->error_state_indicator ? 16U : 0U)));
    put_integer(&w, f->identifier, 4U);
    put_byte(&w, f->dlc);
    /* Remote DLC requests data; it does not carry that many payload bytes. */
    if (!f->is_remote) {
      for (i = 0U; i < data_length(f); ++i) {
        put_byte(&w, f->data[i]);
      }
    }
    break;
  }
  case H1_V2_EVIDENCE_CAPABILITIES:
    put_integer(&w, value->body.capabilities.nominal_bitrate_bps, 4U);
    put_byte(&w, value->body.capabilities.supports_can_fd ? 3U : 1U);
    put_integer(&w, value->body.capabilities.data_bitrate_bps, 4U);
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
h1_gateway_v3_evidence_decode(const h1_gateway_packet_v3_t *packet,
                              h1_v3_evidence_t *out_value) {
  h1_v3_evidence_t v = {0};
  reader_t r;
  size_t i;
  if (packet == NULL || out_value == NULL ||
      packet->payload_length > H1_GATEWAY_V3_MAX_PAYLOAD_BYTES) {
    return H1_V2_PAYLOAD_INVALID;
  }
  if (packet->type != H1_GATEWAY_V3_EVIDENCE) {
    return H1_V2_PAYLOAD_UNSUPPORTED_OPERATION;
  }
  if (packet->request_id != 0U) {
    return H1_V2_PAYLOAD_INVALID_REQUEST_ID;
  }
  r = (reader_t){packet->payload, packet->payload_length, 0U, true};
  v.metadata = get_metadata(&r);
  v.kind = (h1_v2_evidence_kind_t)get_byte(&r);
  switch (v.kind) {
  case H1_V2_EVIDENCE_FRAME: {
    h1_v3_can_frame_t *f = &v.body.observation.frame;
    uint8_t flags;
    v.body.observation.capture_point = (h1_v2_capture_point_t)get_byte(&r);
    flags = get_byte(&r);
    if ((flags & ~31U) != 0U) {
      r.valid = false;
    }
    f->is_extended = (flags & 1U) != 0U;
    f->is_remote = (flags & 2U) != 0U;
    f->is_fd = (flags & 4U) != 0U;
    f->bit_rate_switch = (flags & 8U) != 0U;
    f->error_state_indicator = (flags & 16U) != 0U;
    f->identifier = (uint32_t)get_integer(&r, 4U);
    f->dlc = get_byte(&r);
    if (f->dlc > (f->is_fd ? 15U : 8U)) {
      return H1_V2_PAYLOAD_INVALID;
    }
    if (!f->is_remote) {
      for (i = 0U; i < data_length(f); ++i) {
        f->data[i] = get_byte(&r);
      }
    }
    break;
  }
  case H1_V2_EVIDENCE_CAPABILITIES: {
    v.body.capabilities.nominal_bitrate_bps = (uint32_t)get_integer(&r, 4U);
    uint8_t modes = get_byte(&r);
    if (modes != 1U && modes != 3U) r.valid = false;
    v.body.capabilities.supports_classic_can = (modes & 1U) != 0U;
    v.body.capabilities.supports_can_fd = (modes & 2U) != 0U;
    v.body.capabilities.data_bitrate_bps = (uint32_t)get_integer(&r, 4U);
    break;
  }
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

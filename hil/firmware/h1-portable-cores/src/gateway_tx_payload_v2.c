#include "h1/gateway_tx_payload_v2.h"
#include "gateway_payload_io_v2.h"
#include <string.h>

static bool valid_operation(h1_v2_tx_operation_t operation) {
  return (unsigned)operation >= 1U && (unsigned)operation <= 3U;
}
static h1_v2_tx_scope_t get_scope(reader_t *r) {
  h1_v2_tx_scope_t s;
  s.identity = get_identity(r);
  s.configuration = get_integer(r, 8U);
  return s;
}
static void put_scope(writer_t *w, h1_v2_tx_scope_t s) {
  put_identity(w, s.identity);
  put_integer(w, s.configuration, 8U);
}
static bool same_scope(h1_v2_tx_scope_t request,
                       h1_v2_evidence_metadata_t evidence) {
  /* No memcmp over padded C structs; match every semantic identity field. */
  return request.identity.boot == evidence.identity.boot &&
         request.identity.capture_epoch == evidence.identity.capture_epoch &&
         memcmp(request.identity.nonce, evidence.identity.nonce, 16U) == 0 &&
         request.configuration == evidence.configuration;
}
static bool valid_request(const h1_v2_tx_request_t *v) {
  if (v->request_id == 0U || !valid_identity(v->scope.identity) ||
      !valid_operation(v->operation)) {
    return false;
  }
  if (v->operation == H1_V2_TX_ARM) {
    return true;
  }
  return valid_token(v->grant_id) &&
         (v->operation == H1_V2_TX_DISARM || v->target_ticks <= 1000U);
}
static bool valid_result(const h1_v2_tx_result_t *v) {
  if (v->request_id == 0U || !valid_identity(v->metadata.identity)) {
    return false;
  }
  /* Validate enums before byte narrowing, including inactive union discipline.
   */
  switch (v->kind) {
  case H1_V2_TX_RESULT_GRANT:
    return valid_token(v->body.grant.grant_id) &&
           v->body.grant.expires_at_us > v->metadata.device_time_us;
  case H1_V2_TX_RESULT_ACCEPTED:
  case H1_V2_TX_RESULT_UNCERTAIN:
    return v->body.tx_id != 0U;
  case H1_V2_TX_RESULT_TERMINAL:
    return v->body.terminal.tx_id != 0U && v->body.terminal.outcome <= 4U;
  case H1_V2_TX_RESULT_DISARMED:
    return valid_token(v->body.grant_id);
  case H1_V2_TX_RESULT_REJECTED: {
    h1_v2_tx_rejection_t reason = v->body.rejected.reason;
    bool same;
    if ((unsigned)reason < 1U || (unsigned)reason > 10U) {
      return false;
    }
    if (!v->body.rejected.has_context) {
      return reason == H1_V2_TX_INVALID_REQUEST;
    }
    if (!valid_identity(v->body.rejected.scope.identity) ||
        !valid_operation(v->body.rejected.operation)) {
      return false;
    }
    same = same_scope(v->body.rejected.scope, v->metadata);
    if (reason == H1_V2_TX_STALE_SCOPE) {
      return !same;
    }
    return reason == H1_V2_TX_INVALID_REQUEST || same;
  }
  default:
    return false;
  }
}
h1_v2_payload_result_t
h1_gateway_v2_tx_request_encode(const h1_v2_tx_request_t *value,
                                h1_gateway_packet_v2_t *out_packet) {
  h1_gateway_packet_v2_t p = {0};
  writer_t w = {p.payload, 0U, true, sizeof(p.payload)};
  if (value == NULL || out_packet == NULL || !valid_request(value)) {
    return H1_V2_PAYLOAD_INVALID;
  }
  p.type = H1_GATEWAY_V2_TX_REQUEST;
  p.request_id = value->request_id;
  put_scope(&w, value->scope);
  put_byte(&w, (uint8_t)value->operation);
  if (value->operation != H1_V2_TX_ARM) {
    put_token(&w, value->grant_id);
  }
  if (value->operation == H1_V2_TX_MOVE_TO) {
    put_integer(&w, value->target_ticks, 2U);
    put_byte(&w, 1U);
  }
  if (!w.valid) {
    return H1_V2_PAYLOAD_INVALID;
  }
  p.payload_length = (uint16_t)w.position;
  *out_packet = p;
  return H1_V2_PAYLOAD_OK;
}
h1_v2_payload_result_t
h1_gateway_v2_tx_request_decode(const h1_gateway_packet_v2_t *packet,
                                h1_v2_tx_request_t *out_value) {
  h1_v2_tx_request_t v = {0};
  reader_t r;
  if (packet == NULL || out_value == NULL ||
      packet->payload_length > H1_GATEWAY_MAX_PAYLOAD_BYTES) {
    return H1_V2_PAYLOAD_INVALID;
  }
  if (packet->type != H1_GATEWAY_V2_TX_REQUEST) {
    return H1_V2_PAYLOAD_UNSUPPORTED_OPERATION;
  }
  if (packet->request_id == 0U) {
    return H1_V2_PAYLOAD_INVALID_REQUEST_ID;
  }
  r = (reader_t){packet->payload, packet->payload_length, 0U, true};
  v.request_id = packet->request_id;
  v.scope = get_scope(&r);
  v.operation = (h1_v2_tx_operation_t)get_byte(&r);
  if (!valid_operation(v.operation)) {
    return H1_V2_PAYLOAD_INVALID;
  }
  if (v.operation != H1_V2_TX_ARM) {
    get_token(&r, v.grant_id);
  }
  if (v.operation == H1_V2_TX_MOVE_TO) {
    v.target_ticks = (uint16_t)get_integer(&r, 2U);
    if (get_byte(&r) != 1U) {
      r.valid = false;
    }
  }
  if (!r.valid || r.position != r.length || !valid_request(&v)) {
    return H1_V2_PAYLOAD_INVALID;
  }
  *out_value = v;
  return H1_V2_PAYLOAD_OK;
}
h1_v2_payload_result_t
h1_gateway_v2_tx_result_encode(const h1_v2_tx_result_t *value,
                               h1_gateway_packet_v2_t *out_packet) {
  h1_gateway_packet_v2_t p = {0};
  writer_t w = {p.payload, 0U, true, sizeof(p.payload)};
  if (value == NULL || out_packet == NULL || !valid_result(value)) {
    return H1_V2_PAYLOAD_INVALID;
  }
  p.type = H1_GATEWAY_V2_TX_RESULT;
  p.request_id = value->request_id;
  put_metadata(&w, value->metadata);
  put_byte(&w, (uint8_t)value->kind);
  switch (value->kind) {
  case H1_V2_TX_RESULT_GRANT:
    put_token(&w, value->body.grant.grant_id);
    put_integer(&w, value->body.grant.expires_at_us, 8U);
    break;
  case H1_V2_TX_RESULT_ACCEPTED:
  case H1_V2_TX_RESULT_UNCERTAIN:
    put_integer(&w, value->body.tx_id, 8U);
    break;
  case H1_V2_TX_RESULT_TERMINAL:
    put_integer(&w, value->body.terminal.tx_id, 8U);
    put_byte(&w, value->body.terminal.outcome);
    break;
  case H1_V2_TX_RESULT_DISARMED:
    put_token(&w, value->body.grant_id);
    break;
  case H1_V2_TX_RESULT_REJECTED:
    put_byte(&w, (uint8_t)value->body.rejected.reason);
    put_byte(&w, value->body.rejected.has_context ? 1U : 0U);
    if (value->body.rejected.has_context) {
      put_scope(&w, value->body.rejected.scope);
      put_byte(&w, (uint8_t)value->body.rejected.operation);
    }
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
h1_gateway_v2_tx_result_decode(const h1_gateway_packet_v2_t *packet,
                               h1_v2_tx_result_t *out_value) {
  h1_v2_tx_result_t v = {0};
  reader_t r;
  if (packet == NULL || out_value == NULL ||
      packet->payload_length > H1_GATEWAY_MAX_PAYLOAD_BYTES) {
    return H1_V2_PAYLOAD_INVALID;
  }
  if (packet->type != H1_GATEWAY_V2_TX_RESULT) {
    return H1_V2_PAYLOAD_UNSUPPORTED_OPERATION;
  }
  if (packet->request_id == 0U) {
    return H1_V2_PAYLOAD_INVALID_REQUEST_ID;
  }
  r = (reader_t){packet->payload, packet->payload_length, 0U, true};
  v.request_id = packet->request_id;
  v.metadata = get_metadata(&r);
  v.kind = (h1_v2_tx_result_kind_t)get_byte(&r);
  switch (v.kind) {
  case H1_V2_TX_RESULT_GRANT:
    get_token(&r, v.body.grant.grant_id);
    v.body.grant.expires_at_us = get_integer(&r, 8U);
    break;
  case H1_V2_TX_RESULT_ACCEPTED:
  case H1_V2_TX_RESULT_UNCERTAIN:
    v.body.tx_id = get_integer(&r, 8U);
    break;
  case H1_V2_TX_RESULT_TERMINAL:
    v.body.terminal.tx_id = get_integer(&r, 8U);
    v.body.terminal.outcome = get_byte(&r);
    break;
  case H1_V2_TX_RESULT_DISARMED:
    get_token(&r, v.body.grant_id);
    break;
  case H1_V2_TX_RESULT_REJECTED: {
    uint8_t tag;
    v.body.rejected.reason = (h1_v2_tx_rejection_t)get_byte(&r);
    tag = get_byte(&r);
    if (tag > 1U) {
      r.valid = false;
    }
    v.body.rejected.has_context = tag == 1U;
    if (v.body.rejected.has_context) {
      v.body.rejected.scope = get_scope(&r);
      v.body.rejected.operation = (h1_v2_tx_operation_t)get_byte(&r);
    }
    break;
  }
  default:
    return H1_V2_PAYLOAD_INVALID;
  }
  if (!r.valid || r.position != r.length || !valid_result(&v)) {
    return H1_V2_PAYLOAD_INVALID;
  }
  *out_value = v;
  return H1_V2_PAYLOAD_OK;
}

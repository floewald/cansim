/* Synthetic actual-C producer; checks stay active under NDEBUG. No devices. */
#include "h1/gateway_tx_payload_v2.h"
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

static h1_v2_tx_scope_t scope(void) {
  h1_v2_tx_scope_t s = {0};
  s.identity.boot = 7U;
  s.identity.capture_epoch = 3U;
  memset(s.identity.nonce, 0x11, 16U);
  s.configuration = 11U;
  return s;
}
static h1_v2_tx_scope_t old_scope(void) {
  h1_v2_tx_scope_t s = scope();
  s.identity.capture_epoch = 2U;
  memset(s.identity.nonce, 0x22, 16U);
  return s;
}
static h1_v2_tx_request_t request(h1_v2_tx_operation_t operation) {
  h1_v2_tx_request_t v = {0};
  v.request_id = 99U;
  v.scope = scope();
  v.operation = operation;
  memset(v.grant_id, 0x33, 16U);
  return v;
}
static h1_v2_tx_result_t result(h1_v2_tx_result_kind_t kind) {
  h1_v2_tx_result_t v = {0};
  h1_v2_tx_scope_t s = scope();
  v.request_id = 99U;
  v.kind = kind;
  v.metadata.identity = s.identity;
  v.metadata.configuration = s.configuration;
  v.metadata.stream_sequence = 42U;
  v.metadata.device_time_us = 1000U;
  return v;
}
static void bad_packet(h1_gateway_packet_v2_t p) {
  h1_v2_tx_request_t req, req_original;
  h1_v2_tx_result_t res, res_original;
  memset(&req, 0xa5, sizeof(req));
  memcpy(&req_original, &req, sizeof(req));
  memset(&res, 0xa5, sizeof(res));
  memcpy(&res_original, &res, sizeof(res));
  CHECK(h1_gateway_v2_tx_request_decode(&p, &req) != H1_V2_PAYLOAD_OK);
  CHECK(h1_gateway_v2_tx_result_decode(&p, &res) != H1_V2_PAYLOAD_OK);
  CHECK(memcmp(&req, &req_original, sizeof(req)) == 0);
  CHECK(memcmp(&res, &res_original, sizeof(res)) == 0);
}
static void bad_request(h1_v2_tx_request_t v) {
  h1_gateway_packet_v2_t out, original;
  memset(&out, 0xa5, sizeof(out));
  memcpy(&original, &out, sizeof(out));
  CHECK(h1_gateway_v2_tx_request_encode(&v, &out) != H1_V2_PAYLOAD_OK);
  CHECK(memcmp(&out, &original, sizeof(out)) == 0);
}
static void bad_result(h1_v2_tx_result_t v) {
  h1_gateway_packet_v2_t out, original;
  memset(&out, 0xa5, sizeof(out));
  memcpy(&original, &out, sizeof(out));
  CHECK(h1_gateway_v2_tx_result_encode(&v, &out) != H1_V2_PAYLOAD_OK);
  CHECK(memcmp(&out, &original, sizeof(out)) == 0);
}
static void mutate(h1_gateway_packet_v2_t p, size_t offset, uint8_t byte) {
  p.payload[offset] = byte;
  bad_packet(p);
}
static void emit_packet(const char *name, h1_gateway_packet_v2_t p) {
  h1_gateway_packet_v2_t decoded, again, bad;
  h1_v2_tx_request_t req;
  h1_v2_tx_result_t res;
  uint8_t bytes[H1_GATEWAY_MAX_FRAMED_BYTES];
  size_t length, i;
  CHECK(h1_gateway_v2_encode(&p, bytes, sizeof(bytes), &length) ==
        H1_GATEWAY_PACKET_OK);
  CHECK(h1_gateway_v2_decode(bytes, length, &decoded) == H1_GATEWAY_PACKET_OK);
  if (p.type == H1_GATEWAY_V2_TX_REQUEST) {
    CHECK(h1_gateway_v2_tx_request_decode(&decoded, &req) == H1_V2_PAYLOAD_OK);
    CHECK(h1_gateway_v2_tx_request_encode(&req, &again) == H1_V2_PAYLOAD_OK);
  } else {
    CHECK(h1_gateway_v2_tx_result_decode(&decoded, &res) == H1_V2_PAYLOAD_OK);
    CHECK(h1_gateway_v2_tx_result_encode(&res, &again) == H1_V2_PAYLOAD_OK);
  }
  CHECK(again.request_id == p.request_id && again.type == p.type &&
        again.payload_length == p.payload_length);
  CHECK(memcmp(again.payload, p.payload, p.payload_length) == 0);
  for (i = 0U; i < p.payload_length; ++i) {
    bad = p;
    bad.payload_length = (uint16_t)i;
    bad_packet(bad);
  }
  bad = p;
  bad.payload[bad.payload_length++] = 0U;
  bad_packet(bad);
  bad = p;
  bad.request_id = 0U;
  bad_packet(bad);
  bad = p;
  bad.type = H1_GATEWAY_V2_EVIDENCE;
  bad_packet(bad);
  bad = p;
  bad.payload_length = H1_GATEWAY_MAX_PAYLOAD_BYTES + 1U;
  bad_packet(bad);
  bad = p;
  memset(bad.payload + 8U, 0, 8U);
  bad_packet(bad);
  bad = p;
  memset(bad.payload + 16U, 0, 16U);
  bad_packet(bad);
  if (p.type == H1_GATEWAY_V2_TX_REQUEST) {
    mutate(p, 40U, 0U);
    mutate(p, 40U, 4U);
    if (req.operation != H1_V2_TX_ARM) {
      bad = p;
      memset(bad.payload + 41U, 0, 16U);
      bad_packet(bad);
    }
    if (req.operation == H1_V2_TX_MOVE_TO) {
      bad = p;
      bad.payload[57] = 0xe9U;
      bad.payload[58] = 3U;
      bad_packet(bad);
      mutate(p, 59U, 0U);
      mutate(p, 59U, 2U);
    }
  } else {
    mutate(p, 56U, 1U);
    mutate(p, 57U, 0U);
    mutate(p, 57U, 7U);
    if (res.kind == H1_V2_TX_RESULT_GRANT || res.kind == H1_V2_TX_RESULT_DISARMED) {
      bad = p;
      memset(bad.payload + 58U, 0, 16U);
      bad_packet(bad);
    }
    if (res.kind == H1_V2_TX_RESULT_ACCEPTED || res.kind == H1_V2_TX_RESULT_TERMINAL ||
        res.kind == H1_V2_TX_RESULT_UNCERTAIN) {
      bad = p;
      memset(bad.payload + 58U, 0, 8U);
      bad_packet(bad);
    }
    if (res.kind == H1_V2_TX_RESULT_GRANT) {
      bad = p;
      memcpy(bad.payload + 74U, bad.payload + 48U, 8U);
      bad_packet(bad);
    }
    if (res.kind == H1_V2_TX_RESULT_TERMINAL) {
      mutate(p, 66U, 5U);
    }
    if (res.kind == H1_V2_TX_RESULT_REJECTED) {
      mutate(p, 58U, 0U);
      mutate(p, 58U, 11U);
      mutate(p, 59U, 2U);
      if (res.body.rejected.has_context) {
        mutate(p, 100U, 0U);
        mutate(p, 100U, 4U);
        bad = p;
        memset(bad.payload + 68U, 0, 8U);
        bad_packet(bad);
        bad = p;
        memset(bad.payload + 76U, 0, 16U);
        bad_packet(bad);
        if (res.body.rejected.reason == H1_V2_TX_STALE_SCOPE) {
          mutate(p, 58U, 1U);
        }
      } else {
        mutate(p, 58U, 1U);
      }
    }
  }
  printf("%s ", name);
  for (i = 0U; i < length; ++i) {
    printf("%02x", bytes[i]);
  }
  putchar('\n');
}
static void emit_request(const char *name, h1_v2_tx_request_t v) {
  h1_gateway_packet_v2_t p;
  CHECK(h1_gateway_v2_tx_request_encode(&v, &p) == H1_V2_PAYLOAD_OK);
  emit_packet(name, p);
}
static void emit_result(const char *name, h1_v2_tx_result_t v) {
  h1_gateway_packet_v2_t p;
  CHECK(h1_gateway_v2_tx_result_encode(&v, &p) == H1_V2_PAYLOAD_OK);
  emit_packet(name, p);
}
static void invalid_values(void) {
  h1_v2_tx_request_t req = request(H1_V2_TX_MOVE_TO), bad_req;
  h1_v2_tx_result_t res = result(H1_V2_TX_RESULT_GRANT), bad_res;
  h1_gateway_packet_v2_t packet = {0};
  unsigned i;
  bad_req = req;
  bad_req.request_id = 0U;
  bad_request(bad_req);
  bad_req = req;
  bad_req.operation = (h1_v2_tx_operation_t)0x101;
  bad_request(bad_req);
  bad_req = req;
  bad_req.target_ticks = 1001U;
  bad_request(bad_req);
  bad_req = req;
  memset(bad_req.grant_id, 0, 16U);
  bad_request(bad_req);
  bad_req = req;
  bad_req.scope.identity.capture_epoch = 0U;
  bad_request(bad_req);
  bad_req = req;
  memset(bad_req.scope.identity.nonce, 0, 16U);
  bad_request(bad_req);
  memset(res.body.grant.grant_id, 0x33, 16U);
  res.body.grant.expires_at_us = 2000U;
  bad_res = res;
  bad_res.request_id = 0U;
  bad_result(bad_res);
  bad_res = res;
  bad_res.kind = (h1_v2_tx_result_kind_t)0x101;
  bad_result(bad_res);
  bad_res = res;
  bad_res.metadata.identity.capture_epoch = 0U;
  bad_result(bad_res);
  bad_res = res;
  memset(bad_res.body.grant.grant_id, 0, 16U);
  bad_result(bad_res);
  for (i = 999U; i <= 1000U; ++i) {
    bad_res = res;
    bad_res.body.grant.expires_at_us = i;
    bad_result(bad_res);
  }
  for (i = H1_V2_TX_RESULT_ACCEPTED; i <= H1_V2_TX_RESULT_UNCERTAIN; ++i) {
    if (i == H1_V2_TX_RESULT_ACCEPTED || i == H1_V2_TX_RESULT_TERMINAL ||
        i == H1_V2_TX_RESULT_UNCERTAIN) {
      bad_res = result((h1_v2_tx_result_kind_t)i);
      bad_result(bad_res);
    }
  }
  bad_res = result(H1_V2_TX_RESULT_TERMINAL);
  bad_res.body.terminal.tx_id = 9U;
  bad_res.body.terminal.outcome = 5U;
  bad_result(bad_res);
  bad_res = result(H1_V2_TX_RESULT_DISARMED);
  bad_result(bad_res);
  bad_res = result(H1_V2_TX_RESULT_REJECTED);
  bad_res.body.rejected.reason = H1_V2_TX_NOT_ARMED;
  bad_result(bad_res);
  bad_res.body.rejected.has_context = true;
  bad_res.body.rejected.scope = old_scope();
  bad_res.body.rejected.operation = H1_V2_TX_MOVE_TO;
  bad_result(bad_res);
  bad_res.body.rejected.scope = scope();
  bad_res.body.rejected.reason = H1_V2_TX_STALE_SCOPE;
  bad_result(bad_res);
  bad_res.body.rejected.reason = (h1_v2_tx_rejection_t)0x105;
  bad_result(bad_res);
  bad_res.body.rejected.reason = H1_V2_TX_INVALID_REQUEST;
  bad_res.body.rejected.operation = (h1_v2_tx_operation_t)0x101;
  bad_result(bad_res);
  CHECK(h1_gateway_v2_tx_request_encode(NULL, &packet) != H1_V2_PAYLOAD_OK);
  CHECK(h1_gateway_v2_tx_request_encode(&req, NULL) != H1_V2_PAYLOAD_OK);
  CHECK(h1_gateway_v2_tx_result_encode(NULL, &packet) != H1_V2_PAYLOAD_OK);
  CHECK(h1_gateway_v2_tx_result_encode(&res, NULL) != H1_V2_PAYLOAD_OK);
  CHECK(h1_gateway_v2_tx_request_decode(NULL, &req) != H1_V2_PAYLOAD_OK);
  CHECK(h1_gateway_v2_tx_request_decode(&packet, NULL) != H1_V2_PAYLOAD_OK);
  CHECK(h1_gateway_v2_tx_result_decode(NULL, &res) != H1_V2_PAYLOAD_OK);
  CHECK(h1_gateway_v2_tx_result_decode(&packet, NULL) != H1_V2_PAYLOAD_OK);
}
int main(void) {
  h1_v2_tx_request_t req;
  h1_v2_tx_result_t res;
  unsigned i;
  const char *terminals[] = {"success", "arbitration_lost", "no_ack", "bus_off",
                             "controller_error"};
  const char *rejections[] = {
      "not_armed", "grant_mismatch", "expired", "consumed", "invalid_known",
      "queue",     "fault",          "stale",   "fenced",   "capacity"};
  invalid_values();
  puts("# cansim-gateway-tx-payload-v2");
  req = request(H1_V2_TX_ARM);
  emit_request("arm", req);
  req = request(H1_V2_TX_MOVE_TO);
  emit_request("move_min", req);
  req.target_ticks = 1000U;
  emit_request("move_max", req);
  req = request(H1_V2_TX_DISARM);
  emit_request("disarm", req);
  req = request(H1_V2_TX_ARM);
  memset(req.scope.identity.nonce, 0x22, 16U);
  emit_request("arm_other_nonce", req);
  res = result(H1_V2_TX_RESULT_GRANT);
  memset(res.body.grant.grant_id, 0x33, 16U);
  res.body.grant.expires_at_us = 2000U;
  emit_result("grant", res);
  res = result(H1_V2_TX_RESULT_ACCEPTED);
  res.body.tx_id = 9U;
  emit_result("accepted", res);
  for (i = 0U; i < 5U; ++i) {
    res = result(H1_V2_TX_RESULT_TERMINAL);
    res.body.terminal.tx_id = 9U;
    res.body.terminal.outcome = (uint8_t)i;
    emit_result(terminals[i], res);
  }
  res = result(H1_V2_TX_RESULT_DISARMED);
  memset(res.body.grant_id, 0x33, 16U);
  emit_result("disarmed", res);
  res = result(H1_V2_TX_RESULT_UNCERTAIN);
  res.body.tx_id = 9U;
  emit_result("unknown", res);
  for (i = 1U; i <= 10U; ++i) {
    res = result(H1_V2_TX_RESULT_REJECTED);
    res.body.rejected.reason = (h1_v2_tx_rejection_t)i;
    res.body.rejected.has_context = true;
    res.body.rejected.scope = i == 8U ? old_scope() : scope();
    res.body.rejected.operation =
        i == 7U ? H1_V2_TX_ARM : (i == 2U ? H1_V2_TX_DISARM : H1_V2_TX_MOVE_TO);
    emit_result(rejections[i - 1U], res);
  }
  res = result(H1_V2_TX_RESULT_REJECTED);
  res.body.rejected.reason = H1_V2_TX_INVALID_REQUEST;
  emit_result("malformed", res);
  res = result(H1_V2_TX_RESULT_UNCERTAIN);
  res.metadata.identity.boot = 0U;
  res.metadata.identity.capture_epoch = UINT64_MAX;
  memset(res.metadata.identity.nonce, 255, 16U);
  res.metadata.configuration = UINT64_MAX;
  res.metadata.stream_sequence = UINT64_MAX;
  res.metadata.device_time_us = UINT64_MAX;
  res.body.tx_id = UINT64_MAX;
  emit_result("max_unknown", res);
  res = result(H1_V2_TX_RESULT_GRANT);
  res.metadata.device_time_us = UINT64_MAX - 1U;
  memset(res.body.grant.grant_id, 255, 16U);
  res.body.grant.expires_at_us = UINT64_MAX;
  emit_result("max_grant", res);
  res = result(H1_V2_TX_RESULT_REJECTED);
  res.body.rejected.reason = H1_V2_TX_INVALID_REQUEST;
  res.body.rejected.has_context = true;
  res.body.rejected.scope = old_scope();
  res.body.rejected.operation = H1_V2_TX_MOVE_TO;
  emit_result("invalid_foreign", res);
  return 0;
}

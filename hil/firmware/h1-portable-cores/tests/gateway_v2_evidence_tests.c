/* C-produced synthetic corpus; no device, controller or session owner. */
#include "h1/gateway_evidence_payload_v2.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* Unlike assert, checks remain active with Release/NDEBUG. */
#define CHECK(condition)                                                       \
  do {                                                                         \
    if (!(condition)) {                                                        \
      fprintf(stderr, "check failed line %d: %s\n", __LINE__, #condition);     \
      exit(1);                                                                 \
    }                                                                          \
  } while (0)

static h1_v2_evidence_t base(h1_v2_evidence_kind_t kind) {
  h1_v2_evidence_t v = {0};
  v.metadata.identity.boot = 7U;
  v.metadata.identity.capture_epoch = 3U;
  memset(v.metadata.identity.nonce, 0x11, 16U);
  v.metadata.configuration = 11U;
  v.metadata.stream_sequence = 42U;
  v.metadata.device_time_us = 1000U;
  v.kind = kind;
  return v;
}
static void bad_packet(h1_gateway_packet_v2_t packet) {
  h1_v2_evidence_t out, original;
  memset(&out, 0xa5, sizeof(out));
  memcpy(&original, &out, sizeof(out));
  CHECK(h1_gateway_v2_evidence_decode(&packet, &out) != H1_V2_PAYLOAD_OK);
  CHECK(memcmp(&out, &original, sizeof(out)) == 0);
}
static void bad_value(h1_v2_evidence_t v) {
  h1_gateway_packet_v2_t out, original;
  memset(&out, 0xa5, sizeof(out));
  memcpy(&original, &out, sizeof(out));
  CHECK(h1_gateway_v2_evidence_encode(&v, &out) != H1_V2_PAYLOAD_OK);
  CHECK(memcmp(&out, &original, sizeof(out)) == 0);
}
static void mutate(h1_gateway_packet_v2_t p, size_t offset, uint8_t byte) {
  p.payload[offset] = byte;
  bad_packet(p);
}
static void emit(const char *name, h1_v2_evidence_t v) {
  h1_gateway_packet_v2_t p, decoded, reencoded, bad;
  h1_v2_evidence_t value;
  uint8_t bytes[H1_GATEWAY_MAX_FRAMED_BYTES];
  size_t length, i;
  CHECK(h1_gateway_v2_evidence_encode(&v, &p) == H1_V2_PAYLOAD_OK);
  CHECK(p.type == H1_GATEWAY_V2_EVIDENCE && p.request_id == 0U);
  CHECK(h1_gateway_v2_encode(&p, bytes, sizeof(bytes), &length) ==
        H1_GATEWAY_PACKET_OK);
  CHECK(h1_gateway_v2_decode(bytes, length, &decoded) == H1_GATEWAY_PACKET_OK);
  CHECK(h1_gateway_v2_evidence_decode(&decoded, &value) == H1_V2_PAYLOAD_OK);
  CHECK(h1_gateway_v2_evidence_encode(&value, &reencoded) == H1_V2_PAYLOAD_OK);
  CHECK(reencoded.payload_length == p.payload_length);
  CHECK(memcmp(reencoded.payload, p.payload, p.payload_length) == 0);
  for (i = 0U; i < p.payload_length; ++i) {
    bad = p;
    bad.payload_length = (uint16_t)i;
    bad_packet(bad);
  }
  bad = p;
  bad.payload[bad.payload_length++] = 0U;
  bad_packet(bad);
  bad = p;
  bad.request_id = 1U;
  bad_packet(bad);
  bad = p;
  bad.type = H1_GATEWAY_V2_TX_RESULT;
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
  mutate(p, 56U, 1U);
  mutate(p, 57U, 4U);
  mutate(p, 57U, 255U);
  if (v.kind == H1_V2_EVIDENCE_FRAME) {
    mutate(p, 58U, 2U);
    mutate(p, 59U, 4U);
    mutate(p, 59U, 128U);
    mutate(p, 64U, 9U);
    if (v.body.observation.frame.is_extended) {
      mutate(p, 63U, 32U);
    } else {
      mutate(p, 61U, 8U);
    }
  } else if (v.kind == H1_V2_EVIDENCE_CAPABILITIES) {
    mutate(p, 62U, 3U);
    bad = p;
    memset(bad.payload + 58U, 0, 4U);
    bad_packet(bad);
  } else if (v.kind == H1_V2_EVIDENCE_HEALTH) {
    mutate(p, 58U, 3U);
  } else if (v.kind == H1_V2_EVIDENCE_CONTROLLER) {
    mutate(p, 58U, 4U);
  } else {
    mutate(p, 58U, 2U);
    mutate(p, 63U, 2U);
    if (v.body.loss.count_is_exact) {
      bad = p;
      memset(bad.payload + 59U, 0, 4U);
      bad_packet(bad);
    } else {
      mutate(p, 59U, 1U);
    }
  }
  printf("%s ", name);
  for (i = 0U; i < length; ++i) {
    printf("%02x", bytes[i]);
  }
  putchar('\n');
}
static void invalid_values(void) {
  h1_v2_evidence_t v = base(H1_V2_EVIDENCE_FRAME);
  h1_v2_evidence_t bad;
  h1_gateway_packet_v2_t packet = {0};
  v.body.observation.frame.identifier = 0x101U;
  bad = v;
  bad.metadata.identity.capture_epoch = 0U;
  bad_value(bad);
  bad = v;
  memset(bad.metadata.identity.nonce, 0, 16U);
  bad_value(bad);
  bad = v;
  bad.kind = (h1_v2_evidence_kind_t)0x101;
  bad_value(bad);
  bad = v;
  bad.body.observation.capture_point = (h1_v2_capture_point_t)0x100;
  bad_value(bad);
  bad = v;
  bad.body.observation.frame.identifier = 0x800U;
  bad_value(bad);
  bad = v;
  bad.body.observation.frame.is_extended = true;
  bad.body.observation.frame.identifier = 0x20000000U;
  bad_value(bad);
  bad = v;
  bad.body.observation.frame.dlc = 9U;
  bad_value(bad);
  bad = base(H1_V2_EVIDENCE_CAPABILITIES);
  bad_value(bad);
  bad = base(H1_V2_EVIDENCE_HEALTH);
  bad.body.health = (h1_v2_health_t)0x100;
  bad_value(bad);
  bad = base(H1_V2_EVIDENCE_CONTROLLER);
  bad.body.controller = (h1_v2_controller_t)0x100;
  bad_value(bad);
  bad = base(H1_V2_EVIDENCE_LOSS);
  bad.body.loss.count_is_exact = true;
  bad_value(bad);
  bad.body.loss.count_is_exact = false;
  bad.body.loss.count = 1U;
  bad_value(bad);
  bad.body.loss.count = 0U;
  bad.body.loss.reason = (h1_v2_loss_reason_t)0x100;
  bad_value(bad);
  CHECK(h1_gateway_v2_evidence_encode(NULL, &packet) != H1_V2_PAYLOAD_OK);
  CHECK(h1_gateway_v2_evidence_encode(&v, NULL) != H1_V2_PAYLOAD_OK);
  CHECK(h1_gateway_v2_evidence_decode(NULL, &v) != H1_V2_PAYLOAD_OK);
  CHECK(h1_gateway_v2_evidence_decode(&packet, NULL) != H1_V2_PAYLOAD_OK);
}
static void classic_boundaries(void) {
  unsigned form, length, endpoint;
  for (form = 0U; form < 4U; ++form) {
    for (length = 0U; length <= 8U; ++length) {
      for (endpoint = 0U; endpoint < 2U; ++endpoint) {
        h1_v2_evidence_t v = base(H1_V2_EVIDENCE_FRAME), out;
        h1_gateway_packet_v2_t p, again;
        h1_can_frame_t *f = &v.body.observation.frame;
        f->is_extended = (form & 1U) != 0U;
        f->is_remote = (form & 2U) != 0U;
        f->identifier =
            endpoint == 0U ? 0U : (f->is_extended ? 0x1fffffffU : 0x7ffU);
        f->dlc = (uint8_t)length;
        memset(f->data, 0x55, sizeof(f->data));
        CHECK(h1_gateway_v2_evidence_encode(&v, &p) == H1_V2_PAYLOAD_OK);
        CHECK(h1_gateway_v2_evidence_decode(&p, &out) == H1_V2_PAYLOAD_OK);
        CHECK(out.body.observation.frame.identifier == f->identifier);
        CHECK(out.body.observation.frame.is_extended == f->is_extended);
        CHECK(out.body.observation.frame.is_remote == f->is_remote);
        CHECK(out.body.observation.frame.dlc == f->dlc);
        CHECK(h1_gateway_v2_evidence_encode(&out, &again) == H1_V2_PAYLOAD_OK);
        CHECK(p.payload_length == again.payload_length);
        CHECK(memcmp(p.payload, again.payload, p.payload_length) == 0);
      }
    }
  }
}
int main(void) {
  h1_v2_evidence_t v;
  unsigned i;
  const char *health_names[] = {"ready", "degraded", "faulted"};
  const char *controller_names[] = {"stopped", "running", "passive", "bus_off"};
  invalid_values();
  classic_boundaries();
  puts("# cansim-gateway-evidence-payload-v2");
  v = base(H1_V2_EVIDENCE_FRAME);
  v.body.observation.frame.identifier = 0x101U;
  v.body.observation.frame.dlc = 8U;
  for (i = 0U; i < 7U; ++i) {
    v.body.observation.frame.data[i] = (uint8_t)i;
  }
  v.body.observation.frame.data[7] = 255U;
  emit("standard", v);
  v.body.observation.frame.is_extended = true;
  emit("extended", v);
  v.body.observation.frame.is_extended = false;
  v.body.observation.frame.is_remote = true;
  emit("remote", v);
  v.body.observation.frame.is_extended = true;
  emit("extended_remote", v);
  v.body.observation.frame.is_extended = false;
  v.body.observation.frame.is_remote = false;
  v.body.observation.frame.dlc = 0U;
  emit("empty", v);
  v.body.observation.frame.dlc = 8U;
  v.body.observation.capture_point = H1_V2_CAPTURE_LOCAL_ECHO;
  emit("echo", v);
  v = base(H1_V2_EVIDENCE_CAPABILITIES);
  v.body.nominal_bitrate_bps = 500000U;
  emit("capabilities", v);
  v = base(H1_V2_EVIDENCE_HEALTH);
  for (i = 0U; i < 3U; ++i) {
    v.body.health = (h1_v2_health_t)i;
    emit(health_names[i], v);
  }
  v = base(H1_V2_EVIDENCE_CONTROLLER);
  for (i = 0U; i < 4U; ++i) {
    v.body.controller = (h1_v2_controller_t)i;
    emit(controller_names[i], v);
  }
  v = base(H1_V2_EVIDENCE_LOSS);
  emit("loss_unknown", v);
  v.body.loss.count_is_exact = true;
  v.body.loss.count = UINT32_MAX;
  emit("loss_exact", v);
  v.body.loss.count = 2U;
  v.body.loss.reason = H1_V2_LOSS_EGRESS_QUEUE;
  emit("loss_queue", v);
  v = base(H1_V2_EVIDENCE_CAPABILITIES);
  v.body.nominal_bitrate_bps = 500000U;
  v.metadata.identity.capture_epoch = 4U;
  memset(v.metadata.identity.nonce, 0x22, 16U);
  emit("other_session", v);
  v.metadata.identity.boot = 0U;
  v.metadata.identity.capture_epoch = UINT64_MAX;
  memset(v.metadata.identity.nonce, 0xff, 16U);
  v.metadata.configuration = UINT64_MAX;
  v.metadata.stream_sequence = UINT64_MAX;
  v.metadata.device_time_us = UINT64_MAX;
  v.body.nominal_bitrate_bps = UINT32_MAX;
  emit("maxima", v);
  return 0;
}

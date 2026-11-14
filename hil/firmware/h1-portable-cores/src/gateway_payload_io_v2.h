#ifndef CANSIM_GATEWAY_PAYLOAD_IO_V2_H
#define CANSIM_GATEWAY_PAYLOAD_IO_V2_H
#include "h1/gateway_evidence_payload_v2.h"

/* Private bounded cursors shared by receive evidence (v2/v3) and v2 TX results. One R1
 * metadata layout/provenance implementation prevents drift between the lanes.
 */
typedef struct {
  const uint8_t *bytes;
  size_t length, position;
  bool valid;
} reader_t;
typedef struct {
  uint8_t *bytes;
  size_t position;
  bool valid;
  size_t capacity;
} writer_t;
static inline uint8_t get_byte(reader_t *r) {
  if (!r->valid || r->position >= r->length) {
    r->valid = false;
    return 0U;
  }
  return r->bytes[r->position++];
}
static inline uint64_t get_integer(reader_t *r, size_t width) {
  uint64_t value = 0U;
  size_t i;
  for (i = 0U; i < width; ++i) {
    value |= (uint64_t)get_byte(r) << (8U * i);
  }
  return value;
}
static inline void put_byte(writer_t *w, uint8_t value) {
  if (!w->valid || w->position >= w->capacity) {
    w->valid = false;
    return;
  }
  w->bytes[w->position++] = value;
}
static inline void put_integer(writer_t *w, uint64_t value, size_t width) {
  size_t i;
  for (i = 0U; i < width; ++i) {
    put_byte(w, (uint8_t)(value >> (8U * i)));
  }
}
static inline void get_token(reader_t *r, uint8_t token[16]) {
  size_t i;
  for (i = 0U; i < 16U; ++i) {
    token[i] = get_byte(r);
  }
}
static inline void put_token(writer_t *w, const uint8_t token[16]) {
  size_t i;
  for (i = 0U; i < 16U; ++i) {
    put_byte(w, token[i]);
  }
}
static inline bool valid_token(const uint8_t token[16]) {
  size_t i;
  for (i = 0U; i < 16U; ++i) {
    if (token[i] != 0U) {
      return true;
    }
  }
  return false;
}
static inline bool valid_identity(h1_v2_identity_t value) {
  return value.capture_epoch != 0U && valid_token(value.nonce);
}
static inline h1_v2_identity_t get_identity(reader_t *r) {
  h1_v2_identity_t value;
  value.boot = get_integer(r, 8U);
  value.capture_epoch = get_integer(r, 8U);
  get_token(r, value.nonce);
  return value;
}
static inline void put_identity(writer_t *w, h1_v2_identity_t value) {
  put_integer(w, value.boot, 8U);
  put_integer(w, value.capture_epoch, 8U);
  put_token(w, value.nonce);
}
static inline h1_v2_evidence_metadata_t get_metadata(reader_t *r) {
  h1_v2_evidence_metadata_t value;
  value.identity = get_identity(r);
  value.configuration = get_integer(r, 8U);
  value.stream_sequence = get_integer(r, 8U);
  value.device_time_us = get_integer(r, 8U);
  if (get_byte(r) != 0U) {
    r->valid = false;
  }
  return value;
}
static inline void put_metadata(writer_t *w, h1_v2_evidence_metadata_t value) {
  put_identity(w, value.identity);
  put_integer(w, value.configuration, 8U);
  put_integer(w, value.stream_sequence, 8U);
  put_integer(w, value.device_time_us, 8U);
  put_byte(w, 0U);
}
#endif

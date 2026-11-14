#include "telemetry.h"
#include <stddef.h>
#include <string.h>
void telemetry_revoke(telemetry_t *p) {
  if (p)
    p->closed = true;
}
void telemetry_fail(telemetry_t *p) {
  if (p) {
    p->failed = true;
    p->closed = true;
  }
}
static bool tick(telemetry_t *p, uint64_t now) {
  if (!p || !p->used || p->closed)
    return false;
  if (now < p->last_ms || now >= p->deadline) {
    telemetry_fail(p);
    return false;
  }
  p->last_ms = now;
  return true;
}
bool telemetry_prepare(telemetry_t *p, uint32_t sequence, uint16_t value,
                       uint64_t now) {
  if (!p || p->used || p->closed || !sequence ||
      now > UINT64_MAX - TELEMETRY_WINDOW_MS)
    return false;
  p->used = true;
  p->sequence = sequence;
  p->value = value;
  p->last_ms = now;
  p->deadline = now + TELEMETRY_WINDOW_MS;
  return true;
}
bool telemetry_go(telemetry_t *p, uint64_t now) {
  if (!tick(p, now) || p->started)
    return false;
  p->started = true;
  p->next_ms = now;
  return true;
}
bool telemetry_next(telemetry_t *p, uint64_t now, telemetry_frame_t *out) {
  if (!out || !tick(p, now) || !p->started || p->inflight || now < p->next_ms ||
      p->attempted >= TELEMETRY_COUNT)
    return false;
  if (now > UINT64_MAX - TELEMETRY_INTERVAL_MS) {
    telemetry_fail(p);
    return false;
  }
  telemetry_frame_t f = {0};
  f.index = p->attempted;
  f.data[0] = 1;
  f.data[1] = 3;
  for (unsigned i = 0; i < 4; i++)
    f.data[2 + i] = (uint8_t)(p->sequence >> (8 * i));
  f.data[6] = (uint8_t)p->value;
  f.data[7] = (uint8_t)(p->value >> 8);
  f.data[8] = f.index;
  for (unsigned i = 9; i < TELEMETRY_LENGTH; i++)
    f.data[i] = (uint8_t)(f.index + i);
  p->pending_index = p->attempted++;
  p->inflight = true;
  p->next_ms = now + TELEMETRY_INTERVAL_MS;
  *out = f;
  return true;
}
bool telemetry_complete(telemetry_t *p, unsigned index, bool success,
                        uint64_t now) {
  if (!tick(p, now))
    return false;
  if (!p->inflight || p->pending_index != index || !success) {
    telemetry_fail(p);
    return false;
  }
  p->inflight = false;
  p->completed++;
  if (p->completed == TELEMETRY_COUNT)
    p->closed = true;
  return true;
}

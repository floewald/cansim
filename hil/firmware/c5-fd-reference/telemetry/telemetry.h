#ifndef C5_FINITE_TELEMETRY_H
#define C5_FINITE_TELEMETRY_H
#include <stdbool.h>
#include <stdint.h>
enum {
  TELEMETRY_COUNT = 20,
  TELEMETRY_INTERVAL_MS = 100,
  TELEMETRY_WINDOW_MS = 5000,
  TELEMETRY_CAN_ID = 0x512,
  TELEMETRY_LENGTH = 64
};
typedef struct {
  uint8_t index, data[TELEMETRY_LENGTH];
} telemetry_frame_t;
typedef struct {
  bool used, started, closed, failed, inflight;
  uint32_t sequence;
  uint16_t value;
  uint8_t attempted, completed, pending_index;
  uint64_t deadline, last_ms, next_ms;
} telemetry_t;
/* Zero initialize once per boot. Only an explicit PREP can create one window.
 */
bool telemetry_prepare(telemetry_t *, uint32_t sequence, uint16_t value,
                       uint64_t now_ms);
bool telemetry_go(telemetry_t *, uint64_t now_ms);
/* Reserves one immutable known frame before the SDK call; never retry it. */
bool telemetry_next(telemetry_t *, uint64_t now_ms, telemetry_frame_t *);
bool telemetry_complete(telemetry_t *, unsigned index, bool success,
                        uint64_t now_ms);
void telemetry_revoke(telemetry_t *);
void telemetry_fail(telemetry_t *);
#endif

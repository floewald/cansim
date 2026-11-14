#include "telemetry.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>
static void begin(telemetry_t *p) {
  memset(p, 0, sizeof(*p));
  assert(telemetry_prepare(p, 123, 677, 1000));
  assert(!telemetry_prepare(p, 123, 677, 1001));
  assert(telemetry_go(p, 1100));
  assert(!telemetry_go(p, 1101));
}
int main(void) {
  telemetry_t p = {0};
  telemetry_frame_t f;
  assert(!telemetry_next(&p, 1000, &f));
  assert(!telemetry_go(&p, 1000));
  assert(!telemetry_prepare(&p, 0, 677, 1000));
  assert(!p.used);
  begin(&p);
  for (unsigned i = 0; i < 20; i++) {
    uint64_t now = 1200 + 100 * i;
    assert(telemetry_next(&p, now, &f));
    assert(f.index == i && f.data[0] == 1 && f.data[1] == 3);
    assert(f.data[2] == 123 && f.data[3] == 0 && f.data[6] == 0xa5 &&
           f.data[7] == 2 && f.data[8] == i);
    for (unsigned j = 9; j < 64; j++)
      assert(f.data[j] == (uint8_t)(i + j));
    assert(!telemetry_next(&p, now, &f));
    assert(telemetry_complete(&p, i, true, now + 1));
    assert(!telemetry_next(&p, now + 99, &f));
    printf("frame%u ", i);
    for (unsigned j = 0; j < 64; j++)
      printf("%02x", f.data[j]);
    puts("");
  }
  assert(p.completed == 20 && p.attempted == 20 && p.closed && !p.failed);
  assert(!telemetry_next(&p, 4000, &f));
  assert(!telemetry_prepare(&p, 124, 677, 4000));
  begin(&p);
  assert(telemetry_next(&p, 1200, &f));
  assert(!telemetry_complete(&p, 1, true, 1201));
  assert(p.failed && p.closed);
  begin(&p);
  assert(telemetry_next(&p, 1200, &f));
  assert(!telemetry_complete(&p, 0, false, 1201));
  assert(!telemetry_next(&p, 1400, &f));
  begin(&p);
  assert(telemetry_next(&p, 1200, &f));
  assert(telemetry_complete(&p, 0, true, 1800));
  assert(telemetry_next(&p, 1800, &f));
  assert(telemetry_complete(&p, 1, true, 1800));
  assert(!telemetry_next(&p, 1801, &f));
  begin(&p);
  assert(telemetry_next(&p, 1200, &f));
  assert(telemetry_complete(&p, 0, true, 1201));
  assert(!telemetry_complete(&p, 0, true, 1202));
  assert(p.failed);
  begin(&p);
  assert(!telemetry_next(&p, 1099, &f));
  assert(p.failed);
  begin(&p);
  assert(!telemetry_next(&p, 6000, &f));
  assert(p.failed && p.used);
  memset(&p, 0, sizeof(p));
  assert(!telemetry_prepare(&p, 123, 677, UINT64_MAX - 4999));
  assert(!p.used);
  begin(&p);
  telemetry_revoke(&p);
  assert(!telemetry_next(&p, 1200, &f));
  assert(!telemetry_prepare(&p, 124, 677, 1300));
  begin(&p);
  telemetry_fail(&p);
  assert(p.failed && p.closed);
  assert(!telemetry_next(&p, 1200, &f));
  memset(&p, 0, sizeof(p));
  assert(telemetry_prepare(&p, 123, 677, UINT64_MAX - 5000));
  assert(telemetry_go(&p, UINT64_MAX - 2));
  assert(!telemetry_next(&p, UINT64_MAX - 1, &f));
  assert(p.failed && p.attempted == 0);
  return 0;
}

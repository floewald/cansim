/* Actual request bytes and runtime replies for the CLI composition test. */
#include "h1/gateway_rx_runtime_v2.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define CHECK(c)                                                               \
  do {                                                                         \
    if (!(c)) {                                                                \
      fprintf(stderr, "line %d: %s\n", __LINE__, #c);                          \
      exit(1);                                                                 \
    }                                                                          \
  } while (0)
static unsigned read_index, write_index;
static void emit(const char *kind, unsigned index, const uint8_t *bytes,
                 size_t n) {
  size_t i;
  printf("%s.%u ", kind, index);
  for (i = 0U; i < n; ++i)
    printf("%02x", bytes[i]);
  putchar('\n');
}
static size_t writer(void *context, const uint8_t *bytes, size_t n) {
  (void)context;
  emit("read", read_index++, bytes, n);
  return n;
}
static void drain(h1_v2_rx_runtime_t *r) {
  unsigned i;
  for (i = 0U; i < 6U; ++i) {
    h1_v2_rx_write_result_t result =
        h1_v2_rx_runtime_write_next(r, writer, NULL);
    if (result == H1_V2_RX_WRITE_IDLE)
      return;
    CHECK(result == H1_V2_RX_WRITE_COMPLETE);
  }
  CHECK(false);
}
static void request(h1_v2_rx_runtime_t *r, h1_v2_session_message_t m,
                    uint64_t now) {
  h1_gateway_packet_v2_t p;
  uint8_t bytes[H1_GATEWAY_MAX_FRAMED_BYTES];
  size_t n, i;
  CHECK(h1_gateway_v2_payload_encode(&m, &p) == H1_V2_PAYLOAD_OK);
  CHECK(h1_gateway_v2_encode(&p, bytes, sizeof(bytes), &n) ==
        H1_GATEWAY_PACKET_OK);
  emit("write", write_index++, bytes, n);
  for (i = 0U; i < n; ++i)
    CHECK(h1_v2_rx_runtime_receive_byte(r, bytes[i], now) ==
          (i + 1U == n ? H1_V2_RX_PREPARED : H1_V2_RX_WAITING));
  drain(r);
}
int main(void) {
  h1_v2_rx_runtime_t r;
  h1_v2_session_message_t m = {0};
  h1_can_frame_t f = {0};
  puts("# cansim-session-v2-rx-cli");
  CHECK(h1_v2_rx_runtime_init(&r, 7U, 11U, 500000U));
  m.type = H1_GATEWAY_V2_DISCOVER;
  m.request_id = 1U;
  request(&r, m, 90U);
  m.type = H1_GATEWAY_V2_START;
  m.request_id = 99U;
  m.body.proposal.boot = 7U;
  m.body.proposal.predecessor_epoch = 0U;
  memset(m.body.proposal.nonce, 0x11, 16U);
  request(&r, m, 100U);
  f.identifier = 0x101U;
  f.dlc = 2U;
  f.data[0] = 0x55U;
  f.data[1] = 0xaaU;
  CHECK(h1_v2_rx_runtime_observe(&r, &f, 110U));
  drain(&r);
  memset(&m, 0, sizeof(m));
  m.type = H1_GATEWAY_V2_STOP;
  m.request_id = 100U;
  m.body.identity = r.identity;
  request(&r, m, 120U);
  CHECK(r.state == H1_V2_STOPPED);
  return 0;
}

#ifndef CANSIM_GATEWAY_RX_RUNTIME_V3_H
#define CANSIM_GATEWAY_RX_RUNTIME_V3_H
#include "h1/gateway_evidence_payload_v3.h"
#include "h1/gateway_session_payload_v3.h"

/* RX-only production component, not an ESP binding or a parallel fake runtime.
 * One serialized owner; fields are owned by this component after init. */
enum { H1_V3_RX_QUEUE_CAPACITY = 4 };
typedef enum {
  H1_V3_RX_FAILURE_NONE = 0,
  H1_V3_RX_FAILURE_WRITE,
  H1_V3_RX_FAILURE_CAPACITY,
  H1_V3_RX_FAILURE_CLOCK,
  H1_V3_RX_FAILURE_SEQUENCE,
  H1_V3_RX_FAILURE_CONFIG,
  H1_V3_RX_FAILURE_SOURCE
} h1_v3_rx_failure_t;
typedef enum {
  H1_V3_RX_WAITING = 0,
  H1_V3_RX_PREPARED,
  H1_V3_RX_DUPLICATE_PENDING,
  H1_V3_RX_BUSY,
  H1_V3_RX_INVALID
} h1_v3_rx_receive_result_t;
typedef enum {
  H1_V3_RX_WRITE_IDLE = 0,
  H1_V3_RX_WRITE_COMPLETE,
  H1_V3_RX_WRITE_FAILED,
  H1_V3_RX_WRITE_BUSY
} h1_v3_rx_write_result_t;
typedef struct {
  h1_gateway_v3_stream_t stream;
  h1_v2_capture_state_t state;
  h1_v3_rx_failure_t failure;
  uint64_t boot, configuration, capture_epoch, next_sequence, last_time_us;
  h1_v3_capabilities_t capabilities;
  uint32_t omitted_observations;
  h1_v2_identity_t identity;
  h1_gateway_packet_v3_t queue[H1_V3_RX_QUEUE_CAPACITY], reply;
  h1_gateway_packet_v3_t failed_report;
  bool failed_report_pending, output_closed, discard_failed_prefix;
  size_t head, count, reply_prefix_remaining;
  bool reply_pending, writing, have_clock, have_ready, have_stopped;
  /* Immutable typed receipts, separate from their next writer slot. */
  h1_v3_session_message_t pending_message, cached_ready, cached_stopped;
  uint8_t reply_effect; /* internal: 0 none, 1 activate, 2 close */
} h1_v3_rx_runtime_t;

/* Initialize once per device boot, never on host replacement or reconnect.
 * Reinitializing the same boot would erase its epoch/sequence history. */
bool h1_v3_rx_runtime_init(h1_v3_rx_runtime_t *runtime, uint64_t boot,
                           uint64_t configuration,
                           h1_v3_capabilities_t capabilities);
h1_v3_rx_receive_result_t
h1_v3_rx_runtime_receive(h1_v3_rx_runtime_t *runtime,
                         const h1_gateway_packet_v3_t *packet, uint64_t now_us);
h1_v3_rx_receive_result_t
h1_v3_rx_runtime_receive_byte(h1_v3_rx_runtime_t *runtime, uint8_t byte,
                              uint64_t now_us);
bool h1_v3_rx_runtime_observe(h1_v3_rx_runtime_t *runtime,
                              const h1_v3_can_frame_t *frame,
                              uint64_t software_receive_us);
/* Platform-detected source uncertainty closes ordinary admission/output,
 * retaining the prefix. Fresh passive Discover can report Failed until a write
 * is uncertain. No count or clean Stop is fabricated; host Stop times out. Like
 * other mutators, rejects writer-callback reentry without mutation. */
bool h1_v3_rx_runtime_source_failed(h1_v3_rx_runtime_t *runtime);

/* Reports complete accepted bytes, not peer receipt or flush. Short/error
 * result permanently faults this instance and retains the unconfirmed packet.
 * Callback cannot reenter mutation; no TX/controller callback exists here. */
typedef size_t (*h1_v3_rx_write_fn)(void *context, const uint8_t *bytes,
                                    size_t length);
h1_v3_rx_write_result_t
h1_v3_rx_runtime_write_next(h1_v3_rx_runtime_t *runtime,
                            h1_v3_rx_write_fn write_bytes, void *context);
#endif

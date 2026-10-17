#ifndef CANSIM_GATEWAY_GUARDED_RUNTIME_V2_H
#define CANSIM_GATEWAY_GUARDED_RUNTIME_V2_H
#include "h1/gateway_rx_runtime_v2.h"
#include "h1/gateway_tx_payload_v2.h"
#include "h1/gateway_tx_session.h"
/* One serialized owner of RX, policy and controller ordering. All operations
 * must use this wrapper, not its embedded fields or raw RX entrypoints.
 * Init once per boot. The opt-in ESP profile binds these same operations;
 * selecting this core alone supplies no physical authority. */
typedef struct {
  h1_v2_rx_runtime_t rx;
  h1_gateway_tx_session_t authority;
  h1_v2_tx_request_t intent, accepted;
  h1_v2_session_message_t pending_stop;
  h1_v2_stopped_t disposition;
  /* Source-fault diagnostics never drain/reuse the frozen evidence outbox.
   * One slot, same serialized writer; an uncertain diagnostic write closes it. */
  h1_gateway_v2_stream_t diagnostic_stream;
  h1_gateway_packet_v2_t diagnostic_reply;
  bool diagnostic_enabled, diagnostic_pending;
  uint64_t next_grant, next_tx_id, controller_tx_id;
  bool intent_pending, controller_live, uncertain, stop_pending, busy;
} h1_v2_guarded_runtime_t;
bool h1_v2_guarded_init(h1_v2_guarded_runtime_t *r, uint64_t boot,
                        uint64_t configuration, uint32_t bitrate);
h1_v2_rx_receive_result_t h1_v2_guarded_receive(h1_v2_guarded_runtime_t *r,
                                                const h1_gateway_packet_v2_t *p,
                                                uint64_t now);
h1_v2_rx_receive_result_t h1_v2_guarded_receive_byte(h1_v2_guarded_runtime_t *r,
                                                     uint8_t byte,
                                                     uint64_t now);
bool h1_v2_guarded_observe(h1_v2_guarded_runtime_t *r,
                           const h1_can_frame_t *frame, uint64_t now);
/* Platform failure invalidates permission, retaining intent/controller IDs.
 * No reinitialization, implicit abort, delivered outcome or clean Stop.
 * Only the initial Source failure enables passive Discover/Failed reporting;
 * transport/other failures cannot enable or reopen that diagnostic writer. */
bool h1_v2_guarded_source_failed(h1_v2_guarded_runtime_t *r);
h1_v2_rx_write_result_t h1_v2_guarded_write_next(h1_v2_guarded_runtime_t *r,
                                                 h1_v2_rx_write_fn write,
                                                 void *context);
/* False enqueue MUST mean definitely not accepted, never ambiguous acceptance.
 * Exactly one callback; final expiry/one-use guard runs immediately before it.
 * True dispatch means controller accepted, not ECU effect or completion. */
bool h1_v2_guarded_dispatch(h1_v2_guarded_runtime_t *r, uint64_t now,
                            h1_gateway_tx_enqueue_fn enqueue, void *context);
/* Supplied by the same owner after enqueue returns. Unknown does not release
 * work. Known outcome 0..4 is explicit platform terminal evidence, not a guess
 * from elapsed time/Disarm. Wrong/repeated completion cannot retire new work.
 */
bool h1_v2_guarded_complete(h1_v2_guarded_runtime_t *r, uint64_t tx_id,
                            bool unknown, uint8_t outcome, uint64_t now);
#endif

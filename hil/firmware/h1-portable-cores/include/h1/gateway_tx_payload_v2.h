#ifndef CANSIM_GATEWAY_TX_PAYLOAD_V2_H
#define CANSIM_GATEWAY_TX_PAYLOAD_V2_H
#include "h1/gateway_evidence_payload_v2.h"

/* T1-T5: pure guarded motor grammar, not live authority or controller I/O. */
typedef struct {
  h1_v2_identity_t identity;
  uint64_t configuration;
} h1_v2_tx_scope_t;
typedef enum {
  H1_V2_TX_ARM = 1,
  H1_V2_TX_MOVE_TO = 2,
  H1_V2_TX_DISARM = 3
} h1_v2_tx_operation_t;
typedef struct {
  uint32_t request_id;
  h1_v2_tx_scope_t scope;
  h1_v2_tx_operation_t operation;
  uint8_t grant_id[16];  /* inactive for Arm, never serialized there */
  uint16_t target_ticks; /* meaningful only for MoveTo; enabled is exactly 1 */
} h1_v2_tx_request_t;
typedef enum {
  H1_V2_TX_RESULT_GRANT = 1,
  H1_V2_TX_RESULT_ACCEPTED = 2,
  H1_V2_TX_RESULT_TERMINAL = 3,
  H1_V2_TX_RESULT_DISARMED = 4,
  H1_V2_TX_RESULT_REJECTED = 5,
  H1_V2_TX_RESULT_UNCERTAIN = 6
} h1_v2_tx_result_kind_t;
typedef enum {
  H1_V2_TX_NOT_ARMED = 1,
  H1_V2_TX_GRANT_MISMATCH = 2,
  H1_V2_TX_EXPIRED = 3,
  H1_V2_TX_CONSUMED = 4,
  H1_V2_TX_INVALID_REQUEST = 5,
  H1_V2_TX_QUEUE_UNAVAILABLE = 6,
  H1_V2_TX_CONTROLLER_FAULT = 7,
  H1_V2_TX_STALE_SCOPE = 8,
  H1_V2_TX_SESSION_FENCED = 9,
  H1_V2_TX_CAPACITY = 10
} h1_v2_tx_rejection_t;
typedef struct {
  uint32_t request_id;
  h1_v2_evidence_metadata_t metadata; /* evidence lane, not rejected scope */
  h1_v2_tx_result_kind_t kind;
  union {
    struct {
      uint8_t grant_id[16];
      uint64_t expires_at_us;
    } grant;
    uint64_t tx_id; /* Accepted/Uncertain; uncertainty never retires work */
    struct {
      uint64_t tx_id;
      uint8_t outcome; /* known only: 0..4 */
    } terminal;
    uint8_t grant_id[16]; /* Disarmed: grant invalidation, not actuator stop */
    struct {
      h1_v2_tx_rejection_t reason;
      bool has_context;
      /* Inactive when has_context is false; no invented request identity. */
      h1_v2_tx_scope_t scope;
      h1_v2_tx_operation_t operation;
    } rejected;
  } body;
} h1_v2_tx_result_t;

/* All failures leave output unchanged. No state, retry, clock or CAN action. */
h1_v2_payload_result_t
h1_gateway_v2_tx_request_encode(const h1_v2_tx_request_t *value,
                                h1_gateway_packet_v2_t *out_packet);
h1_v2_payload_result_t
h1_gateway_v2_tx_request_decode(const h1_gateway_packet_v2_t *packet,
                                h1_v2_tx_request_t *out_value);
h1_v2_payload_result_t
h1_gateway_v2_tx_result_encode(const h1_v2_tx_result_t *value,
                               h1_gateway_packet_v2_t *out_packet);
h1_v2_payload_result_t
h1_gateway_v2_tx_result_decode(const h1_gateway_packet_v2_t *packet,
                               h1_v2_tx_result_t *out_value);
#endif

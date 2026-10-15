#ifndef CANSIM_GATEWAY_EVIDENCE_PAYLOAD_V2_H
#define CANSIM_GATEWAY_EVIDENCE_PAYLOAD_V2_H
#include "h1/can_frame.h"
#include "h1/gateway_session_payload_v2.h"

/* R1-R4: docs/architecture/gateway-evidence-payload-v2.md.
 * Identity/clock fields are wire values, not admitted current physical facts.
 */
typedef struct {
  h1_v2_identity_t identity;
  uint64_t configuration, stream_sequence, device_time_us;
} h1_v2_evidence_metadata_t;
typedef enum {
  H1_V2_EVIDENCE_FRAME = 1,
  H1_V2_EVIDENCE_CAPABILITIES = 2,
  H1_V2_EVIDENCE_HEALTH = 3,
  H1_V2_EVIDENCE_CONTROLLER = 5,
  H1_V2_EVIDENCE_LOSS = 6,
} h1_v2_evidence_kind_t;
typedef enum {
  H1_V2_CAPTURE_BUS = 0,
  H1_V2_CAPTURE_LOCAL_ECHO = 1
} h1_v2_capture_point_t;
typedef enum {
  H1_V2_HEALTH_READY = 0,
  H1_V2_HEALTH_DEGRADED = 1,
  H1_V2_HEALTH_FAULTED = 2
} h1_v2_health_t;
typedef enum {
  H1_V2_CONTROLLER_STOPPED = 0,
  H1_V2_CONTROLLER_RUNNING = 1,
  H1_V2_CONTROLLER_PASSIVE = 2,
  H1_V2_CONTROLLER_BUS_OFF = 3
} h1_v2_controller_t;
typedef enum {
  H1_V2_LOSS_CONTROLLER_RECEIVE = 0,
  H1_V2_LOSS_EGRESS_QUEUE = 1
} h1_v2_loss_reason_t;
typedef struct {
  h1_v2_evidence_metadata_t metadata;
  h1_v2_evidence_kind_t kind;
  union {
    struct {
      h1_v2_capture_point_t capture_point;
      /* Classic only. Remote data and bytes beyond DLC are inactive
       * struct storage, never serialized as zero padding. */
      h1_can_frame_t frame;
    } observation;
    uint32_t nominal_bitrate_bps;
    h1_v2_health_t health;
    h1_v2_controller_t controller;
    struct {
      bool count_is_exact;
      uint32_t count; /* positive if exact, zero if Unknown */
      h1_v2_loss_reason_t reason;
    } loss;
  } body;
} h1_v2_evidence_t;

/* Exact unsolicited Evidence grammar. Rejection leaves output unchanged.
 * No I/O, sequence advancement, canonical mapping, readiness or TX authority.
 */
h1_v2_payload_result_t
h1_gateway_v2_evidence_encode(const h1_v2_evidence_t *value,
                              h1_gateway_packet_v2_t *out_packet);
h1_v2_payload_result_t
h1_gateway_v2_evidence_decode(const h1_gateway_packet_v2_t *packet,
                              h1_v2_evidence_t *out_value);
#endif

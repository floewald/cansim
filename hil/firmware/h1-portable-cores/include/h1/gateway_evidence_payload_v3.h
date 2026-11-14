#ifndef CANSIM_GATEWAY_EVIDENCE_PAYLOAD_V3_H
#define CANSIM_GATEWAY_EVIDENCE_PAYLOAD_V3_H
#include "h1/gateway_evidence_payload_v2.h"
#include "h1/gateway_packet_v3.h"

/* Wire 3.0 uses the unchanged identity/clock/health/loss values, but a
 * separate FD-capable frame and explicit rate capability report. */
typedef struct {
    uint32_t identifier;
    bool is_extended, is_remote, is_fd, bit_rate_switch, error_state_indicator;
    uint8_t dlc;
    uint8_t data[64];
} h1_v3_can_frame_t;
typedef struct {
  h1_v2_evidence_metadata_t metadata;
  h1_v2_evidence_kind_t kind;
  union {
    struct {
      h1_v2_capture_point_t capture_point;
      /* Remote data and bytes beyond the DLC length are inactive
       * struct storage, never serialized as zero padding. */
      h1_v3_can_frame_t frame;
    } observation;
    struct {
      bool supports_classic_can, supports_can_fd;
      uint32_t nominal_bitrate_bps, data_bitrate_bps; /* zero data iff Classic-only */
    } capabilities;
    h1_v2_health_t health;
    h1_v2_controller_t controller;
    struct {
      bool count_is_exact;
      uint32_t count; /* positive if exact, zero if Unknown */
      h1_v2_loss_reason_t reason;
    } loss;
  } body;
} h1_v3_evidence_t;

/* Exact unsolicited Evidence grammar. Rejection leaves output unchanged.
 * No I/O, sequence advancement, canonical mapping, readiness or TX authority.
 */
h1_v2_payload_result_t
h1_gateway_v3_evidence_encode(const h1_v3_evidence_t *value,
                              h1_gateway_packet_v3_t *out_packet);
h1_v2_payload_result_t
h1_gateway_v3_evidence_decode(const h1_gateway_packet_v3_t *packet,
                              h1_v3_evidence_t *out_value);
#endif

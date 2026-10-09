#ifndef CANSIM_H1_GATEWAY_PAYLOAD_H
#define CANSIM_H1_GATEWAY_PAYLOAD_H

#include <stdbool.h>
#include <stdint.h>

#include "h1/can_frame.h"
#include "h1/gateway_packet.h"

enum {
    H1_GATEWAY_METADATA_BYTES = 33,
    H1_GATEWAY_CAPABILITY_BODY_BYTES = 5,
    H1_GATEWAY_CAPABILITY_CLASSIC_CAN = 1,
    H1_GATEWAY_EVENT_OBSERVED_CLASSIC = 1,
    H1_GATEWAY_EVENT_HEALTH = 3,
    H1_GATEWAY_EVENT_CONTROLLER_STATE = 5,
    H1_GATEWAY_EVENT_LOSS = 6,
};

typedef enum {
    H1_GATEWAY_TIMESTAMP_SOFTWARE_RECEIVE = 0,
} h1_gateway_timestamp_provenance_t;

typedef struct {
    uint64_t boot_id;
    uint64_t configuration_epoch;
    uint64_t stream_sequence;
    uint64_t device_time_us;
    h1_gateway_timestamp_provenance_t timestamp_provenance;
} h1_gateway_event_metadata_t;

typedef enum {
    H1_GATEWAY_CAPTURE_BUS = 0,
    H1_GATEWAY_CAPTURE_LOCAL_TX_ECHO = 1,
} h1_gateway_capture_point_t;

typedef enum {
    H1_GATEWAY_HEALTH_READY = 0,
    H1_GATEWAY_HEALTH_DEGRADED = 1,
    H1_GATEWAY_HEALTH_FAULTED = 2,
} h1_gateway_health_state_t;

typedef enum {
    H1_GATEWAY_CONTROLLER_STOPPED = 0,
    H1_GATEWAY_CONTROLLER_RUNNING = 1,
    H1_GATEWAY_CONTROLLER_ERROR_PASSIVE = 2,
    H1_GATEWAY_CONTROLLER_BUS_OFF = 3,
} h1_gateway_controller_state_t;

typedef enum {
    H1_GATEWAY_PAYLOAD_OK = 0,
    H1_GATEWAY_PAYLOAD_INVALID_REQUEST,
    H1_GATEWAY_PAYLOAD_INVALID_METADATA,
    H1_GATEWAY_PAYLOAD_INVALID_FRAME,
} h1_gateway_payload_result_t;

typedef enum {
    H1_GATEWAY_TX_CONTROL_ARM = 1,
    H1_GATEWAY_TX_CONTROL_MOVE_TO = 2,
    H1_GATEWAY_TX_CONTROL_DISARM = 3,
} h1_gateway_tx_control_kind_t;

typedef enum {
    H1_GATEWAY_TX_RESULT_ARM_GRANT = 1,
    H1_GATEWAY_TX_RESULT_ACCEPTED = 2,
    H1_GATEWAY_TX_RESULT_TERMINAL = 3,
    H1_GATEWAY_TX_RESULT_DISARMED = 4,
    H1_GATEWAY_TX_RESULT_REJECTED = 5,
} h1_gateway_tx_result_kind_t;

typedef enum {
    H1_GATEWAY_TX_REJECTION_NOT_ARMED = 1,
    H1_GATEWAY_TX_REJECTION_GRANT_MISMATCH = 2,
    H1_GATEWAY_TX_REJECTION_EXPIRED = 3,
    H1_GATEWAY_TX_REJECTION_COMMAND_ALREADY_CONSUMED = 4,
    H1_GATEWAY_TX_REJECTION_INVALID_REQUEST = 5,
    H1_GATEWAY_TX_REJECTION_CONTROLLER_QUEUE_UNAVAILABLE = 6,
    H1_GATEWAY_TX_REJECTION_CONTROLLER_FAULT = 7,
} h1_gateway_tx_rejection_reason_t;

typedef enum {
    H1_GATEWAY_TX_TERMINAL_SUCCESS = 0,
    H1_GATEWAY_TX_TERMINAL_ARBITRATION_LOST = 1,
    H1_GATEWAY_TX_TERMINAL_NO_ACKNOWLEDGEMENT = 2,
    H1_GATEWAY_TX_TERMINAL_BUS_OFF = 3,
    H1_GATEWAY_TX_TERMINAL_CONTROLLER_ERROR = 4,
    H1_GATEWAY_TX_TERMINAL_UNKNOWN = 5,
} h1_gateway_tx_terminal_outcome_t;

/* Parsed H2 tracer command. It deliberately has no CAN identifier/DLC/raw bytes. */
typedef struct {
    h1_gateway_tx_control_kind_t kind;
    uint8_t grant_id[16];
    uint16_t target_ticks;
} h1_gateway_tx_control_t;

/* Validates only the fixed H2 arm/move/disarm grammar; it cannot send CAN. */
h1_gateway_payload_result_t h1_gateway_payload_parse_tx_control(
    const h1_gateway_packet_t *packet,
    h1_gateway_tx_control_t *out_control
);

/* H2 correlated result builders; neither reports ECU action. */
h1_gateway_payload_result_t h1_gateway_payload_build_arm_grant(
    uint32_t request_id,
    const h1_gateway_event_metadata_t *metadata,
    const uint8_t grant_id[16],
    uint64_t expires_at_us,
    h1_gateway_packet_t *out_packet
);

h1_gateway_payload_result_t h1_gateway_payload_build_tx_accepted(
    uint32_t request_id,
    const h1_gateway_event_metadata_t *metadata,
    uint64_t tx_id,
    h1_gateway_packet_t *out_packet
);

h1_gateway_payload_result_t h1_gateway_payload_build_tx_terminal(
    uint32_t request_id,
    const h1_gateway_event_metadata_t *metadata,
    uint64_t tx_id,
    h1_gateway_tx_terminal_outcome_t outcome,
    h1_gateway_packet_t *out_packet
);

h1_gateway_payload_result_t h1_gateway_payload_build_disarmed(
    uint32_t request_id,
    const h1_gateway_event_metadata_t *metadata,
    h1_gateway_packet_t *out_packet
);

h1_gateway_payload_result_t h1_gateway_payload_build_tx_rejected(
    uint32_t request_id,
    const h1_gateway_event_metadata_t *metadata,
    h1_gateway_tx_rejection_reason_t reason,
    h1_gateway_packet_t *out_packet
);

/* Returns true only for the exact empty, nonzero-ID H1.4a discovery request. */
bool h1_gateway_payload_is_capability_request(const h1_gateway_packet_t *packet);

/* Builds the fixed H1.4a Classic-only capability report body and envelope. */
h1_gateway_payload_result_t h1_gateway_payload_build_capabilities(
    uint32_t request_id,
    const h1_gateway_event_metadata_t *metadata,
    h1_gateway_packet_t *out_packet
);

/* Builds one unsolicited H1.4a standard Classic-CAN observation event. */
h1_gateway_payload_result_t h1_gateway_payload_build_observed_classic(
    const h1_gateway_event_metadata_t *metadata,
    h1_gateway_capture_point_t capture_point,
    const h1_can_frame_t *frame,
    h1_gateway_packet_t *out_packet
);

/* Builds one fixed H1.4a gateway health event. */
h1_gateway_payload_result_t h1_gateway_payload_build_health(
    const h1_gateway_event_metadata_t *metadata,
    h1_gateway_health_state_t health,
    h1_gateway_packet_t *out_packet
);

/* Builds one fixed H1.4a controller-state event. */
h1_gateway_payload_result_t h1_gateway_payload_build_controller_state(
    const h1_gateway_event_metadata_t *metadata,
    h1_gateway_controller_state_t state,
    h1_gateway_packet_t *out_packet
);

/*
 * Builds one fixed H1.4a receive-overflow/loss event. `exact_count` must be
 * positive when `count_is_exact` is true; an unknown count is encoded as zero.
 */
h1_gateway_payload_result_t h1_gateway_payload_build_loss(
    const h1_gateway_event_metadata_t *metadata,
    bool count_is_exact,
    uint32_t exact_count,
    h1_gateway_packet_t *out_packet
);

#endif

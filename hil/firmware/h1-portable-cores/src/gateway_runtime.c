#include "h1/gateway_runtime.h"

static void h1_gateway_runtime_clear_egress(h1_gateway_runtime_t *runtime) {
    h1_gateway_evidence_queue_init(&runtime->evidence_queue, &runtime->metadata_source);
    runtime->capability_response_pending = false;
    runtime->h2_control_enabled = false;
    runtime->h2_tx_request_pending = false;
    runtime->h2_motor_enqueue_pending = false;
    runtime->h2_terminal_pending = false;
    h1_gateway_tx_session_invalidate(&runtime->h2_tx_session);
}

static bool h1_runtime_prepare_metadata(
    h1_gateway_runtime_t *runtime,
    uint64_t software_receive_time_us,
    h1_gateway_event_metadata_t *out_metadata
) {
    return h1_gateway_metadata_source_prepare(
        &runtime->metadata_source, software_receive_time_us, out_metadata
    );
}

static h1_gateway_tx_rejection_reason_t h1_runtime_rejection_reason(
    h1_gateway_tx_session_result_t result
) {
    switch (result) {
        case H1_GATEWAY_TX_SESSION_REJECTED_GRANT_MISMATCH:
            return H1_GATEWAY_TX_REJECTION_GRANT_MISMATCH;
        case H1_GATEWAY_TX_SESSION_REJECTED_EXPIRED:
            return H1_GATEWAY_TX_REJECTION_EXPIRED;
        case H1_GATEWAY_TX_SESSION_REJECTED_ALREADY_ADMITTED:
            return H1_GATEWAY_TX_REJECTION_COMMAND_ALREADY_CONSUMED;
        case H1_GATEWAY_TX_SESSION_REJECTED_CONTROLLER_QUEUE:
            return H1_GATEWAY_TX_REJECTION_CONTROLLER_QUEUE_UNAVAILABLE;
        case H1_GATEWAY_TX_SESSION_REJECTED_INACTIVE:
            return H1_GATEWAY_TX_REJECTION_NOT_ARMED;
        case H1_GATEWAY_TX_SESSION_REJECTED_INVALID_CONTROL:
        default:
            return H1_GATEWAY_TX_REJECTION_INVALID_REQUEST;
    }
}

static h1_gateway_runtime_h2_result_t h1_runtime_build_rejection(
    h1_gateway_runtime_t *runtime,
    uint32_t request_id,
    uint64_t software_receive_time_us,
    h1_gateway_tx_rejection_reason_t reason,
    h1_gateway_packet_t *out_response
) {
    h1_gateway_event_metadata_t metadata;
    if (out_response == NULL || !h1_runtime_prepare_metadata(
            runtime, software_receive_time_us, &metadata
        ) || h1_gateway_payload_build_tx_rejected(
            request_id, &metadata, reason, out_response
        ) != H1_GATEWAY_PAYLOAD_OK) {
        return H1_GATEWAY_RUNTIME_H2_NO_ACTION;
    }
    h1_gateway_metadata_source_commit(&runtime->metadata_source);
    return H1_GATEWAY_RUNTIME_H2_RESPONSE_READY;
}

void h1_gateway_runtime_enable_h2_control(h1_gateway_runtime_t *runtime) {
    if (runtime != NULL) {
        runtime->h2_control_enabled = true;
    }
}

void h1_gateway_runtime_init(
    h1_gateway_runtime_t *runtime,
    uint64_t boot_id,
    uint64_t configuration_epoch
) {
    if (runtime == NULL) {
        return;
    }
    h1_gateway_packet_stream_init(&runtime->stream);
    h1_gateway_session_init(&runtime->session);
    h1_gateway_metadata_source_init(&runtime->metadata_source, boot_id, configuration_epoch);
    h1_gateway_evidence_queue_init(&runtime->evidence_queue, &runtime->metadata_source);
    runtime->capability_response_pending = false;
    runtime->h2_control_enabled = false;
    runtime->h2_tx_request_pending = false;
    h1_gateway_tx_session_init(&runtime->h2_tx_session);
    runtime->h2_motor_enqueue_pending = false;
    runtime->h2_terminal_pending = false;
    runtime->h2_next_tx_id = 1U;
}

h1_gateway_runtime_uart_result_t h1_gateway_runtime_receive_uart_byte(
    h1_gateway_runtime_t *runtime,
    uint8_t byte,
    uint64_t software_receive_time_us
) {
    h1_gateway_packet_t packet;
    h1_gateway_packet_result_t packet_result;
    h1_gateway_packet_stream_result_t stream_result;
    if (runtime == NULL || runtime->capability_response_pending || runtime->h2_tx_request_pending) {
        return H1_GATEWAY_RUNTIME_UART_PACKET_REJECTED;
    }
    stream_result = h1_gateway_packet_stream_push(
        &runtime->stream, byte, &packet, &packet_result
    );
    if (stream_result == H1_GATEWAY_STREAM_NO_PACKET) {
        return H1_GATEWAY_RUNTIME_UART_NO_PACKET;
    }
    if (stream_result != H1_GATEWAY_STREAM_PACKET) {
        return H1_GATEWAY_RUNTIME_UART_PACKET_REJECTED;
    }
    if (h1_gateway_session_receive_packet(
            &runtime->session,
            &packet,
            &runtime->metadata_source,
            software_receive_time_us,
            &runtime->pending_capability_response
        ) == H1_GATEWAY_SESSION_CAPABILITY_RESPONSE_READY) {
        runtime->capability_response_pending = true;
        return H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY;
    }
    if (runtime->h2_control_enabled && h1_gateway_session_is_active(&runtime->session) &&
        packet.type == H1_GATEWAY_PACKET_TX_REQUEST) {
        runtime->pending_h2_tx_request = packet;
        runtime->h2_tx_request_pending = true;
        return H1_GATEWAY_RUNTIME_H2_TX_REQUEST_READY;
    }
    return H1_GATEWAY_RUNTIME_UART_PACKET_REJECTED;
}

bool h1_gateway_runtime_peek_capability_response(
    const h1_gateway_runtime_t *runtime,
    h1_gateway_packet_t *out_packet
) {
    if (runtime == NULL || out_packet == NULL || !runtime->capability_response_pending) {
        return false;
    }
    *out_packet = runtime->pending_capability_response;
    return true;
}

bool h1_gateway_runtime_take_h2_tx_request(
    h1_gateway_runtime_t *runtime,
    h1_gateway_packet_t *out_packet
) {
    if (runtime == NULL || out_packet == NULL || !runtime->h2_tx_request_pending) {
        return false;
    }
    *out_packet = runtime->pending_h2_tx_request;
    runtime->h2_tx_request_pending = false;
    return true;
}

h1_gateway_runtime_h2_result_t h1_gateway_runtime_process_h2_tx_request(
    h1_gateway_runtime_t *runtime,
    uint64_t software_receive_time_us,
    const uint8_t arm_grant_id[16],
    uint64_t arm_expires_at_us,
    h1_gateway_packet_t *out_response
) {
    h1_gateway_tx_control_t control;
    h1_gateway_tx_session_result_t session_result;
    h1_gateway_event_metadata_t metadata;
    h1_gateway_packet_t request;
    if (runtime == NULL || !runtime->h2_control_enabled ||
        !h1_gateway_runtime_take_h2_tx_request(runtime, &request)) {
        return H1_GATEWAY_RUNTIME_H2_NO_ACTION;
    }
    if (h1_gateway_payload_parse_tx_control(&request, &control) != H1_GATEWAY_PAYLOAD_OK) {
        return h1_runtime_build_rejection(
            runtime,
            request.request_id,
            software_receive_time_us,
            H1_GATEWAY_TX_REJECTION_INVALID_REQUEST,
            out_response
        );
    }
    if (control.kind == H1_GATEWAY_TX_CONTROL_ARM) {
        session_result = h1_gateway_tx_session_arm(
            &runtime->h2_tx_session,
            arm_grant_id,
            software_receive_time_us,
            arm_expires_at_us
        );
        if (session_result != H1_GATEWAY_TX_SESSION_ARMED) {
            return h1_runtime_build_rejection(
                runtime,
                request.request_id,
                software_receive_time_us,
                h1_runtime_rejection_reason(session_result),
                out_response
            );
        }
        if (out_response == NULL || !h1_runtime_prepare_metadata(
                runtime, software_receive_time_us, &metadata
            ) || h1_gateway_payload_build_arm_grant(
                request.request_id, &metadata, arm_grant_id, arm_expires_at_us, out_response
            ) != H1_GATEWAY_PAYLOAD_OK) {
            h1_gateway_tx_session_invalidate(&runtime->h2_tx_session);
            return H1_GATEWAY_RUNTIME_H2_NO_ACTION;
        }
        h1_gateway_metadata_source_commit(&runtime->metadata_source);
        return H1_GATEWAY_RUNTIME_H2_RESPONSE_READY;
    }
    session_result = h1_gateway_tx_session_apply(
        &runtime->h2_tx_session, &control, software_receive_time_us
    );
    if (session_result == H1_GATEWAY_TX_SESSION_MOVE_TO_ADMITTED) {
        runtime->h2_motor_enqueue_pending = true;
        runtime->h2_pending_request_id = request.request_id;
        runtime->h2_pending_target_ticks = control.target_ticks;
        return H1_GATEWAY_RUNTIME_H2_MOTOR_ENQUEUE_READY;
    }
    if (session_result == H1_GATEWAY_TX_SESSION_DISARMED) {
        if (out_response == NULL || !h1_runtime_prepare_metadata(
                runtime, software_receive_time_us, &metadata
            ) || h1_gateway_payload_build_disarmed(
                request.request_id, &metadata, out_response
            ) != H1_GATEWAY_PAYLOAD_OK) {
            return H1_GATEWAY_RUNTIME_H2_NO_ACTION;
        }
        h1_gateway_metadata_source_commit(&runtime->metadata_source);
        return H1_GATEWAY_RUNTIME_H2_RESPONSE_READY;
    }
    return h1_runtime_build_rejection(
        runtime,
        request.request_id,
        software_receive_time_us,
        h1_runtime_rejection_reason(session_result),
        out_response
    );
}

h1_gateway_runtime_h2_result_t h1_gateway_runtime_enqueue_pending_motor_target(
    h1_gateway_runtime_t *runtime,
    uint64_t software_receive_time_us,
    h1_gateway_tx_enqueue_fn enqueue,
    void *enqueue_context,
    h1_gateway_packet_t *out_response
) {
    h1_gateway_tx_session_result_t session_result;
    h1_gateway_event_metadata_t metadata;
    uint64_t tx_id;
    if (runtime == NULL || !runtime->h2_motor_enqueue_pending) {
        return H1_GATEWAY_RUNTIME_H2_NO_ACTION;
    }
    runtime->h2_motor_enqueue_pending = false;
    session_result = h1_gateway_tx_session_enqueue_motor_target(
        &runtime->h2_tx_session,
        runtime->h2_pending_target_ticks,
        software_receive_time_us,
        enqueue,
        enqueue_context
    );
    if (session_result != H1_GATEWAY_TX_SESSION_MOVE_TO_ENQUEUE_AUTHORIZED) {
        return h1_runtime_build_rejection(
            runtime,
            runtime->h2_pending_request_id,
            software_receive_time_us,
            h1_runtime_rejection_reason(session_result),
            out_response
        );
    }
    tx_id = runtime->h2_next_tx_id++;
    if (runtime->h2_next_tx_id == 0U) {
        runtime->h2_next_tx_id = 1U;
    }
    if (out_response == NULL || !h1_runtime_prepare_metadata(
            runtime, software_receive_time_us, &metadata
        ) || h1_gateway_payload_build_tx_accepted(
            runtime->h2_pending_request_id, &metadata, tx_id, out_response
        ) != H1_GATEWAY_PAYLOAD_OK) {
        return H1_GATEWAY_RUNTIME_H2_NO_ACTION;
    }
    runtime->h2_pending_tx_id = tx_id;
    runtime->h2_terminal_pending = true;
    h1_gateway_metadata_source_commit(&runtime->metadata_source);
    return H1_GATEWAY_RUNTIME_H2_RESPONSE_READY;
}

bool h1_gateway_runtime_h2_pending_tx_id(
    const h1_gateway_runtime_t *runtime,
    uint64_t *out_tx_id
) {
    if (runtime == NULL || out_tx_id == NULL || !runtime->h2_terminal_pending) {
        return false;
    }
    *out_tx_id = runtime->h2_pending_tx_id;
    return true;
}

bool h1_gateway_runtime_h2_report_terminal(
    h1_gateway_runtime_t *runtime,
    uint64_t software_receive_time_us,
    uint64_t tx_id,
    h1_gateway_tx_terminal_outcome_t outcome,
    h1_gateway_packet_t *out_response
) {
    h1_gateway_event_metadata_t metadata;
    if (runtime == NULL || !runtime->h2_terminal_pending || tx_id != runtime->h2_pending_tx_id ||
        out_response == NULL || !h1_runtime_prepare_metadata(
            runtime, software_receive_time_us, &metadata
        ) || h1_gateway_payload_build_tx_terminal(
            runtime->h2_pending_request_id, &metadata, tx_id, outcome, out_response
        ) != H1_GATEWAY_PAYLOAD_OK) {
        return false;
    }
    runtime->h2_terminal_pending = false;
    h1_gateway_metadata_source_commit(&runtime->metadata_source);
    return true;
}

void h1_gateway_runtime_capability_write_complete(
    h1_gateway_runtime_t *runtime,
    bool write_succeeded
) {
    if (runtime == NULL || !runtime->capability_response_pending) {
        return;
    }
    runtime->capability_response_pending = false;
    h1_gateway_session_capability_write_complete(&runtime->session, write_succeeded);
    if (!write_succeeded) {
        h1_gateway_runtime_clear_egress(runtime);
        return;
    }
    if (h1_gateway_session_take_reconnect_loss(&runtime->session)) {
        h1_gateway_evidence_queue_note_unknown_loss(&runtime->evidence_queue);
    }
}

void h1_gateway_runtime_write_failed(h1_gateway_runtime_t *runtime) {
    if (runtime == NULL) {
        return;
    }
    h1_gateway_session_write_failed(&runtime->session);
    h1_gateway_packet_stream_reset(&runtime->stream);
    h1_gateway_runtime_clear_egress(runtime);
    runtime->h2_tx_request_pending = false;
}

static uint64_t h1_packet_stream_sequence(const h1_gateway_packet_t *packet) {
    uint64_t sequence = 0U;
    for (unsigned int index = 0U; index < 8U; ++index) {
        sequence |= (uint64_t)packet->payload[16U + index] << (8U * index);
    }
    return sequence;
}

bool h1_gateway_runtime_write_response(
    h1_gateway_runtime_t *runtime,
    const h1_gateway_packet_t *response,
    h1_gateway_packet_write_fn write_packet,
    void *write_context
) {
    h1_gateway_packet_t evidence;
    if (runtime == NULL || response == NULL || write_packet == NULL ||
        response->payload_length < H1_GATEWAY_METADATA_BYTES) {
        return false;
    }
    /* Drain only the older prefix: observations admitted after response
     * creation must remain queued until after that response reaches UART. */
    for (size_t index = 0U; index < H1_GATEWAY_EVIDENCE_QUEUE_CAPACITY; ++index) {
        if (!h1_gateway_evidence_queue_peek(&runtime->evidence_queue, &evidence) ||
            h1_packet_stream_sequence(&evidence) >= h1_packet_stream_sequence(response)) {
            break;
        }
        if (!write_packet(write_context, &evidence)) {
            h1_gateway_runtime_write_failed(runtime);
            return false;
        }
        (void)h1_gateway_runtime_pop_evidence(runtime, &evidence);
    }
    if (!write_packet(write_context, response)) {
        h1_gateway_runtime_write_failed(runtime);
        return false;
    }
    return true;
}

void h1_gateway_runtime_note_unknown_loss(h1_gateway_runtime_t *runtime) {
    if (runtime == NULL || !h1_gateway_session_is_active(&runtime->session)) {
        return;
    }
    h1_gateway_evidence_queue_note_unknown_loss(&runtime->evidence_queue);
}

h1_gateway_runtime_evidence_result_t h1_gateway_runtime_observe_classic(
    h1_gateway_runtime_t *runtime,
    const h1_can_frame_t *frame,
    uint64_t software_receive_time_us
) {
    h1_gateway_evidence_result_t result;
    if (runtime == NULL || !h1_gateway_session_is_active(&runtime->session)) {
        return H1_GATEWAY_RUNTIME_EVIDENCE_IGNORED_SESSION_NOT_ACTIVE;
    }
    result = h1_gateway_evidence_queue_push_observation(
        &runtime->evidence_queue, frame, software_receive_time_us
    );
    switch (result) {
        case H1_GATEWAY_EVIDENCE_RETAINED:
            return H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED;
        case H1_GATEWAY_EVIDENCE_DROPPED_QUEUE_FULL:
            return H1_GATEWAY_RUNTIME_EVIDENCE_DROPPED_QUEUE_FULL;
        case H1_GATEWAY_EVIDENCE_REJECTED_FRAME:
        default:
            return H1_GATEWAY_RUNTIME_EVIDENCE_REJECTED_FRAME;
    }
}

bool h1_gateway_runtime_pop_evidence(
    h1_gateway_runtime_t *runtime,
    h1_gateway_packet_t *out_packet
) {
    return runtime != NULL && h1_gateway_evidence_queue_pop(&runtime->evidence_queue, out_packet);
}

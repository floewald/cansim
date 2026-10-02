#include "h1/gateway_runtime.h"

static void h1_gateway_runtime_clear_egress(h1_gateway_runtime_t *runtime) {
    h1_gateway_evidence_queue_init(&runtime->evidence_queue, &runtime->metadata_source);
    runtime->capability_response_pending = false;
    runtime->h2_control_enabled = false;
    runtime->h2_tx_request_pending = false;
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

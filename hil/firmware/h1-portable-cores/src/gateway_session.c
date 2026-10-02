#include "h1/gateway_session.h"

void h1_gateway_session_init(h1_gateway_session_t *session) {
    if (session == NULL) {
        return;
    }
    session->state = H1_GATEWAY_SESSION_DISCONNECTED;
    session->capability_write_pending = false;
    session->prior_session_evidence_unavailable = false;
}

h1_gateway_session_receive_result_t h1_gateway_session_receive_packet(
    h1_gateway_session_t *session,
    const h1_gateway_packet_t *packet,
    h1_gateway_metadata_source_t *metadata_source,
    uint64_t software_receive_time_us,
    h1_gateway_packet_t *out_response
) {
    h1_gateway_event_metadata_t metadata;
    if (session == NULL || session->capability_write_pending ||
        (session->state != H1_GATEWAY_SESSION_DISCONNECTED &&
         session->state != H1_GATEWAY_SESSION_ACTIVE) ||
        !h1_gateway_payload_is_capability_request(packet) ||
        !h1_gateway_metadata_source_prepare(metadata_source, software_receive_time_us, &metadata) ||
        h1_gateway_payload_build_capabilities(packet->request_id, &metadata, out_response) !=
            H1_GATEWAY_PAYLOAD_OK) {
        return H1_GATEWAY_SESSION_PACKET_REJECTED;
    }
    h1_gateway_metadata_source_commit(metadata_source);
    session->capability_write_pending = true;
    if (session->state == H1_GATEWAY_SESSION_DISCONNECTED) {
        session->state = H1_GATEWAY_SESSION_NEGOTIATING;
    }
    return H1_GATEWAY_SESSION_CAPABILITY_RESPONSE_READY;
}

void h1_gateway_session_capability_write_complete(
    h1_gateway_session_t *session,
    bool write_succeeded
) {
    if (session == NULL || !session->capability_write_pending) {
        return;
    }
    session->capability_write_pending = false;
    if (write_succeeded) {
        session->state = H1_GATEWAY_SESSION_ACTIVE;
    } else {
        session->state = H1_GATEWAY_SESSION_DISCONNECTED;
        session->prior_session_evidence_unavailable = true;
    }
}

void h1_gateway_session_write_failed(h1_gateway_session_t *session) {
    if (session == NULL || session->state == H1_GATEWAY_SESSION_DISCONNECTED) {
        return;
    }
    session->state = H1_GATEWAY_SESSION_DISCONNECTED;
    session->capability_write_pending = false;
    session->prior_session_evidence_unavailable = true;
}

bool h1_gateway_session_take_reconnect_loss(h1_gateway_session_t *session) {
    if (session == NULL || session->state != H1_GATEWAY_SESSION_ACTIVE ||
        !session->prior_session_evidence_unavailable) {
        return false;
    }
    session->prior_session_evidence_unavailable = false;
    return true;
}

bool h1_gateway_session_is_active(const h1_gateway_session_t *session) {
    return session != NULL && session->state == H1_GATEWAY_SESSION_ACTIVE;
}

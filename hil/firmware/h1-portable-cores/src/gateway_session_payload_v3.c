#include "h1/gateway_session_payload_v3.h"
#include <string.h>

#include "gateway_capabilities_io_v3.h"

static h1_v2_proposal_t get_proposal(reader_t *r) {
    h1_v2_proposal_t p;
    p.boot = get_integer(r, 8U);
    p.predecessor_epoch = get_integer(r, 8U);
    get_token(r, p.nonce);
    return p;
}
static uint64_t get_boundary(reader_t *r) {
    uint64_t value = get_integer(r, 8U);
    if (get_byte(r) != 0U) {
        r->valid = false; /* Software clock only, not receive/wire timing. */
    }
    return value;
}
static bool valid_refusal(const h1_v3_refused_t *v) {
    if ((unsigned)v->reason < 1U || (unsigned)v->reason > 6U) {
        return false;
    }
    if (v->operation == H1_GATEWAY_V3_DISCOVER) {
        return v->context == H1_V2_CONTEXT_NONE;
    }
    if (v->operation == H1_GATEWAY_V3_START && v->context == H1_V2_CONTEXT_PROPOSAL) {
        return valid_token(v->value.proposal.nonce);
    }
    if (v->operation == H1_GATEWAY_V3_STOP && v->context == H1_V2_CONTEXT_IDENTITY) {
        return valid_identity(v->value.identity);
    }
    return (v->operation == H1_GATEWAY_V3_START || v->operation == H1_GATEWAY_V3_STOP) &&
           v->context == H1_V2_CONTEXT_NONE &&
           (v->reason == H1_V2_REFUSAL_MALFORMED || v->reason == H1_V2_REFUSAL_UNSUPPORTED);
}
static bool valid_message(const h1_v3_session_message_t *m) {
    switch (m->type) {
    case H1_GATEWAY_V3_DISCOVER:
        return true;
    case H1_GATEWAY_V3_DISCOVERY_REPORT: {
        const h1_v3_report_t *v = &m->body.report;
        if ((unsigned)v->state > 5U || !h1_v3_capabilities_valid(v->capabilities)) {
            return false;
        }
        if (v->state == H1_V2_FAILED) {
            return true;
        }
        return v->state == H1_V2_IDLE ? v->capture_epoch == 0U : v->capture_epoch != 0U;
    }
    case H1_GATEWAY_V3_START:
        return valid_token(m->body.proposal.nonce);
    case H1_GATEWAY_V3_READY: {
        const h1_v3_ready_t *v = &m->body.ready;
        /* Checked successor, never wrap MAX into a new capture identity. */
        return valid_token(v->proposal.nonce) && v->proposal.predecessor_epoch != UINT64_MAX &&
               v->capture_epoch == v->proposal.predecessor_epoch + 1U &&
               h1_v3_capabilities_valid(v->capabilities);
    }
    case H1_GATEWAY_V3_STOP:
        return valid_identity(m->body.identity);
    case H1_GATEWAY_V3_STOPPED: {
        const h1_v3_stopped_t *v = &m->body.stopped;
        return valid_identity(v->identity);
    }
    case H1_GATEWAY_V3_REFUSED:
        return valid_refusal(&m->body.refused);
    default:
        return false;
    }
}
h1_v2_payload_result_t h1_gateway_v3_payload_decode(const h1_gateway_packet_v3_t *packet,
                                                    h1_v3_session_message_t *out_message) {
    h1_v3_session_message_t candidate = {0};
    reader_t r;
    if (packet == NULL || out_message == NULL ||
        packet->payload_length > H1_GATEWAY_V3_MAX_PAYLOAD_BYTES) {
        return H1_V2_PAYLOAD_INVALID;
    }
    if (packet->request_id == 0U) {
        return H1_V2_PAYLOAD_INVALID_REQUEST_ID;
    }
    candidate.type = packet->type;
    candidate.request_id = packet->request_id;
    r = (reader_t){packet->payload, packet->payload_length, 0U, true};
    switch (packet->type) {
    case H1_GATEWAY_V3_DISCOVER:
        break;
    case H1_GATEWAY_V3_DISCOVERY_REPORT: {
        h1_v3_report_t *v = &candidate.body.report;
        v->boot = get_integer(&r, 8U);
        v->configuration = get_integer(&r, 8U);
        v->capture_epoch = get_integer(&r, 8U);
        v->state = (h1_v2_capture_state_t)get_byte(&r);
        v->capabilities = get_capabilities_v3(&r);
        break;
    }
    case H1_GATEWAY_V3_START:
        candidate.body.proposal = get_proposal(&r);
        break;
    case H1_GATEWAY_V3_READY: {
        h1_v3_ready_t *v = &candidate.body.ready;
        v->proposal = get_proposal(&r);
        v->capture_epoch = get_integer(&r, 8U);
        v->configuration = get_integer(&r, 8U);
        v->next_sequence = get_integer(&r, 8U);
        v->device_time_us = get_boundary(&r);
        v->capabilities = get_capabilities_v3(&r);
        break;
    }
    case H1_GATEWAY_V3_STOP:
        candidate.body.identity = get_identity(&r);
        break;
    case H1_GATEWAY_V3_STOPPED: {
        h1_v3_stopped_t *v = &candidate.body.stopped;
        v->identity = get_identity(&r);
        v->next_sequence = get_integer(&r, 8U);
        v->device_time_us = get_boundary(&r);
        if (get_byte(&r) != 0U) r.valid=false; /* No v3-session TX summary. */
        break;
    }
    case H1_GATEWAY_V3_REFUSED: {
        h1_v3_refused_t *v = &candidate.body.refused;
        v->operation = (h1_gateway_v3_type_t)get_byte(&r);
        v->reason = (h1_v2_refusal_reason_t)get_byte(&r);
        v->context = (h1_v2_context_t)get_byte(&r);
        if (v->context == H1_V2_CONTEXT_PROPOSAL) {
            v->value.proposal = get_proposal(&r);
        }
        if (v->context == H1_V2_CONTEXT_IDENTITY) {
            v->value.identity = get_identity(&r);
        }
        break;
    }
    default:
        return H1_V2_PAYLOAD_UNSUPPORTED_OPERATION;
    }
    if (!r.valid || r.position != r.length || !valid_message(&candidate)) {
        return H1_V2_PAYLOAD_INVALID;
    }
    *out_message = candidate;
    return H1_V2_PAYLOAD_OK;
}
static void put_proposal(writer_t *w, h1_v2_proposal_t v) {
    put_integer(w, v.boot, 8U);
    put_integer(w, v.predecessor_epoch, 8U);
    put_token(w, v.nonce);
}
static void put_boundary(writer_t *w, uint64_t time) {
    put_integer(w, time, 8U);
    put_byte(w, 0U);
}
h1_v2_payload_result_t h1_gateway_v3_payload_encode(const h1_v3_session_message_t *message,
                                                    h1_gateway_packet_v3_t *out_packet) {
    h1_gateway_packet_v3_t candidate = {0};
    writer_t w;
    if (message == NULL || out_packet == NULL) {
        return H1_V2_PAYLOAD_INVALID;
    }
    if (message->request_id == 0U) {
        return H1_V2_PAYLOAD_INVALID_REQUEST_ID;
    }
    /* Validate enums before narrowing to a byte: enum 0x101 must not become 1. */
    if (!valid_message(message)) {
        return H1_V2_PAYLOAD_INVALID;
    }
    candidate.type = message->type;
    candidate.request_id = message->request_id;
    w = (writer_t){candidate.payload, 0U, true, sizeof(candidate.payload)};
    switch (message->type) {
    case H1_GATEWAY_V3_DISCOVER:
        break;
    case H1_GATEWAY_V3_DISCOVERY_REPORT: {
        const h1_v3_report_t *v = &message->body.report;
        put_integer(&w, v->boot, 8U);
        put_integer(&w, v->configuration, 8U);
        put_integer(&w, v->capture_epoch, 8U);
        put_byte(&w, (uint8_t)v->state);
        put_capabilities_v3(&w, v->capabilities);
        break;
    }
    case H1_GATEWAY_V3_START:
        put_proposal(&w, message->body.proposal);
        break;
    case H1_GATEWAY_V3_READY: {
        const h1_v3_ready_t *v = &message->body.ready;
        put_proposal(&w, v->proposal);
        put_integer(&w, v->capture_epoch, 8U);
        put_integer(&w, v->configuration, 8U);
        put_integer(&w, v->next_sequence, 8U);
        put_boundary(&w, v->device_time_us);
        put_capabilities_v3(&w, v->capabilities);
        break;
    }
    case H1_GATEWAY_V3_STOP:
        put_identity(&w, message->body.identity);
        break;
    case H1_GATEWAY_V3_STOPPED: {
        const h1_v3_stopped_t *v = &message->body.stopped;
        put_identity(&w, v->identity);
        put_integer(&w, v->next_sequence, 8U);
        put_boundary(&w, v->device_time_us);
        put_byte(&w,0U); /* No v3-session TX work, not physical bus silence. */
        break;
    }
    case H1_GATEWAY_V3_REFUSED: {
        const h1_v3_refused_t *v = &message->body.refused;
        put_byte(&w, (uint8_t)v->operation);
        put_byte(&w, (uint8_t)v->reason);
        put_byte(&w, (uint8_t)v->context);
        if (v->context == H1_V2_CONTEXT_PROPOSAL) {
            put_proposal(&w, v->value.proposal);
        }
        if (v->context == H1_V2_CONTEXT_IDENTITY) {
            put_identity(&w, v->value.identity);
        }
        break;
    }
    default:
        return H1_V2_PAYLOAD_UNSUPPORTED_OPERATION;
    }
    if (!w.valid) {
        return H1_V2_PAYLOAD_INVALID;
    }
    candidate.payload_length = (uint16_t)w.position;
    *out_packet = candidate;
    return H1_V2_PAYLOAD_OK;
}

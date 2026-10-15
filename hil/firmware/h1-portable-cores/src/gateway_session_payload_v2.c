#include "h1/gateway_session_payload_v2.h"
#include <string.h>

typedef struct {
    const uint8_t *bytes;
    size_t length, position;
    bool valid;
} reader_t;
typedef struct {
    uint8_t *bytes;
    size_t position;
    bool valid;
} writer_t;
static uint8_t get_byte(reader_t *r) {
    if (!r->valid || r->position >= r->length) {
        r->valid = false;
        return 0U;
    }
    return r->bytes[r->position++];
}
static uint64_t get_integer(reader_t *r, size_t width) {
    uint64_t value = 0U;
    size_t index;
    for (index = 0U; index < width; ++index) {
        value |= (uint64_t)get_byte(r) << (8U * index);
    }
    return value;
}
static void get_nonce(reader_t *r, uint8_t nonce[16]) {
    size_t index;
    for (index = 0U; index < 16U; ++index) {
        nonce[index] = get_byte(r);
    }
}
static h1_v2_proposal_t get_proposal(reader_t *r) {
    h1_v2_proposal_t p;
    p.boot = get_integer(r, 8U);
    p.predecessor_epoch = get_integer(r, 8U);
    get_nonce(r, p.nonce);
    return p;
}
static h1_v2_identity_t get_identity(reader_t *r) {
    h1_v2_identity_t p;
    p.boot = get_integer(r, 8U);
    p.capture_epoch = get_integer(r, 8U);
    get_nonce(r, p.nonce);
    return p;
}
static uint64_t get_boundary(reader_t *r) {
    uint64_t value = get_integer(r, 8U);
    if (get_byte(r) != 0U) {
        r->valid = false; /* Software clock only, not receive/wire timing. */
    }
    return value;
}
static uint32_t get_capabilities(reader_t *r) {
    uint32_t value = (uint32_t)get_integer(r, 4U);
    if (get_byte(r) != 1U || value == 0U) {
        r->valid = false;
    }
    return value;
}
static bool valid_nonce(const uint8_t nonce[16]) {
    size_t i;
    for (i = 0U; i < 16U; ++i) {
        if (nonce[i] != 0U) {
            return true;
        }
    }
    return false;
}
static bool valid_identity(h1_v2_identity_t value) {
    return value.capture_epoch != 0U && valid_nonce(value.nonce);
}
static bool valid_refusal(const h1_v2_refused_t *v) {
    if ((unsigned)v->reason < 1U || (unsigned)v->reason > 6U) {
        return false;
    }
    if (v->operation == H1_GATEWAY_V2_DISCOVER) {
        return v->context == H1_V2_CONTEXT_NONE;
    }
    if (v->operation == H1_GATEWAY_V2_START && v->context == H1_V2_CONTEXT_PROPOSAL) {
        return valid_nonce(v->value.proposal.nonce);
    }
    if (v->operation == H1_GATEWAY_V2_STOP && v->context == H1_V2_CONTEXT_IDENTITY) {
        return valid_identity(v->value.identity);
    }
    return (v->operation == H1_GATEWAY_V2_START || v->operation == H1_GATEWAY_V2_STOP) &&
           v->context == H1_V2_CONTEXT_NONE &&
           (v->reason == H1_V2_REFUSAL_MALFORMED || v->reason == H1_V2_REFUSAL_UNSUPPORTED);
}
static bool valid_message(const h1_v2_session_message_t *m) {
    switch (m->type) {
    case H1_GATEWAY_V2_DISCOVER:
        return true;
    case H1_GATEWAY_V2_DISCOVERY_REPORT: {
        const h1_v2_report_t *v = &m->body.report;
        if ((unsigned)v->state > 5U || v->nominal_bitrate_bps == 0U) {
            return false;
        }
        if (v->state == H1_V2_FAILED) {
            return true;
        }
        return v->state == H1_V2_IDLE ? v->capture_epoch == 0U : v->capture_epoch != 0U;
    }
    case H1_GATEWAY_V2_START:
        return valid_nonce(m->body.proposal.nonce);
    case H1_GATEWAY_V2_READY: {
        const h1_v2_ready_t *v = &m->body.ready;
        /* Checked successor, never wrap MAX into a new capture identity. */
        return valid_nonce(v->proposal.nonce) && v->proposal.predecessor_epoch != UINT64_MAX &&
               v->capture_epoch == v->proposal.predecessor_epoch + 1U &&
               v->nominal_bitrate_bps != 0U;
    }
    case H1_GATEWAY_V2_STOP:
        return valid_identity(m->body.identity);
    case H1_GATEWAY_V2_STOPPED: {
        const h1_v2_stopped_t *v = &m->body.stopped;
        if (!valid_identity(v->identity)) {
            return false;
        }
        if (v->disposition == H1_V2_TX_NONE) {
            return true;
        }
        if (v->tx_id == 0U) {
            return false;
        }
        return v->disposition == H1_V2_TX_UNKNOWN ||
               (v->disposition == H1_V2_TX_TERMINAL && v->terminal_outcome <= 4U);
    }
    case H1_GATEWAY_V2_REFUSED:
        return valid_refusal(&m->body.refused);
    default:
        return false;
    }
}
h1_v2_payload_result_t h1_gateway_v2_payload_decode(const h1_gateway_packet_v2_t *packet,
                                                    h1_v2_session_message_t *out_message) {
    h1_v2_session_message_t candidate = {0};
    reader_t r;
    if (packet == NULL || out_message == NULL ||
        packet->payload_length > H1_GATEWAY_MAX_PAYLOAD_BYTES) {
        return H1_V2_PAYLOAD_INVALID;
    }
    if (packet->request_id == 0U) {
        return H1_V2_PAYLOAD_INVALID_REQUEST_ID;
    }
    candidate.type = packet->type;
    candidate.request_id = packet->request_id;
    r = (reader_t){packet->payload, packet->payload_length, 0U, true};
    switch (packet->type) {
    case H1_GATEWAY_V2_DISCOVER:
        break;
    case H1_GATEWAY_V2_DISCOVERY_REPORT: {
        h1_v2_report_t *v = &candidate.body.report;
        v->boot = get_integer(&r, 8U);
        v->configuration = get_integer(&r, 8U);
        v->capture_epoch = get_integer(&r, 8U);
        v->state = (h1_v2_capture_state_t)get_byte(&r);
        v->nominal_bitrate_bps = get_capabilities(&r);
        break;
    }
    case H1_GATEWAY_V2_START:
        candidate.body.proposal = get_proposal(&r);
        break;
    case H1_GATEWAY_V2_READY: {
        h1_v2_ready_t *v = &candidate.body.ready;
        v->proposal = get_proposal(&r);
        v->capture_epoch = get_integer(&r, 8U);
        v->configuration = get_integer(&r, 8U);
        v->next_sequence = get_integer(&r, 8U);
        v->device_time_us = get_boundary(&r);
        v->nominal_bitrate_bps = get_capabilities(&r);
        break;
    }
    case H1_GATEWAY_V2_STOP:
        candidate.body.identity = get_identity(&r);
        break;
    case H1_GATEWAY_V2_STOPPED: {
        h1_v2_stopped_t *v = &candidate.body.stopped;
        v->identity = get_identity(&r);
        v->next_sequence = get_integer(&r, 8U);
        v->device_time_us = get_boundary(&r);
        v->disposition = (h1_v2_disposition_t)get_byte(&r);
        if (v->disposition == H1_V2_TX_TERMINAL || v->disposition == H1_V2_TX_UNKNOWN) {
            v->tx_id = get_integer(&r, 8U);
        }
        if (v->disposition == H1_V2_TX_TERMINAL) {
            v->terminal_outcome = get_byte(&r);
        }
        break;
    }
    case H1_GATEWAY_V2_REFUSED: {
        h1_v2_refused_t *v = &candidate.body.refused;
        v->operation = (h1_gateway_v2_type_t)get_byte(&r);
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
static void put_byte(writer_t *w, uint8_t value) {
    if (!w->valid || w->position >= H1_GATEWAY_MAX_PAYLOAD_BYTES) {
        w->valid = false;
        return;
    }
    w->bytes[w->position++] = value;
}
static void put_integer(writer_t *w, uint64_t value, size_t width) {
    size_t i;
    for (i = 0U; i < width; ++i) {
        put_byte(w, (uint8_t)(value >> (8U * i)));
    }
}
static void put_nonce(writer_t *w, const uint8_t nonce[16]) {
    size_t i;
    for (i = 0U; i < 16U; ++i) {
        put_byte(w, nonce[i]);
    }
}
static void put_proposal(writer_t *w, h1_v2_proposal_t v) {
    put_integer(w, v.boot, 8U);
    put_integer(w, v.predecessor_epoch, 8U);
    put_nonce(w, v.nonce);
}
static void put_identity(writer_t *w, h1_v2_identity_t v) {
    put_integer(w, v.boot, 8U);
    put_integer(w, v.capture_epoch, 8U);
    put_nonce(w, v.nonce);
}
static void put_boundary(writer_t *w, uint64_t time) {
    put_integer(w, time, 8U);
    put_byte(w, 0U);
}
static void put_capabilities(writer_t *w, uint32_t bitrate) {
    put_integer(w, bitrate, 4U);
    put_byte(w, 1U);
}
h1_v2_payload_result_t h1_gateway_v2_payload_encode(const h1_v2_session_message_t *message,
                                                    h1_gateway_packet_v2_t *out_packet) {
    h1_gateway_packet_v2_t candidate = {0};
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
    w = (writer_t){candidate.payload, 0U, true};
    switch (message->type) {
    case H1_GATEWAY_V2_DISCOVER:
        break;
    case H1_GATEWAY_V2_DISCOVERY_REPORT: {
        const h1_v2_report_t *v = &message->body.report;
        put_integer(&w, v->boot, 8U);
        put_integer(&w, v->configuration, 8U);
        put_integer(&w, v->capture_epoch, 8U);
        put_byte(&w, (uint8_t)v->state);
        put_capabilities(&w, v->nominal_bitrate_bps);
        break;
    }
    case H1_GATEWAY_V2_START:
        put_proposal(&w, message->body.proposal);
        break;
    case H1_GATEWAY_V2_READY: {
        const h1_v2_ready_t *v = &message->body.ready;
        put_proposal(&w, v->proposal);
        put_integer(&w, v->capture_epoch, 8U);
        put_integer(&w, v->configuration, 8U);
        put_integer(&w, v->next_sequence, 8U);
        put_boundary(&w, v->device_time_us);
        put_capabilities(&w, v->nominal_bitrate_bps);
        break;
    }
    case H1_GATEWAY_V2_STOP:
        put_identity(&w, message->body.identity);
        break;
    case H1_GATEWAY_V2_STOPPED: {
        const h1_v2_stopped_t *v = &message->body.stopped;
        put_identity(&w, v->identity);
        put_integer(&w, v->next_sequence, 8U);
        put_boundary(&w, v->device_time_us);
        put_byte(&w, (uint8_t)v->disposition);
        if (v->disposition == H1_V2_TX_TERMINAL || v->disposition == H1_V2_TX_UNKNOWN) {
            put_integer(&w, v->tx_id, 8U);
        }
        if (v->disposition == H1_V2_TX_TERMINAL) {
            put_byte(&w, v->terminal_outcome);
        }
        break;
    }
    case H1_GATEWAY_V2_REFUSED: {
        const h1_v2_refused_t *v = &message->body.refused;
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

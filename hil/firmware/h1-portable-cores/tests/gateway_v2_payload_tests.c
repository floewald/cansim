/* Synthetic P1-P5 messages. Explicit checks remain active in Release/NDEBUG. */
#include "h1/gateway_session_payload_v2.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define CHECK(x)                                                                                   \
    do {                                                                                           \
        if (!(x)) {                                                                                \
            fprintf(stderr, "payload check failed line %d: %s\n", __LINE__, #x);                   \
            exit(EXIT_FAILURE);                                                                    \
        }                                                                                          \
    } while (0)

static h1_v2_proposal_t proposal(void) {
    h1_v2_proposal_t v = {7U, 2U, {0U}};
    memset(v.nonce, 0x11, sizeof(v.nonce));
    return v;
}
static h1_v2_identity_t identity(void) {
    h1_v2_identity_t v = {7U, 3U, {0U}};
    memset(v.nonce, 0x11, sizeof(v.nonce));
    return v;
}
static h1_v2_ready_t ready(void) {
    h1_v2_ready_t v = {0};
    v.proposal = proposal();
    v.capture_epoch = 3U;
    v.configuration = 11U;
    v.next_sequence = 42U;
    v.device_time_us = 1000U;
    v.nominal_bitrate_bps = 500000U;
    return v;
}
static void reject_packet(const h1_gateway_packet_v2_t *packet) {
    h1_v2_session_message_t output, sentinel;
    h1_gateway_packet_v2_t checked;
    uint8_t bytes[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t length;
    /* Correct envelope CRC isolates body rejection from a transport fault. */
    CHECK(h1_gateway_v2_encode(packet, bytes, sizeof(bytes), &length) == H1_GATEWAY_PACKET_OK);
    CHECK(h1_gateway_v2_decode(bytes, length, &checked) == H1_GATEWAY_PACKET_OK);
    memset(&sentinel, 0x5a, sizeof(sentinel));
    memcpy(&output, &sentinel, sizeof(output));
    CHECK(h1_gateway_v2_payload_decode(&checked, &output) != H1_V2_PAYLOAD_OK);
    CHECK(memcmp(&output, &sentinel, sizeof(output)) == 0);
}
static void reject_message(const h1_v2_session_message_t *message) {
    h1_gateway_packet_v2_t output, sentinel;
    memset(&sentinel, 0x5a, sizeof(sentinel));
    memcpy(&output, &sentinel, sizeof(output));
    CHECK(h1_gateway_v2_payload_encode(message, &output) != H1_V2_PAYLOAD_OK);
    CHECK(memcmp(&output, &sentinel, sizeof(output)) == 0);
}
static void vector(const char *name, const h1_v2_session_message_t *message) {
    h1_gateway_packet_v2_t packet, roundtrip, mutated;
    h1_v2_session_message_t decoded;
    uint8_t bytes[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t length, i;
    CHECK(h1_gateway_v2_payload_encode(message, &packet) == H1_V2_PAYLOAD_OK);
    CHECK(h1_gateway_v2_payload_decode(&packet, &decoded) == H1_V2_PAYLOAD_OK);
    CHECK(h1_gateway_v2_payload_encode(&decoded, &roundtrip) == H1_V2_PAYLOAD_OK);
    CHECK(roundtrip.type == packet.type && roundtrip.request_id == packet.request_id &&
          roundtrip.payload_length == packet.payload_length);
    CHECK(memcmp(roundtrip.payload, packet.payload, packet.payload_length) == 0);
    for (i = 0U; i < packet.payload_length; ++i) {
        mutated = packet;
        mutated.payload_length = (uint16_t)i;
        reject_packet(&mutated);
    }
    mutated = packet;
    mutated.payload[mutated.payload_length++] = 0U;
    reject_packet(&mutated);
    mutated = packet;
    mutated.request_id = 0U;
    reject_packet(&mutated);
    CHECK(h1_gateway_v2_encode(&packet, bytes, sizeof(bytes), &length) == H1_GATEWAY_PACKET_OK);
    printf("%s ", name);
    for (i = 0U; i < length; ++i) {
        printf("%02x", bytes[i]);
    }
    putchar('\n');
}
static void negative_values(void) {
    h1_v2_session_message_t m = {0};
    h1_gateway_packet_v2_t p;
    static const size_t ready_offsets[] = {32U, 64U, 69U};
    static const uint8_t ready_values[] = {4U, 1U, 0U};
    size_t i;
    m.request_id = 99U;
    m.type = H1_GATEWAY_V2_READY;
    m.body.ready = ready();
    CHECK(h1_gateway_v2_payload_encode(&m, &p) == H1_V2_PAYLOAD_OK);
    for (i = 0U; i < sizeof(ready_offsets) / sizeof(ready_offsets[0]); ++i) {
        h1_gateway_packet_v2_t changed = p;
        changed.payload[ready_offsets[i]] = ready_values[i];
        reject_packet(&changed);
    }
    memset(&p.payload[65], 0, 4U);
    reject_packet(&p);
    m.body.ready.proposal.predecessor_epoch = UINT64_MAX;
    reject_message(&m);
    m.type = H1_GATEWAY_V2_START;
    m.body.proposal = proposal();
    memset(m.body.proposal.nonce, 0, 16U);
    reject_message(&m);
    m.type = H1_GATEWAY_V2_STOP;
    m.body.identity = identity();
    m.body.identity.capture_epoch = 0U;
    reject_message(&m);
    m.type = H1_GATEWAY_V2_DISCOVERY_REPORT;
    m.body.report = (h1_v2_report_t){7U, 11U, 0U, H1_V2_CAPTURING, 500000U};
    reject_message(&m);
    m.body.report.state = (h1_v2_capture_state_t)0x100;
    reject_message(&m); /* Narrowing must not turn it into Idle. */
    m.type = H1_GATEWAY_V2_STOPPED;
    memset(&m.body.stopped, 0, sizeof(m.body.stopped));
    m.body.stopped.identity = identity();
    m.body.stopped.disposition = H1_V2_TX_UNKNOWN;
    reject_message(&m); /* zero referenced TX */
    m.body.stopped.tx_id = 9U;
    m.body.stopped.disposition = H1_V2_TX_TERMINAL;
    m.body.stopped.terminal_outcome = 5U;
    reject_message(&m);
    m.type = H1_GATEWAY_V2_REFUSED;
    m.body.refused = (h1_v2_refused_t){0};
    m.body.refused.operation = H1_GATEWAY_V2_STOP;
    m.body.refused.reason = H1_V2_REFUSAL_BUSY;
    m.body.refused.context = H1_V2_CONTEXT_PROPOSAL;
    m.body.refused.value.proposal = proposal();
    reject_message(&m);
    m.body.refused.context = H1_V2_CONTEXT_NONE;
    reject_message(&m);
    m.body.refused.operation = (h1_gateway_v2_type_t)0x101;
    m.body.refused.reason = H1_V2_REFUSAL_UNSUPPORTED;
    reject_message(&m);
    m.type = H1_GATEWAY_V2_EVIDENCE;
    reject_message(&m);
    p = (h1_gateway_packet_v2_t){0};
    p.request_id = 99U;
    for (i = 0U; i < 3U; ++i) {
        p.type = i == 0U ? H1_GATEWAY_V2_EVIDENCE
                         : (i == 1U ? H1_GATEWAY_V2_TX_REQUEST : H1_GATEWAY_V2_TX_RESULT);
        reject_packet(&p);
    }
    m.type = H1_GATEWAY_V2_DISCOVER;
    m.request_id = 0U;
    reject_message(&m);
}
int main(void) {
    h1_v2_session_message_t m = {0};
    m.request_id = 99U;
    negative_values();
    puts("# cansim-gateway-session-payload-v2");
    m.type = H1_GATEWAY_V2_DISCOVER;
    vector("discover", &m);
    m.type = H1_GATEWAY_V2_DISCOVERY_REPORT;
    m.body.report = (h1_v2_report_t){7U, 11U, 0U, H1_V2_IDLE, 500000U};
    vector("report_idle", &m);
    m.body.report.capture_epoch = 3U;
    m.body.report.state = H1_V2_CAPTURING;
    vector("report_active", &m);
    m.type = H1_GATEWAY_V2_START;
    m.body.proposal = proposal();
    vector("start", &m);
    m.type = H1_GATEWAY_V2_READY;
    m.body.ready = ready();
    vector("ready", &m);
    m.type = H1_GATEWAY_V2_STOP;
    m.body.identity = identity();
    vector("stop", &m);
    m.type = H1_GATEWAY_V2_STOPPED;
    memset(&m.body.stopped, 0, sizeof(m.body.stopped));
    m.body.stopped.identity = identity();
    m.body.stopped.next_sequence = 42U;
    m.body.stopped.device_time_us = 1000U;
    vector("stopped_none", &m);
    m.body.stopped.disposition = H1_V2_TX_TERMINAL;
    m.body.stopped.tx_id = 9U;
    vector("stopped_terminal", &m);
    m.body.stopped.disposition = H1_V2_TX_UNKNOWN;
    vector("stopped_unknown", &m);
    m.type = H1_GATEWAY_V2_REFUSED;
    m.body.refused = (h1_v2_refused_t){0};
    m.body.refused.operation = H1_GATEWAY_V2_DISCOVER;
    m.body.refused.reason = H1_V2_REFUSAL_UNSUPPORTED;
    vector("refused_discover", &m);
    m.body.refused.operation = H1_GATEWAY_V2_START;
    m.body.refused.reason = H1_V2_REFUSAL_BUSY;
    m.body.refused.context = H1_V2_CONTEXT_PROPOSAL;
    m.body.refused.value.proposal = proposal();
    vector("refused_start", &m);
    m.body.refused.operation = H1_GATEWAY_V2_STOP;
    m.body.refused.reason = H1_V2_REFUSAL_STALE;
    m.body.refused.context = H1_V2_CONTEXT_IDENTITY;
    m.body.refused.value.identity = identity();
    vector("refused_stop", &m);
    m.body.refused.operation = H1_GATEWAY_V2_START;
    m.body.refused.reason = H1_V2_REFUSAL_MALFORMED;
    m.body.refused.context = H1_V2_CONTEXT_NONE;
    vector("refused_malformed", &m);
    m.type = H1_GATEWAY_V2_START;
    m.body.proposal = proposal();
    m.body.proposal.predecessor_epoch = UINT64_MAX;
    vector("start_exhausted", &m);
    m.type = H1_GATEWAY_V2_READY;
    m.body.ready = ready();
    m.body.ready.proposal.predecessor_epoch = UINT64_MAX - 1U;
    m.body.ready.capture_epoch = UINT64_MAX;
    m.body.ready.configuration = UINT64_MAX;
    m.body.ready.next_sequence = UINT64_MAX;
    m.body.ready.device_time_us = UINT64_MAX;
    m.body.ready.nominal_bitrate_bps = UINT32_MAX;
    vector("ready_max", &m);
    m.type = H1_GATEWAY_V2_START;
    m.body.proposal = proposal();
    memset(m.body.proposal.nonce, 0x22, 16U);
    vector("start_other_nonce", &m);
    m.type = H1_GATEWAY_V2_REFUSED;
    m.body.refused = (h1_v2_refused_t){0};
    m.body.refused.operation = H1_GATEWAY_V2_START;
    m.body.refused.reason = H1_V2_REFUSAL_EXHAUSTED;
    m.body.refused.context = H1_V2_CONTEXT_PROPOSAL;
    m.body.refused.value.proposal = proposal();
    m.body.refused.value.proposal.predecessor_epoch = UINT64_MAX;
    vector("refused_exhausted", &m);
    m.type = H1_GATEWAY_V2_DISCOVERY_REPORT;
    m.body.report = (h1_v2_report_t){0U, 0U, 0U, H1_V2_FAILED, 500000U};
    vector("report_failed", &m);
    return EXIT_SUCCESS;
}

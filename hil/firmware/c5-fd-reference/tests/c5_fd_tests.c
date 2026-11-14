#include "c5_fd.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define CHECK(test) do {                                                     \
    if (!(test)) {                                                           \
        fprintf(stderr, "line %d: %s\n", __LINE__, #test);                   \
        exit(EXIT_FAILURE);                                                  \
    }                                                                        \
} while (0)

static const uint32_t sequence = UINT32_C(0xf1020304);
static const uint16_t value = UINT16_C(0xba98);

/* Independent wire examples catch a shared byte-order or ID error in both roles. */
static const c5_fd_frame_t expected_request = {
    .id = 0x510, .length = 12, .fd = true, .brs = true,
    .data = {1, 1, 4, 3, 2, 0xf1, 0x98, 0xba, 0, 0, 0, 0},
};
static const c5_fd_frame_t expected_reply = {
    .id = 0x511, .length = 12, .fd = true, .brs = true,
    .data = {1, 2, 4, 3, 2, 0xf1, 0x98, 0xba, 0, 0, 0, 0},
};

static void check_frame(const c5_fd_frame_t *got, const c5_fd_frame_t *expected) {
    CHECK(got->id == expected->id && got->length == expected->length);
    CHECK(got->extended == expected->extended && got->remote == expected->remote);
    CHECK(got->fd == expected->fd && got->brs == expected->brs);
    CHECK(memcmp(got->data, expected->data, got->length) == 0);
}

static void test_one_exchange(void) {
    c5_fd_gateway_t gateway = {.mode = C5_EXCHANGE};
    c5_fd_ecu_t ecu = {.mode = C5_EXCHANGE};
    c5_fd_frame_t request = expected_reply, reply;

    CHECK(!c5_fd_gateway_accept(&gateway, &expected_reply));
    CHECK(!c5_fd_gateway_request(&gateway, 0, value, &request));
    CHECK(!c5_fd_gateway_request(&gateway, sequence, value, NULL));
    CHECK(!gateway.issued && !gateway.pending && !gateway.sequence && !gateway.value);
    check_frame(&request, &expected_reply);
    CHECK(c5_fd_gateway_request(&gateway, sequence, value, &request));
    check_frame(&request, &expected_request);
    CHECK(gateway.pending && gateway.issued);
    CHECK(gateway.sequence == sequence && gateway.value == value);
    CHECK(!c5_fd_gateway_request(&gateway, sequence + 1, value, &request));
    check_frame(&request, &expected_request);

    CHECK(!c5_fd_gateway_accept(&gateway, NULL));
    CHECK(!c5_fd_ecu_reply(&ecu, NULL, &reply));
    CHECK(!c5_fd_ecu_reply(&ecu, &request, NULL));
    CHECK(c5_fd_ecu_reply(&ecu, &request, &reply));
    check_frame(&reply, &expected_reply);
    CHECK(ecu.replied);
    c5_fd_frame_t late_request = request;
    late_request.data[2]++;
    CHECK(!c5_fd_ecu_reply(&ecu, &late_request, &reply));
    check_frame(&reply, &expected_reply);

    /* Valid replies from a different exchange cannot settle this one. */
    c5_fd_frame_t wrong = reply;
    wrong.data[5] ^= 0x80;
    CHECK(!c5_fd_gateway_accept(&gateway, &wrong));
    wrong = reply;
    wrong.data[7] ^= 0x80;
    CHECK(!c5_fd_gateway_accept(&gateway, &wrong));
    CHECK(gateway.pending && c5_fd_gateway_accept(&gateway, &reply));
    CHECK(!gateway.pending && gateway.issued);
    CHECK(!c5_fd_gateway_accept(&gateway, &reply));
    CHECK(!c5_fd_gateway_request(&gateway, sequence + 1, value, &request));
}

/* An invalid request/reply cannot consume a response or disturb a pending
 * exchange. Start each case with the same legitimate correlated request. */
static void check_ignored(const c5_fd_frame_t *invalid) {
    c5_fd_gateway_t gateway = {.mode = C5_EXCHANGE};
    c5_fd_ecu_t ecu = {.mode = C5_EXCHANGE};
    c5_fd_frame_t output = {.id = 0x321, .length = 6, .data = {1, 3, 5, 7, 9, 11}};
    unsigned char original[sizeof(output)];
    c5_fd_frame_t issued;
    memcpy(original, &output, sizeof(output));

    CHECK(c5_fd_gateway_request(&gateway, sequence, value, &issued));
    CHECK(!c5_fd_gateway_accept(&gateway, invalid));
    CHECK(gateway.mode == C5_EXCHANGE && gateway.issued && gateway.pending);
    CHECK(gateway.sequence == sequence && gateway.value == value);
    CHECK(!c5_fd_ecu_reply(&ecu, invalid, &output));
    CHECK(ecu.mode == C5_EXCHANGE && !ecu.replied);
    CHECK(memcmp(original, &output, sizeof(output)) == 0);
}

static void test_identity_and_payload(const c5_fd_frame_t *valid) {
    c5_fd_frame_t bad = *valid;
    bad.id ^= 1;   /* Correct numeric ID for the opposite role. */
    check_ignored(&bad);
    bad = *valid;
    bad.extended = true;
    check_ignored(&bad);
    bad = *valid;
    bad.remote = true;
    check_ignored(&bad);
    bad = *valid;
    bad.fd = false;
    check_ignored(&bad);
    bad.brs = false;
    bad.length = 8;   /* Classic CAN, with the same first eight bytes. */
    check_ignored(&bad);
    bad = *valid;
    bad.brs = false;
    check_ignored(&bad);
    bad = *valid;
    bad.length = 8;
    check_ignored(&bad);
    bad.length = 16;
    check_ignored(&bad);
    bad.length = 9;   /* DLC was copied where decoded length belongs. */
    check_ignored(&bad);
    bad = *valid;
    bad.data[0]++;
    check_ignored(&bad);
    bad = *valid;
    bad.data[1] ^= 3;  /* Valid kind for the opposite role. */
    check_ignored(&bad);
    bad = *valid;
    memset(&bad.data[2], 0, 4);
    check_ignored(&bad);
    for (size_t pad = 8; pad < 12; ++pad) {
        bad = *valid;
        bad.data[pad] = 1;
        check_ignored(&bad);
    }
}

static void test_disabled_modes_and_missing_peer(void) {
    const c5_fd_mode_t modes[] = {C5_INACTIVE, C5_LISTEN_ONLY};
    for (size_t i = 0; i < sizeof(modes) / sizeof(modes[0]); ++i) {
        c5_fd_gateway_t gateway = {.mode = modes[i]};
        c5_fd_ecu_t ecu = {.mode = modes[i]};
        const c5_fd_frame_t sentinel = {.id = 0x322, .length = 1, .data = {0xaf}};
        c5_fd_frame_t out = sentinel;
        CHECK(!c5_fd_gateway_request(&gateway, sequence, value, &out));
        CHECK(!gateway.issued && !gateway.pending);
        CHECK(!c5_fd_ecu_reply(&ecu, &expected_request, &out));
        CHECK(!ecu.replied);
        check_frame(&out, &sentinel);

        /* A listening gateway cannot complete even a previously issued request. */
        gateway.mode = C5_EXCHANGE;
        CHECK(c5_fd_gateway_request(&gateway, sequence, value, &out));
        gateway.mode = modes[i];
        CHECK(!c5_fd_gateway_accept(&gateway, &expected_reply));
        CHECK(gateway.pending);

        /* With no active responder, the actual request remains unanswered. */
        c5_fd_frame_t unanswered = sentinel;
        CHECK(!c5_fd_ecu_reply(&ecu, &out, &unanswered));
        check_frame(&unanswered, &sentinel);
        gateway.mode = C5_EXCHANGE;
        CHECK(!c5_fd_gateway_request(&gateway, sequence + 1, value, &out));
        CHECK(gateway.issued && gateway.pending);
    }
}

static void test_value_bounds(void) {
    const uint16_t values[] = {0, UINT16_MAX};
    for (size_t i = 0; i < sizeof(values) / sizeof(values[0]); ++i) {
        c5_fd_gateway_t gateway = {.mode = C5_EXCHANGE};
        c5_fd_ecu_t ecu = {.mode = C5_EXCHANGE};
        c5_fd_frame_t request, reply;
        CHECK(c5_fd_gateway_request(&gateway, UINT32_MAX, values[i], &request));
        CHECK(c5_fd_ecu_reply(&ecu, &request, &reply));
        CHECK(c5_fd_gateway_accept(&gateway, &reply));
    }
}

int main(void) {
    test_one_exchange();
    test_identity_and_payload(&expected_request);
    test_identity_and_payload(&expected_reply);
    test_disabled_modes_and_missing_peer();
    test_value_bounds();
    puts("C5 FD host checks passed: wire examples, identity, one-shot exchange and passive roles");
    return EXIT_SUCCESS;
}

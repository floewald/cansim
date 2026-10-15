/* Synthetic wire output from the real portable runtime, not hand-built
 * envelopes or hardware bytes. Keep independent of the Rust consumer. */
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#include "h1/gateway_runtime.h"

typedef struct {
    const char *scenario;
    unsigned int index;
} output_t;

/* Do not put runtime calls inside assert: Release/NDEBUG must still generate
 * the same fixture and exercise the actual producer. */
static void require(bool condition) {
    if (!condition) {
        fputs("gateway startup fixture generation failed\n", stderr);
        exit(EXIT_FAILURE);
    }
}

static bool emit(void *context, const h1_gateway_packet_t *packet) {
    output_t *output = context;
    uint8_t bytes[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t length = 0U;
    require(h1_gateway_packet_encode(packet, bytes, sizeof(bytes), &length) ==
            H1_GATEWAY_PACKET_OK);
    require(printf("%s.%u ", output->scenario, output->index++) > 0);
    for (size_t index = 0U; index < length; ++index) {
        require(printf("%02x", (unsigned int)bytes[index]) == 2);
    }
    require(putchar('\n') != EOF);
    return true;
}

static void request(h1_gateway_runtime_t *runtime, uint64_t time) {
    const h1_gateway_packet_t request_packet = {
        .type = H1_GATEWAY_PACKET_CAPABILITY_REQUEST,
        .request_id = 99U,
        .payload_length = 0U,
    };
    uint8_t bytes[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t length = 0U;
    require(h1_gateway_packet_encode(&request_packet, bytes, sizeof(bytes), &length) ==
            H1_GATEWAY_PACKET_OK);
    for (size_t index = 0U; index < length; ++index) {
        const h1_gateway_runtime_uart_result_t result =
            h1_gateway_runtime_receive_uart_byte(runtime, bytes[index], time);
        require(result == (index + 1U == length
            ? H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY
            : H1_GATEWAY_RUNTIME_UART_NO_PACKET));
    }
}

static void response(h1_gateway_runtime_t *runtime, output_t *output) {
    h1_gateway_packet_t packet;
    require(h1_gateway_runtime_peek_capability_response(runtime, &packet));
    require(h1_gateway_runtime_write_response(runtime, &packet, emit, output));
    h1_gateway_runtime_capability_write_complete(runtime, true);
}

static void drain(h1_gateway_runtime_t *runtime, output_t *output) {
    h1_gateway_packet_t packet;
    while (h1_gateway_runtime_pop_evidence(runtime, &packet)) {
        require(emit(output, &packet));
    }
}

static h1_can_frame_t frame(void) {
    const h1_can_frame_t value = {
        .identifier = 0x101U,
        .dlc = 8U,
        .data = {0U, 0U, 0U, 0U, 4U, 1U, 100U, 0U},
    };
    return value;
}

int main(void) {
    h1_gateway_runtime_t runtime;
    h1_can_frame_t observed = frame();
    output_t cold = {.scenario = "cold", .index = 0U};
    output_t warm = {.scenario = "warm", .index = 0U};
    output_t recovery = {.scenario = "recovery", .index = 0U};
    puts("# cansim-gateway-startup-producer-v1");
    puts("# Synthetic portable-C runtime output; see gateway-startup-producer-v1.md.");

    h1_gateway_runtime_init(&runtime, 7U, 11U);
    require(h1_gateway_runtime_observe_classic(&runtime, &observed, 9U) ==
            H1_GATEWAY_RUNTIME_EVIDENCE_IGNORED_SESSION_NOT_ACTIVE);
    request(&runtime, 10U);
    require(h1_gateway_runtime_observe_classic(&runtime, &observed, 11U) ==
            H1_GATEWAY_RUNTIME_EVIDENCE_IGNORED_SESSION_NOT_ACTIVE);
    response(&runtime, &cold);
    require(h1_gateway_runtime_observe_classic(&runtime, &observed, 12U) ==
            H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);
    drain(&runtime, &cold);
    require(cold.index == 2U);

    h1_gateway_runtime_init(&runtime, 7U, 11U);
    request(&runtime, 20U);
    response(&runtime, &warm);
    require(h1_gateway_runtime_observe_classic(&runtime, &observed, 21U) ==
            H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);
    request(&runtime, 22U);
    observed.data[5] = 2U;
    require(h1_gateway_runtime_observe_classic(&runtime, &observed, 23U) ==
            H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);
    /* Actual writer must distinguish the prefix admitted before its reply
     * from newer evidence. The consumer tests decide what that means. */
    response(&runtime, &warm);
    drain(&runtime, &warm);
    require(warm.index == 4U);

    h1_gateway_runtime_init(&runtime, 7U, 11U);
    request(&runtime, 30U);
    response(&runtime, &recovery);
    require(h1_gateway_runtime_observe_classic(&runtime, &observed, 31U) ==
            H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);
    h1_gateway_runtime_write_failed(&runtime);
    request(&runtime, 32U);
    response(&runtime, &recovery);
    require(h1_gateway_runtime_observe_classic(&runtime, &observed, 33U) ==
            H1_GATEWAY_RUNTIME_EVIDENCE_RETAINED);
    drain(&runtime, &recovery);
    require(recovery.index == 4U);
    return ferror(stdout) ? EXIT_FAILURE : EXIT_SUCCESS;
}

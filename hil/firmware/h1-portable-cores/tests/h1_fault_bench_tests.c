#include <assert.h>
#include <stdio.h>
#include <string.h>

#include "h1/fault_bench.h"
#include "h1/gateway_payload.h"
#include "h1/motor_ecu.h"

static h1_gateway_packet_t observation(void) {
    h1_gateway_packet_t packet = {.type = H1_GATEWAY_PACKET_EVENT, .payload_length = 38U};
    /* Valid envelope is sufficient here; real payload admission stays in the
     * gateway runtime. Byte33 tags the Classic observation at the egress seam. */
    packet.payload[33] = 1U;
    return packet;
}

static bool damage(h1_gateway_fault_bench_t *policy, const h1_gateway_packet_t *packet) {
    uint8_t framed[H1_GATEWAY_MAX_FRAMED_BYTES];
    uint8_t original[H1_GATEWAY_MAX_FRAMED_BYTES];
    size_t length = 0;
    h1_gateway_packet_t decoded;
    assert(h1_gateway_packet_encode(packet, framed, sizeof(framed), &length) == H1_GATEWAY_PACKET_OK);
    memcpy(original, framed, length);
    const bool changed = h1_gateway_fault_bench_damage(policy, packet, framed, length);
    if (changed) {
        assert(framed[0] == 0xffU && framed[length - 1U] == 0U);
        assert(memcmp(original + 1U, framed + 1U, length - 1U) == 0);
        assert(h1_gateway_packet_decode(framed, length, &decoded) == H1_GATEWAY_PACKET_COBS_MALFORMED);
    } else {
        assert(memcmp(original, framed, length) == 0);
        assert(h1_gateway_packet_decode(framed, length, &decoded) == H1_GATEWAY_PACKET_OK);
    }
    return changed;
}

static void gateway_one_shot(void) {
    const h1_gateway_packet_t event = observation();
    h1_gateway_fault_bench_t policy;
    h1_gateway_fault_bench_init(&policy, true);
    assert(!damage(&policy, &event));
    h1_gateway_fault_bench_capability_complete(&policy, false);
    assert(!damage(&policy, &event));
    h1_gateway_fault_bench_capability_complete(&policy, true);
    h1_gateway_packet_t other = event;
    other.type = H1_GATEWAY_PACKET_CAPABILITIES;
    assert(!damage(&policy, &other));
    other.type = H1_GATEWAY_PACKET_TX_RESULT;
    assert(!damage(&policy, &other));
    other = event;
    other.payload[33] = 3U; /* Health, not a Classic observation. */
    assert(!damage(&policy, &other));
    assert(!damage(&policy, &event));
    h1_gateway_fault_bench_capability_complete(&policy, true); /* Refresh doesn't rearm. */
    assert(!damage(&policy, &event));
    assert(!damage(&policy, &event));
    assert(damage(&policy, &event));
    h1_gateway_fault_bench_capability_complete(&policy, true);
    for (unsigned int i = 0; i < 100U; ++i) {
        assert(!damage(&policy, &event));
    }
    h1_gateway_fault_bench_init(&policy, false);
    h1_gateway_fault_bench_capability_complete(&policy, true);
    for (unsigned int i = 0; i < 10U; ++i) {
        assert(!damage(&policy, &event));
    }
}

static void ecu_bounded_silence(void) {
    h1_motor_ecu_t normal, faulted;
    h1_ecu_fault_bench_t enabled, repeated, disabled;
    h1_motor_ecu_init(&normal);
    h1_motor_ecu_init(&faulted);
    h1_ecu_fault_bench_init(&enabled, true);
    h1_ecu_fault_bench_init(&repeated, true);
    h1_ecu_fault_bench_init(&disabled, false);
    unsigned int suppressed = 0U, heartbeats_in_pause = 0U;
    uint8_t baseline_counter = 0U;
    for (unsigned int tick = 1; tick <= 1300U; ++tick) {
        h1_motor_ecu_outputs_t expected, observed;
        if (tick == 1000U) {
            /* Virtual input only: prove publication silence does not freeze
             * the plant or prevent command processing during the window. */
            const h1_can_frame_t command = {
                .identifier = H1_MOTOR_COMMAND_ID, .dlc = 3U, .data = {0xe8U, 3U, 1U}
            };
            assert(h1_motor_ecu_receive(&normal, &command) == H1_MOTOR_COMMAND_ACCEPTED);
            assert(h1_motor_ecu_receive(&faulted, &command) == H1_MOTOR_COMMAND_ACCEPTED);
        }
        h1_motor_ecu_tick_10ms(&normal, &expected);
        h1_motor_ecu_tick_10ms(&faulted, &observed);
        const bool skip = h1_ecu_fault_bench_suppress_status(&enabled, observed.publish_status);
        assert(skip == h1_ecu_fault_bench_suppress_status(&repeated, observed.publish_status));
        assert(!h1_ecu_fault_bench_suppress_status(&disabled, observed.publish_status));
        assert(skip == (observed.publish_status && tick >= 1000U && tick < 1200U));
        assert(memcmp(&normal, &faulted, sizeof(normal)) == 0);
        assert(observed.publish_heartbeat == expected.publish_heartbeat);
        if (skip) { ++suppressed; }
        if (tick == 990U) { baseline_counter = observed.status.data[5]; }
        if (tick >= 1000U && tick < 1200U && observed.publish_heartbeat) { ++heartbeats_in_pause; }
        if (tick == 1200U) {
            assert(observed.publish_status && !skip);
            assert(faulted.actual_position_ticks > 0U);
            assert((uint8_t)(observed.status.data[5] - baseline_counter) == 21U);
        }
    }
    assert(suppressed == 20U && heartbeats_in_pause == 4U);
    // Long-running policies cannot wrap and accidentally reenter the window.
    for (unsigned int i = 0; i < 70000U; ++i) {
        assert(!h1_ecu_fault_bench_suppress_status(&enabled, true));
    }
}

int main(void) {
    gateway_one_shot();
    gateway_one_shot(); /* Same inputs/decision order, no global injection state. */
    ecu_bounded_silence();
    puts("fault bench portable contracts passed");
    return 0;
}

#include "h1/fault_bench.h"
#include "h1/gateway_payload.h"

void h1_gateway_fault_bench_init(h1_gateway_fault_bench_t *policy, bool enabled) {
    *policy = (h1_gateway_fault_bench_t){.enabled = enabled};
}

void h1_gateway_fault_bench_capability_complete(h1_gateway_fault_bench_t *policy, bool written) {
    /* A capability refresh is readback, not a fresh fault experiment. */
    policy->capability_written = policy->capability_written || written;
}

bool h1_gateway_fault_bench_damage(
    h1_gateway_fault_bench_t *policy,
    const h1_gateway_packet_t *packet,
    uint8_t *framed,
    size_t length
) {
    if (!policy->enabled || !policy->capability_written || policy->attempted ||
        packet == NULL || framed == NULL || length < 2U ||
        length > H1_GATEWAY_MAX_FRAMED_BYTES || framed[length - 1U] != 0U ||
        packet->type != H1_GATEWAY_PACKET_EVENT || packet->request_id != 0U ||
        packet->payload_length < H1_GATEWAY_METADATA_BYTES + 5U ||
        packet->payload[H1_GATEWAY_METADATA_BYTES] != H1_GATEWAY_EVENT_OBSERVED_CLASSIC) {
        return false;
    }
    ++policy->eligible_writes;
    if (policy->eligible_writes != H1_FAULT_GATEWAY_OBSERVATION_ORDINAL) {
        return false;
    }
    /* 0xff demands 254 following encoded bytes, more than this protocol's
     * bounded maximum129. Only wire bytes change, never the source CAN fact;
     * retaining the delimiter lets the receiver resynchronize normally. */
    framed[0] = 0xffU;
    policy->attempted = true;
    return true;
}

void h1_ecu_fault_bench_init(h1_ecu_fault_bench_t *policy, bool enabled) {
    *policy = (h1_ecu_fault_bench_t){.enabled = enabled};
}

bool h1_ecu_fault_bench_suppress_status(h1_ecu_fault_bench_t *policy, bool status_due) {
    /* Saturate beyond the finite window: long runs must not wrap back into it. */
    if (policy->executed_ticks < H1_FAULT_STATUS_PAUSE_END_TICK) {
        ++policy->executed_ticks;
    }
    return policy->enabled && status_due &&
           policy->executed_ticks >= H1_FAULT_STATUS_PAUSE_BEGIN_TICK &&
           policy->executed_ticks < H1_FAULT_STATUS_PAUSE_END_TICK;
}

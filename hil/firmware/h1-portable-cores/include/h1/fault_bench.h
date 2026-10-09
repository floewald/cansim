#ifndef CANSIM_H1_FAULT_BENCH_H
#define CANSIM_H1_FAULT_BENCH_H

#include "h1/gateway_packet.h"

enum {
    H1_FAULT_GATEWAY_OBSERVATION_ORDINAL = 4,
    H1_FAULT_STATUS_PAUSE_BEGIN_TICK = 1000,
    H1_FAULT_STATUS_PAUSE_END_TICK = 1200,
};

/* Policy only: no UART, controller, clock, authority or actuator access. */
typedef struct {
    bool enabled;
    bool capability_written;
    bool attempted;
    uint8_t eligible_writes;
} h1_gateway_fault_bench_t;

typedef struct {
    bool enabled;
    uint16_t executed_ticks;
} h1_ecu_fault_bench_t;

void h1_gateway_fault_bench_init(h1_gateway_fault_bench_t *policy, bool enabled);
void h1_gateway_fault_bench_capability_complete(h1_gateway_fault_bench_t *policy, bool written);
/* Called only after normal encoding. At most one attempted damaged write per
 * boot; success/delivery remains the UART adapter's responsibility. */
bool h1_gateway_fault_bench_damage(
    h1_gateway_fault_bench_t *policy,
    const h1_gateway_packet_t *packet,
    uint8_t *framed,
    size_t length
);
void h1_ecu_fault_bench_init(h1_ecu_fault_bench_t *policy, bool enabled);
/* Call once AFTER each motor core tick, whether status was due or not. The
 * counter is executed fixture ticks, not elapsed host or device wall time. */
bool h1_ecu_fault_bench_suppress_status(h1_ecu_fault_bench_t *policy, bool status_due);

#endif

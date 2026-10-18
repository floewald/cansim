#ifndef CANSIM_GATEWAY_GUARDED_V2_ESP_IDF_H
#define CANSIM_GATEWAY_GUARDED_V2_ESP_IDF_H
#include "h1/gateway_guarded_runtime_v2.h"
#include "h1_gateway_diagnostics.h"
/* One serialized owner. Start once per device boot; step only on that task.
 * Kept callable separately so host tests exercise this exact platform binding. */
bool h1_gateway_guarded_v2_start(h1_v2_guarded_runtime_t *runtime, int tx_gpio, int rx_gpio);
void h1_gateway_guarded_v2_step(h1_v2_guarded_runtime_t *runtime);
/* Optional caller-owned diagnostic record: no callback, transport or recovery. */
bool h1_gateway_guarded_v2_start_diagnosed(h1_v2_guarded_runtime_t *runtime,
    int tx_gpio, int rx_gpio, h1_gateway_diagnostics_t *diagnostics);
void h1_gateway_guarded_v2_step_diagnosed(h1_v2_guarded_runtime_t *runtime,
    h1_gateway_diagnostics_t *diagnostics);
#endif

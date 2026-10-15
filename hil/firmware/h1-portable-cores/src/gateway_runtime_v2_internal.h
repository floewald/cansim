#ifndef CANSIM_GATEWAY_RUNTIME_V2_INTERNAL_H
#define CANSIM_GATEWAY_RUNTIME_V2_INTERNAL_H
#include "h1/gateway_rx_runtime_v2.h"
/* Private shared writer seam. Only the owning RX/guarded components may call
 * these; no external caller may inject evidence or bypass command policy. */
void h1_v2_runtime_fail(h1_v2_rx_runtime_t *r, h1_v2_rx_failure_t reason);
bool h1_v2_runtime_append(h1_v2_rx_runtime_t *r,
                          const h1_gateway_packet_v2_t *packet, uint64_t now);
h1_v2_rx_receive_result_t h1_v2_runtime_prepare(h1_v2_rx_runtime_t *r,
                                                h1_v2_session_message_t m,
                                                uint8_t effect);
h1_v2_rx_receive_result_t h1_v2_runtime_refuse(h1_v2_rx_runtime_t *r,
                                               const h1_v2_session_message_t *m,
                                               h1_v2_refusal_reason_t reason);
#endif

#ifndef CANSIM_GATEWAY_FRAMING_INTERNAL_H
#define CANSIM_GATEWAY_FRAMING_INTERNAL_H

/* Shared integrity primitives, not shared version or payload admission. Keep
 * this header private: callers select a public v1, v2 or v3 packet codec. */
#include "h1/gateway_packet.h"
h1_gateway_packet_result_t h1_cobs_encode(const uint8_t *input, size_t input_length,
                                          uint8_t *output, size_t output_capacity,
                                          size_t *out_length);
h1_gateway_packet_result_t h1_cobs_decode(const uint8_t *input, size_t input_length,
                                          uint8_t *output, size_t output_capacity,
                                          size_t *out_length);
#endif

#ifndef CANSIM_GATEWAY_CAPABILITIES_V3_H
#define CANSIM_GATEWAY_CAPABILITIES_V3_H
#include <stdbool.h>
#include <stdint.h>
/* Shared reported configuration, not readiness or chosen-profile agreement. */
typedef struct {
    bool supports_classic_can, supports_can_fd;
    uint32_t nominal_bitrate_bps, data_bitrate_bps; /* zero data iff Classic-only */
} h1_v3_capabilities_t;
static inline bool h1_v3_capabilities_valid(h1_v3_capabilities_t v) {
    return v.nominal_bitrate_bps != 0U && v.supports_classic_can &&
           v.supports_can_fd == (v.data_bitrate_bps != 0U);
}
#endif

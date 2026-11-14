#ifndef CANSIM_GATEWAY_CAPABILITIES_IO_V3_H
#define CANSIM_GATEWAY_CAPABILITIES_IO_V3_H
#include "gateway_payload_io_v2.h"
#include "h1/gateway_capabilities_v3.h"
static inline h1_v3_capabilities_t get_capabilities_v3(reader_t *r) {
    h1_v3_capabilities_t v={0};
    v.nominal_bitrate_bps=(uint32_t)get_integer(r,4U);
    uint8_t modes=get_byte(r);
    v.supports_classic_can=(modes & 1U)!=0U;v.supports_can_fd=(modes & 2U)!=0U;
    v.data_bitrate_bps=(uint32_t)get_integer(r,4U);
    if ((modes != 1U && modes != 3U) || !h1_v3_capabilities_valid(v)) r->valid=false;
    return v;
}
static inline void put_capabilities_v3(writer_t *w,h1_v3_capabilities_t v) {
    if (!h1_v3_capabilities_valid(v)) {w->valid=false;return;}
    put_integer(w,v.nominal_bitrate_bps,4U);put_byte(w,v.supports_can_fd?3U:1U);
    put_integer(w,v.data_bitrate_bps,4U);
}
#endif

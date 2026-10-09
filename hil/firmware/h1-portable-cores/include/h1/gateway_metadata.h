#ifndef CANSIM_H1_GATEWAY_METADATA_H
#define CANSIM_H1_GATEWAY_METADATA_H

#include <stdint.h>

#include "h1/gateway_payload.h"

/* One boot/config-scoped sequence source shared by every outgoing H1 packet. */
typedef struct {
    uint64_t boot_id;
    uint64_t configuration_epoch;
    uint64_t next_stream_sequence;
} h1_gateway_metadata_source_t;

void h1_gateway_metadata_source_init(
    h1_gateway_metadata_source_t *source,
    uint64_t boot_id,
    uint64_t configuration_epoch
);

/* Prepares, but does not consume, the next sequence position. */
bool h1_gateway_metadata_source_prepare(
    const h1_gateway_metadata_source_t *source,
    uint64_t software_receive_time_us,
    h1_gateway_event_metadata_t *out_metadata
);

/* Consumes exactly one prepared/admitted stream position. */
void h1_gateway_metadata_source_commit(h1_gateway_metadata_source_t *source);

#endif

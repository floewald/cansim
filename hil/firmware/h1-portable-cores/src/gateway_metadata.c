#include "h1/gateway_metadata.h"

void h1_gateway_metadata_source_init(
    h1_gateway_metadata_source_t *source,
    uint64_t boot_id,
    uint64_t configuration_epoch
) {
    if (source == NULL) {
        return;
    }
    source->boot_id = boot_id;
    source->configuration_epoch = configuration_epoch;
    source->next_stream_sequence = 0U;
}

bool h1_gateway_metadata_source_prepare(
    const h1_gateway_metadata_source_t *source,
    uint64_t software_receive_time_us,
    h1_gateway_event_metadata_t *out_metadata
) {
    if (source == NULL || out_metadata == NULL) {
        return false;
    }
    *out_metadata = (h1_gateway_event_metadata_t){
        .boot_id = source->boot_id,
        .configuration_epoch = source->configuration_epoch,
        .stream_sequence = source->next_stream_sequence,
        .device_time_us = software_receive_time_us,
        .timestamp_provenance = H1_GATEWAY_TIMESTAMP_SOFTWARE_RECEIVE,
    };
    return true;
}

void h1_gateway_metadata_source_commit(h1_gateway_metadata_source_t *source) {
    if (source != NULL) {
        ++source->next_stream_sequence;
    }
}

#ifndef CANSIM_H1_GATEWAY_EVIDENCE_QUEUE_H
#define CANSIM_H1_GATEWAY_EVIDENCE_QUEUE_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#include "h1/gateway_metadata.h"

enum { H1_GATEWAY_EVIDENCE_QUEUE_CAPACITY = 4 };

typedef struct {
    h1_gateway_packet_t packets[H1_GATEWAY_EVIDENCE_QUEUE_CAPACITY];
    size_t head;
    size_t count;
    h1_gateway_metadata_source_t *metadata_source;
    uint32_t pending_dropped_observations;
    bool pending_loss_unknown;
} h1_gateway_evidence_queue_t;

typedef enum {
    H1_GATEWAY_EVIDENCE_RETAINED = 0,
    H1_GATEWAY_EVIDENCE_DROPPED_QUEUE_FULL,
    H1_GATEWAY_EVIDENCE_REJECTED_FRAME,
} h1_gateway_evidence_result_t;

void h1_gateway_evidence_queue_init(
    h1_gateway_evidence_queue_t *queue,
    h1_gateway_metadata_source_t *metadata_source
);

/*
 * Assigns a stream sequence only when the observation is admitted. Any queued
 * loss is inserted before a later retained observation; no packet is a CAN TX.
 */
h1_gateway_evidence_result_t h1_gateway_evidence_queue_push_observation(
    h1_gateway_evidence_queue_t *queue,
    const h1_can_frame_t *frame,
    uint64_t software_receive_time_us
);

/* Marks an unknown prior-session gap; its packet receives queue-owned sequence. */
void h1_gateway_evidence_queue_note_unknown_loss(h1_gateway_evidence_queue_t *queue);

bool h1_gateway_evidence_queue_pop(
    h1_gateway_evidence_queue_t *queue,
    h1_gateway_packet_t *out_packet
);

/* Reads the oldest assigned-sequence packet without consuming it. */
bool h1_gateway_evidence_queue_peek(
    const h1_gateway_evidence_queue_t *queue,
    h1_gateway_packet_t *out_packet
);

#endif

#include "h1/gateway_evidence_queue.h"

#include <limits.h>

static void h1_push_packet(h1_gateway_evidence_queue_t *queue, const h1_gateway_packet_t *packet) {
    const size_t tail = (queue->head + queue->count) % H1_GATEWAY_EVIDENCE_QUEUE_CAPACITY;
    queue->packets[tail] = *packet;
    ++queue->count;
    h1_gateway_metadata_source_commit(queue->metadata_source);
}

static void h1_note_drop(h1_gateway_evidence_queue_t *queue) {
    if (queue->pending_dropped_observations == UINT32_MAX) {
        queue->pending_loss_unknown = true;
    } else {
        ++queue->pending_dropped_observations;
    }
}

void h1_gateway_evidence_queue_init(
    h1_gateway_evidence_queue_t *queue,
    h1_gateway_metadata_source_t *metadata_source
) {
    if (queue == NULL) {
        return;
    }
    queue->head = 0U;
    queue->count = 0U;
    queue->metadata_source = metadata_source;
    queue->pending_dropped_observations = 0U;
    queue->pending_loss_unknown = false;
}

h1_gateway_evidence_result_t h1_gateway_evidence_queue_push_observation(
    h1_gateway_evidence_queue_t *queue,
    const h1_can_frame_t *frame,
    uint64_t software_receive_time_us
) {
    h1_gateway_packet_t packet;
    h1_gateway_event_metadata_t metadata;
    if (queue == NULL || queue->metadata_source == NULL) {
        return H1_GATEWAY_EVIDENCE_REJECTED_FRAME;
    }
    if (queue->count == H1_GATEWAY_EVIDENCE_QUEUE_CAPACITY) {
        h1_note_drop(queue);
        return H1_GATEWAY_EVIDENCE_DROPPED_QUEUE_FULL;
    }
    if ((queue->pending_loss_unknown || queue->pending_dropped_observations != 0U) &&
        H1_GATEWAY_EVIDENCE_QUEUE_CAPACITY - queue->count < 2U) {
        h1_note_drop(queue);
        return H1_GATEWAY_EVIDENCE_DROPPED_QUEUE_FULL;
    }
    if (queue->pending_loss_unknown || queue->pending_dropped_observations != 0U) {
        if (!h1_gateway_metadata_source_prepare(
                queue->metadata_source, software_receive_time_us, &metadata
            )) {
            return H1_GATEWAY_EVIDENCE_REJECTED_FRAME;
        }
        if (h1_gateway_payload_build_loss(
                &metadata,
                !queue->pending_loss_unknown,
                queue->pending_dropped_observations,
                &packet
            ) != H1_GATEWAY_PAYLOAD_OK) {
            return H1_GATEWAY_EVIDENCE_REJECTED_FRAME;
        }
        h1_push_packet(queue, &packet);
        queue->pending_dropped_observations = 0U;
        queue->pending_loss_unknown = false;
    }
    if (!h1_gateway_metadata_source_prepare(
            queue->metadata_source, software_receive_time_us, &metadata
        )) {
        return H1_GATEWAY_EVIDENCE_REJECTED_FRAME;
    }
    if (h1_gateway_payload_build_observed_classic(
            &metadata,
            H1_GATEWAY_CAPTURE_BUS,
            frame,
            &packet
        ) != H1_GATEWAY_PAYLOAD_OK) {
        return H1_GATEWAY_EVIDENCE_REJECTED_FRAME;
    }
    h1_push_packet(queue, &packet);
    return H1_GATEWAY_EVIDENCE_RETAINED;
}

void h1_gateway_evidence_queue_note_unknown_loss(h1_gateway_evidence_queue_t *queue) {
    if (queue == NULL) {
        return;
    }
    queue->pending_dropped_observations = 0U;
    queue->pending_loss_unknown = true;
}

bool h1_gateway_evidence_queue_pop(
    h1_gateway_evidence_queue_t *queue,
    h1_gateway_packet_t *out_packet
) {
    if (queue == NULL || out_packet == NULL || queue->count == 0U) {
        return false;
    }
    *out_packet = queue->packets[queue->head];
    queue->head = (queue->head + 1U) % H1_GATEWAY_EVIDENCE_QUEUE_CAPACITY;
    --queue->count;
    return true;
}

bool h1_gateway_evidence_queue_peek(
    const h1_gateway_evidence_queue_t *queue,
    h1_gateway_packet_t *out_packet
) {
    if (queue == NULL || out_packet == NULL || queue->count == 0U) {
        return false;
    }
    *out_packet = queue->packets[queue->head];
    return true;
}

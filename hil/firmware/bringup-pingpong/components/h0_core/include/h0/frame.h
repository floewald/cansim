#ifndef CANSIM_H0_FRAME_H
#define CANSIM_H0_FRAME_H

#include <stdbool.h>
#include <stdint.h>

enum {
    H0_CLASSIC_CAN_MAX_DATA_LENGTH = 8,
};

/**
 * Small, portable Classic-CAN frame value used only by the H0 bench tracer.
 * It is deliberately not Cansim's Rust CAN domain model or a future gateway
 * packet format.
 */
typedef struct {
    uint32_t identifier;
    bool is_extended;
    bool is_remote;
    uint8_t dlc;
    uint8_t data[H0_CLASSIC_CAN_MAX_DATA_LENGTH];
} h0_can_frame_t;

#endif

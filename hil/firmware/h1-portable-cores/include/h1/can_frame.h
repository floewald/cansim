#ifndef CANSIM_H1_CAN_FRAME_H
#define CANSIM_H1_CAN_FRAME_H

#include <stdbool.h>
#include <stdint.h>

/* A small Classic-CAN value owned by the portable H1 cores, not a TWAI type. */
typedef struct {
    uint32_t identifier;
    bool is_extended;
    bool is_remote;
    uint8_t dlc;
    uint8_t data[8];
} h1_can_frame_t;

#endif

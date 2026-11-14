#ifndef CANSIM_C5_FD_H
#define CANSIM_C5_FD_H
#include <stdbool.h>
#include <stdint.h>

/* Synthetic bench protocol v1. IDs identify messages on the selected bus. */
#define C5_FD_REQUEST_ID 0x510u
#define C5_FD_REPLY_ID   0x511u
#define C5_FD_LENGTH     12u

typedef struct {
    uint32_t id;
    uint8_t length;
    bool extended, remote, fd, brs;
    uint8_t data[64];
} c5_fd_frame_t;

typedef enum { C5_INACTIVE, C5_LISTEN_ONLY, C5_EXCHANGE } c5_fd_mode_t;
typedef struct {
    c5_fd_mode_t mode;
    uint32_t sequence;
    uint16_t value;
    bool issued, pending;
} c5_fd_gateway_t;
typedef struct {
    c5_fd_mode_t mode;
    bool replied;
} c5_fd_ecu_t;

/* One synthetic exchange per initialized instance. No wire or timer ownership.
 * Sequence is nonzero. Rejecting input must not change state or output. */
bool c5_fd_gateway_request(c5_fd_gateway_t *gateway, uint32_t sequence,
                           uint16_t value, c5_fd_frame_t *request);
bool c5_fd_ecu_reply(c5_fd_ecu_t *ecu, const c5_fd_frame_t *request,
                     c5_fd_frame_t *reply);
bool c5_fd_gateway_accept(c5_fd_gateway_t *gateway, const c5_fd_frame_t *reply);
#endif

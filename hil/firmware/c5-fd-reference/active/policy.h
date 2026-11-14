#ifndef C5_FD_ACTIVE_POLICY_H
#define C5_FD_ACTIVE_POLICY_H
#include "c5_fd.h"
#include <stdint.h>

typedef enum { ACTIVE_GATEWAY = 1, ACTIVE_ECU = 2 } active_role_t;
typedef struct {
    bool used, revoked;
    active_role_t role;
    uint64_t start_ms, deadline_ms;
    uint32_t sequence;
    uint16_t value;
    c5_fd_gateway_t gateway;
    c5_fd_ecu_t ecu;
} active_session_t;

/* Zero-initialize once per boot. No function in this file touches hardware. */
bool active_arm(active_session_t *, active_role_t, uint32_t, uint16_t, uint64_t, uint64_t);
void active_revoke(active_session_t *);
bool active_request(active_session_t *, uint64_t, c5_fd_frame_t *);
bool active_reply(active_session_t *, uint64_t, const c5_fd_frame_t *, c5_fd_frame_t *);
bool active_accept(active_session_t *, uint64_t, const c5_fd_frame_t *);
#endif

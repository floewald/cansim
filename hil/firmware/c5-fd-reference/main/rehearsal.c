#include "reference.h"

#include <string.h>
#include "c5_fd.h"

/* A known peer vector exercises only the selected role. Both frames live in
 * RAM. Neither the fixture nor the result enters the monitor path. */
static const c5_fd_frame_t expected_request = {
    .id = C5_FD_REQUEST_ID, .fd = true, .brs = true, .length = C5_FD_LENGTH,
    .data = {1, 1, 0x40, 0x30, 0x20, 0x10, 0x34, 0x12},
};
static const c5_fd_frame_t expected_reply = {
    .id = C5_FD_REPLY_ID, .fd = true, .brs = true, .length = C5_FD_LENGTH,
    .data = {1, 2, 0x40, 0x30, 0x20, 0x10, 0x34, 0x12},
};

static bool matches_vector(const c5_fd_frame_t *actual, const c5_fd_frame_t *vector)
{
    return actual->id == vector->id && actual->length == vector->length &&
           !actual->extended && !actual->remote && actual->fd && actual->brs &&
           memcmp(actual->data, vector->data, vector->length) == 0;
}

bool c5_reference_rehearse(void)
{
    c5_fd_frame_t generated = {0};
#if C5_REFERENCE_GATEWAY
    c5_fd_gateway_t gateway = {.mode = C5_EXCHANGE};
    return c5_fd_gateway_request(&gateway, 0x10203040, 0x1234, &generated) &&
           matches_vector(&generated, &expected_request) &&
           c5_fd_gateway_accept(&gateway, &expected_reply);
#else
    c5_fd_ecu_t ecu = {.mode = C5_EXCHANGE};
    return c5_fd_ecu_reply(&ecu, &expected_request, &generated) &&
           matches_vector(&generated, &expected_reply);
#endif
}

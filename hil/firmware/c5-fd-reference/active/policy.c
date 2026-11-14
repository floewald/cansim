#include "policy.h"
#include <stddef.h>

bool active_arm(active_session_t *s, active_role_t role, uint32_t sequence, uint16_t value,
                uint64_t start, uint64_t deadline)
{
    if (!s || s->used || s->revoked || (role != ACTIVE_GATEWAY && role != ACTIVE_ECU) ||
        !sequence || deadline <= start || deadline - start > 5000) return false;
    s->used = true;
    s->role = role;
    s->sequence = sequence;
    s->value = value;
    s->start_ms = start;
    s->deadline_ms = deadline;
    s->gateway.mode = C5_EXCHANGE;
    s->ecu.mode = C5_EXCHANGE;
    return true;
}

void active_revoke(active_session_t *s)
{
    if (s) s->revoked = true;
}

static bool live(active_session_t *s, active_role_t role, uint64_t now)
{
    if (!s || !s->used || s->revoked || s->role != role) return false;
    if (now < s->start_ms || now >= s->deadline_ms) {
        s->revoked = true;
        return false;
    }
    return true;
}

bool active_request(active_session_t *s, uint64_t now, c5_fd_frame_t *frame)
{
    return live(s, ACTIVE_GATEWAY, now) &&
           c5_fd_gateway_request(&s->gateway, s->sequence, s->value, frame);
}

bool active_reply(active_session_t *s, uint64_t now, const c5_fd_frame_t *in, c5_fd_frame_t *out)
{
    if (!live(s, ACTIVE_ECU, now) || !in || !out) return false;
    /* Scope the reply to the declared exact request, including reserved bytes. */
    c5_fd_gateway_t expected_gateway = {.mode = C5_EXCHANGE};
    c5_fd_frame_t expected;
    if (!c5_fd_gateway_request(&expected_gateway, s->sequence, s->value, &expected) ||
        in->id != expected.id || in->length != expected.length || in->extended || in->remote ||
        !in->fd || !in->brs) return false;
    for (unsigned i = 0; i < C5_FD_LENGTH; ++i) if (in->data[i] != expected.data[i]) return false;
    return c5_fd_ecu_reply(&s->ecu, in, out);
}

bool active_accept(active_session_t *s, uint64_t now, const c5_fd_frame_t *frame)
{
    return live(s, ACTIVE_GATEWAY, now) && c5_fd_gateway_accept(&s->gateway, frame);
}

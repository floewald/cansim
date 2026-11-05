#include <assert.h>
#include "policy.h"

int main(void) {
    active_session_t s = {0};
    c5_fd_frame_t request, output;
    assert(!active_request(&s, 1, &output));
    assert(!active_arm(&s, ACTIVE_GATEWAY, 0, 7, 100, 200));
    assert(!active_arm(&s, ACTIVE_GATEWAY, 1, 7, 100, 5101));
    assert(active_arm(&s, ACTIVE_GATEWAY, 1, 7, 100, 200));
    assert(!active_arm(&s, ACTIVE_GATEWAY, 2, 7, 100, 200));
    assert(active_request(&s, 101, &request));
    assert(!active_request(&s, 102, &output));
    active_session_t e = {0};
    assert(active_arm(&e, ACTIVE_ECU, 1, 7, 100, 200));
    c5_fd_frame_t bad = request;
    bad.brs = false;
    assert(!active_reply(&e, 101, &bad, &output));
    bad = request;
    bad.data[6]++;
    assert(!active_reply(&e, 101, &bad, &output));
    assert(active_reply(&e, 102, &request, &output));
    assert(!active_reply(&e, 103, &request, &output));
    assert(active_accept(&s, 104, &output));
    assert(!active_accept(&s, 105, &output));
    active_session_t expired = {0};
    assert(active_arm(&expired, ACTIVE_GATEWAY, 4, 9, 100, 200));
    assert(!active_request(&expired, 200, &output));
    assert(!active_request(&expired, 150, &output));
    active_session_t clock_reversal = {0};
    assert(active_arm(&clock_reversal, ACTIVE_ECU, 4, 9, 100, 200));
    assert(!active_reply(&clock_reversal, 99, &request, &output));
    assert(!active_reply(&clock_reversal, 101, &request, &output));
    active_session_t cancelled = {0};
    assert(active_arm(&cancelled, ACTIVE_GATEWAY, 4, 9, 100, 200));
    active_revoke(&cancelled);
    assert(!active_request(&cancelled, 101, &output));
    return 0;
}

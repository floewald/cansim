/* In-process delivery between the same two role implementations used on C5.
 * An emitted frame here has no wire timestamp, CAN ACK or hardware receipt. */
#include "c5_fd.h"
#include <stdbool.h>
#include <stdio.h>
#include <string.h>

static bool parse_mode(const char *name, c5_fd_mode_t *mode) {
    if (strcmp(name, "inactive") == 0) *mode = C5_INACTIVE;
    else if (strcmp(name, "listen") == 0) *mode = C5_LISTEN_ONLY;
    else if (strcmp(name, "exchange") == 0) *mode = C5_EXCHANGE;
    else return false;
    return true;
}

static bool parse_value(const char *text, uint16_t *value) {
    uint32_t n = 0;
    if (*text == '\0') return false;
    for (; *text; text++) {
        if (*text < '0' || *text > '9') return false;
        n = n * 10u + (unsigned)(*text - '0');
        if (n > UINT16_MAX) return false;
    }
    *value = (uint16_t)n;
    return true;
}

static void print_frame(const c5_fd_frame_t *frame) {
    printf("{\"id\":%lu,\"length\":%u,\"fd\":%s,\"brs\":%s,\"data_hex\":\"",
           (unsigned long)frame->id, (unsigned)frame->length,
           frame->fd ? "true" : "false", frame->brs ? "true" : "false");
    for (size_t i = 0; i < frame->length; i++) printf("%02x", (unsigned)frame->data[i]);
    printf("\"}");
}

int main(int argc, char **argv) {
    c5_fd_gateway_t gateway = {0};
    c5_fd_ecu_t ecu = {0};
    uint16_t value;
    if (argc != 4 || !parse_mode(argv[1], &gateway.mode) ||
        (strcmp(argv[2], "absent") != 0 && !parse_mode(argv[2], &ecu.mode)) ||
        !parse_value(argv[3], &value)) {
        fputs("Usage: rehearse.sh inactive|listen|exchange inactive|listen|exchange|absent VALUE(0..65535)\n", stderr);
        return 2;
    }

    c5_fd_frame_t request, reply;
    const char *result = "no_request";
    printf("{\"source\":\"software\",\"gateway_mode\":\"%s\",\"ecu_mode\":\"%s\",\"frames\":[", argv[1], argv[2]);
    if (c5_fd_gateway_request(&gateway, 1, value, &request)) {
        print_frame(&request);
        result = "no_reply";
        if (strcmp(argv[2], "absent") != 0 && c5_fd_ecu_reply(&ecu, &request, &reply)) {
            putchar(',');
            print_frame(&reply);
            result = c5_fd_gateway_accept(&gateway, &reply) ? "reply_matched" : "reply_rejected";
        }
    }
    printf("],\"exchange\":\"%s\"}\n", result);
    return 0;
}

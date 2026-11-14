#include "lin.h"
uint8_t lin_pid(uint8_t id) {
    id &= 0x3f;
    unsigned p0 = ((id >> 0) ^ (id >> 1) ^ (id >> 2) ^ (id >> 4)) & 1;
    unsigned p1 = 1 ^ (((id >> 1) ^ (id >> 3) ^ (id >> 4) ^ (id >> 5)) & 1);
    return (uint8_t)(id | (p0 << 6) | (p1 << 7));
}
uint8_t lin_checksum(uint8_t pid, const uint8_t *data, size_t length) {
    unsigned sum = pid;
    for (size_t i = 0; i < length; ++i) {
        sum += data[i];
        if (sum >= 256) sum -= 255;
    }
    return (uint8_t)~sum;
}
lin_result lin_validate(uint8_t pid, const uint8_t *response, size_t length) {
    if (lin_pid(pid & 0x3f) != pid) return LIN_BAD_PARITY;
    if (pid != 0x50) return LIN_OTHER_ID;
    if (length == 0) return LIN_MISSING_RESPONSE;
    if (length != 5 || response == NULL) return LIN_INCOMPLETE_RESPONSE;
    return lin_checksum(pid, response, 4) == response[4] ? LIN_OK : LIN_BAD_CHECKSUM;
}

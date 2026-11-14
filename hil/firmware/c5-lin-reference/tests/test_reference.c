#include "../core/lin.h"
#include <assert.h>
#include <stdio.h>
int main(void) {
    const uint8_t data[] = {0x4a,0x55,0x93,0xe5};
    uint8_t response[] = {0x4a,0x55,0x93,0xe5,0x96};
    assert(lin_pid(0x10) == 0x50);
    assert(lin_checksum(0x50, data, 4) == 0x96);
    assert(lin_validate(0x50, response, 5) == LIN_OK);
    response[4] ^= 1;
    assert(lin_validate(0x50, response, 5) == LIN_BAD_CHECKSUM);
    response[4] ^= 1;
    assert(lin_validate(0x10, response, 5) == LIN_BAD_PARITY);
    assert(lin_validate(0x50, NULL, 0) == LIN_MISSING_RESPONSE);
    assert(lin_validate(0x50, response, 4) == LIN_INCOMPLETE_RESPONSE);
    assert(lin_validate(0x51, response, 5) == LIN_BAD_PARITY);
    assert(lin_validate(0x11, response, 5) == LIN_OTHER_ID);
    assert(lin_validate(0x50, NULL, 5) == LIN_INCOMPLETE_RESPONSE);
    printf("%02x %02x %02x %02x %02x %02x\n", lin_pid(0x10), data[0], data[1], data[2], data[3], lin_checksum(lin_pid(0x10), data, 4));
}

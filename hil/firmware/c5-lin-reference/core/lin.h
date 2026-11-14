#ifndef C5_LIN_REFERENCE_H
#define C5_LIN_REFERENCE_H
#include <stddef.h>
#include <stdint.h>

typedef enum { LIN_OK, LIN_BAD_PARITY, LIN_OTHER_ID, LIN_MISSING_RESPONSE,
               LIN_INCOMPLETE_RESPONSE, LIN_BAD_CHECKSUM } lin_result;
/* This bounded fixture uses a 4-byte unconditional response, not general LIN. */
uint8_t lin_pid(uint8_t id);
uint8_t lin_checksum(uint8_t pid, const uint8_t *data, size_t length);
lin_result lin_validate(uint8_t pid, const uint8_t *response, size_t length);
#endif

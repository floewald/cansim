#ifndef BENCH_PROTOCOL_H
#define BENCH_PROTOCOL_H
#include <stdbool.h>
#include <stdint.h>
typedef enum { BENCH_ID, BENCH_STATUS, BENCH_PREP, BENCH_GO, BENCH_CLOSE } bench_kind_t;
typedef struct { bench_kind_t kind; uint32_t sequence; uint16_t value; } bench_command_t;
/* Caller passes one NUL-terminated line, without CR/LF. No partial commands. */
bool bench_parse(const char *, uint32_t boot, bench_command_t *);
#endif

#include "protocol.h"
#include <string.h>
static bool number(const char **p, uint32_t *out) {
    uint32_t n = 0;
    if (**p < '0' || **p > '9') return false;
    while (**p >= '0' && **p <= '9') {
        unsigned d = (unsigned)(*(*p)++ - '0');
        if (n > (UINT32_MAX - d) / 10) return false;
        n = n * 10 + d;
    }
    *out = n;
    return true;
}
bool bench_parse(const char *line, uint32_t boot, bench_command_t *out) {
    bench_command_t c = {0};
    if (!strcmp(line, "ID")) c.kind = BENCH_ID;
    else if (!strcmp(line, "STATUS")) c.kind = BENCH_STATUS;
    else {
        const char *p;
        if (!strncmp(line,"PREP ",5)) { c.kind=BENCH_PREP; p=line+5; }
        else if (!strncmp(line,"GO ",3)) { c.kind=BENCH_GO; p=line+3; }
        else if (!strncmp(line,"CLOSE ",6)) { c.kind=BENCH_CLOSE; p=line+6; }
        else return false;
        uint32_t b, value;
        if (!number(&p,&b) || b != boot) return false;
        if (c.kind != BENCH_CLOSE) {
            if (*p++ != ' ' || !number(&p,&c.sequence) || !c.sequence) return false;
        }
        if (c.kind == BENCH_PREP) {
            if (*p++ != ' ' || !number(&p,&value) || value > UINT16_MAX) return false;
            c.value = (uint16_t)value;
        }
        if (*p) return false;
    }
    *out=c;
    return true;
}

#include "protocol.h"
#include <assert.h>
#include <string.h>
int main(void) {
    bench_command_t c;
    assert(bench_parse("ID", 42, &c) && c.kind == BENCH_ID);
    assert(bench_parse("STATUS", 42, &c) && c.kind == BENCH_STATUS);
    assert(bench_parse("PREP 42 123 677", 42, &c) && c.sequence == 123 && c.value == 677);
    assert(bench_parse("GO 42 123", 42, &c) && c.kind == BENCH_GO);
    assert(bench_parse("CLOSE 42", 42, &c) && c.kind == BENCH_CLOSE);
    const char *bad[] = {"", "PREP 43 123 677", "PREP 42 0 677", "PREP 42 1 65536", "PREP 42 4294967296 1", "PREP -42 1 1", "PREP 42 1 1 junk", "GO 42 123 junk", "GO 42 0", "CLOSE 41", "STATUS junk", "PREP 42 1", "PREP 42 1 1\nGO 42 1"};
    for (unsigned i=0; i<sizeof(bad)/sizeof(*bad); ++i) assert(!bench_parse(bad[i],42,&c));
    return 0;
}

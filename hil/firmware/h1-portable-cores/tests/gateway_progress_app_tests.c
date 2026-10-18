/* Actual app_main composition, no scheduler/hardware. Only external calls are
 * faked; escape its infinite loop after observing the second real delay call. */
#include "h1_gateway_guarded_v2_espidf.h"
#include "h1_gateway_progress.h"
#include "freertos/task.h"
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>
#define CHECK(c) do { if (!(c)) { fprintf(stderr, "line %d: %s\n", __LINE__, #c); exit(1); } } while (0)
void app_main(void);
static jmp_buf finished;
static unsigned last, delays, starts, steps, exits;
static bool startup_ok;
static esp_err_t observer_result;
esp_err_t h1_gateway_progress_start(void) { return observer_result; }
void h1_gateway_progress_emit(unsigned code) {
    if (code == H1_PROGRESS_DELAY_EXIT) {
        CHECK(last == H1_PROGRESS_DELAY_ENTER); ++exits;
    }
    last = code;
}
bool h1_gateway_guarded_v2_start_diagnosed(h1_v2_guarded_runtime_t *r, int tx, int rx,
                                         h1_gateway_diagnostics_t *d) {
    (void)r; CHECK(tx == 21 && rx == 22 && d == NULL);
    CHECK(last == H1_PROGRESS_START_ENTER); ++starts; return startup_ok;
}
void h1_gateway_guarded_v2_step_diagnosed(h1_v2_guarded_runtime_t *r, h1_gateway_diagnostics_t *d) {
    (void)r; CHECK(d == NULL); CHECK(last == H1_PROGRESS_START_EXIT || last == H1_PROGRESS_DELAY_EXIT);
    ++steps;
}
void vTaskDelay(TickType_t ticks) {
    CHECK(ticks == pdMS_TO_TICKS(1) && last == H1_PROGRESS_DELAY_ENTER);
    /* No DELAY_EXIT may appear until this actual SDK boundary returns. */
    CHECK(exits == delays);
    if (++delays == 2U) longjmp(finished, 1);
}
int main(void) {
    startup_ok = false; observer_result = ESP_OK; app_main();
    CHECK(starts == 1U && steps == 0U && delays == 0U && last == H1_PROGRESS_START_FAILED);
    /* A broken observer cannot suppress normal startup or inject Source fail. */
    startup_ok = true; observer_result = 0x1234;
    if (setjmp(finished) == 0) { app_main(); CHECK(false); }
    CHECK(starts == 2U && steps == 2U && delays == 2U && exits == 1U);
    CHECK(last == H1_PROGRESS_DELAY_ENTER);
    puts("PASS: actual app startup and scheduler entry/return markers, observer-independent startup");
    return 0;
}

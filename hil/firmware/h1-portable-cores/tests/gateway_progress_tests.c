/* Actual GPIO producer; only SDK GPIO and requested delays are scripted.
 * This checks the code/pulse consumer agreement, not electrical timing. */
#include "h1_gateway_progress.h"
#include "driver/gpio.h"
#include <stdio.h>
#include <stdlib.h>
#define CHECK(c) do { if (!(c)) { fprintf(stderr, "line %d: %s\n", __LINE__, #c); exit(1); } } while (0)
static unsigned levels[128], waits[128], count, delay_count, fail_at;
static esp_err_t config_result;
esp_err_t gpio_config(const gpio_config_t *c) {
    CHECK(c->pin_bit_mask == (UINT64_C(1) << 25) && c->mode == GPIO_MODE_OUTPUT);
    CHECK(c->pull_up_en == 0 && c->pull_down_en == 0 && c->intr_type == 0);
    return config_result;
}
esp_err_t gpio_set_level(int pin, uint32_t value) {
    CHECK(pin == 25 && count < 128U && value <= 1U);
    levels[count++] = value;
    return fail_at == count ? 0x1234 : ESP_OK;
}
void esp_rom_delay_us(uint32_t us) { CHECK(delay_count < 128U); waits[delay_count++] = us; }
static void clear(void) { count = delay_count = fail_at = 0U; }
static unsigned decode(unsigned n) {
    if (n != 24U || waits[0] != 36U || waits[1] != 36U ||
        waits[22] != 18U || waits[23] != 36U) return 0U;
    unsigned value = 0U, inverse = 0U;
    for (unsigned i = 0; i < 10U; ++i) {
        if (levels[2U + 2U*i] != 1U || levels[3U + 2U*i] != 0U ||
            waits[3U + 2U*i] != 6U) return 0U;
        unsigned high = waits[2U + 2U*i];
        if (high != 6U && high != 18U) return 0U;
        if (high == 18U) {
            if (i < 5U) value |= 1U << i;
            else inverse |= 1U << (i-5U);
        }
    }
    return (value ^ inverse) == 31U ? value : 0U;
}
int main(void) {
    config_result = 0x1234;
    CHECK(h1_gateway_progress_start() == 0x1234);
    clear(); h1_gateway_progress_emit(H1_PROGRESS_BOOT); CHECK(count == 0U);
    config_result = ESP_OK;
    CHECK(h1_gateway_progress_start() == ESP_OK);
    for (unsigned code = 1U; code <= 31U; ++code) {
        clear(); h1_gateway_progress_emit(code);
        CHECK(count == 24U && delay_count == count && decode(count) == code);
        CHECK(levels[0] == 1U && levels[1] == 0U && levels[22] == 1U && levels[23] == 0U);
        unsigned us = 0; for (unsigned i = 0; i < count; ++i) us += waits[i];
        CHECK(us == 306U);
        /* A partial frame or corrupted complemented bit is not a checkpoint. */
        CHECK(decode(count-1U) == 0U);
        waits[12] = waits[12] == 6U ? 18U : 6U;
        CHECK(decode(count) == 0U);
    }
    clear(); h1_gateway_progress_emit(0U); h1_gateway_progress_emit(32U); CHECK(count == 0U);
    clear(); fail_at = 5U; h1_gateway_progress_emit(H1_PROGRESS_BOOT);
    CHECK(count == 5U && delay_count == 4U && h1_gateway_progress_error == 0x1234);
    clear(); h1_gateway_progress_emit(H1_PROGRESS_BOOT); CHECK(count == 0U);
    /* Even the initial idle-level failure must leave this observer disabled. */
    clear(); fail_at = 1U; CHECK(h1_gateway_progress_start() == 0x1234);
    clear(); h1_gateway_progress_emit(H1_PROGRESS_BOOT); CHECK(count == 0U);
    puts("PASS: compact GPIO25 progress framing, invalid/partial refusal and no retry");
    return 0;
}

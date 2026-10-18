/* Actual GPIO marker producer, SDK calls/time only faked. */
#include "h1_gateway_marker.h"
#include "driver/gpio.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define CHECK(c) do { if (!(c)) { fprintf(stderr, "line %d: %s\n", __LINE__, #c); exit(1); } } while (0)
static unsigned levels[128], waits[128], count, delay_count, fail_at;
static esp_err_t config_result;
esp_err_t gpio_config(const gpio_config_t *c) {
    CHECK(c->pin_bit_mask == (UINT64_C(1) << 25) && c->mode == GPIO_MODE_OUTPUT);
    CHECK(c->pull_up_en == 0 && c->pull_down_en == 0 && c->intr_type == 0);
    return config_result;
}
esp_err_t gpio_set_level(int pin, uint32_t value) {
    CHECK(pin == 25 && count < 128 && value <= 1U);
    levels[count++] = value;
    return fail_at == count ? 0x1234 : ESP_OK;
}
void esp_rom_delay_us(uint32_t us) { CHECK(delay_count < 128); waits[delay_count++] = us; }
static void clear(void) { count = delay_count = fail_at = 0U; memset(waits, 0, sizeof(waits)); }
static void frame(unsigned code) {
    CHECK(count == 4U + 2U * code && delay_count == count);
    CHECK(levels[0] == 1U && waits[0] == 500U && levels[1] == 0U && waits[1] == 500U);
    for (unsigned i = 0; i < code; ++i) {
        CHECK(levels[2U + 2U*i] == 1U && waits[2U + 2U*i] == 50U);
        CHECK(levels[3U + 2U*i] == 0U && waits[3U + 2U*i] == 50U);
    }
    CHECK(levels[count-2U] == 1U && waits[count-2U] == 250U);
    CHECK(levels[count-1U] == 0U && waits[count-1U] == 500U);
    unsigned total = 0; for (unsigned i = 0; i < count; ++i) total += waits[i];
    CHECK(total == 1750U + 100U * code && total <= 3350U);
}
int main(void) {
    config_result = 0x1234; CHECK(h1_gateway_marker_start() == 0x1234);
    clear(); h1_gateway_marker_emit(1U); CHECK(count == 0U);
    config_result = ESP_OK; CHECK(h1_gateway_marker_start() == ESP_OK);
    CHECK(h1_gateway_marker_error == ESP_OK);
    for (unsigned code = 1U; code <= 16U; ++code) {
        clear(); h1_gateway_marker_emit(code); frame(code);
    }
    clear(); h1_gateway_marker_emit(0U); h1_gateway_marker_emit(17U); CHECK(count == 0U);
    /* Partial marker is not retried and cannot be followed by false progress. */
    clear(); fail_at = 3U; h1_gateway_marker_emit(16U);
    CHECK(count == 3U && delay_count == 2U && h1_gateway_marker_error == 0x1234);
    clear(); h1_gateway_marker_emit(1U); CHECK(count == 0U);
    puts("PASS: GPIO25 framing, all bounded codes, invalid refusal and closed GPIO failure");
    return 0;
}

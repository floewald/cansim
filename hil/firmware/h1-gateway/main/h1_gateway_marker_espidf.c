#include "h1_gateway_marker.h"
#include "driver/gpio.h"
#include "esp_rom_sys.h"
#include <stdbool.h>
#if !defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
#error "GPIO25 marker source requires its separate expected test profile"
#endif

volatile esp_err_t h1_gateway_marker_error = ESP_FAIL;
static bool enabled;

static bool level(uint32_t high, uint32_t delay_us) {
    const esp_err_t result = gpio_set_level(GPIO_NUM_25, high);
    if (result != ESP_OK) {
        h1_gateway_marker_error = result;
        enabled = false; /* A truncated marker is not retried or completed. */
        return false;
    }
    esp_rom_delay_us(delay_us);
    return true;
}

void h1_gateway_marker_emit(unsigned code) {
    if (!enabled || code < 1U || code > 16U) return;
    /* Distinct header/trailer reject partial pulse trains. Nominal requested
     * delay <=3350us; SDK cost/preemption adds jitter. Do not disable IRQs or
     * mistake this diagnostic image for timing-equivalent normal firmware. */
    if (!level(1U, 500U) || !level(0U, 500U)) return;
    for (unsigned i = 0; i < code; ++i)
        if (!level(1U, 50U) || !level(0U, 50U)) return;
    if (!level(1U, 250U)) return;
    (void)level(0U, 500U);
}

esp_err_t h1_gateway_marker_start(void) {
    enabled = false;
    const gpio_config_t config = {
        .pin_bit_mask = UINT64_C(1) << 25,
        .mode = GPIO_MODE_OUTPUT, .pull_up_en = GPIO_PULLUP_DISABLE,
        .pull_down_en = GPIO_PULLDOWN_DISABLE, .intr_type = GPIO_INTR_DISABLE
    };
    h1_gateway_marker_error = gpio_config(&config);
    if (h1_gateway_marker_error != ESP_OK) return h1_gateway_marker_error;
    h1_gateway_marker_error = gpio_set_level(GPIO_NUM_25, 0U);
    if (h1_gateway_marker_error != ESP_OK) return h1_gateway_marker_error;
    enabled = true;
    h1_gateway_marker_emit(H1_MARKER_ENTRY);
    return h1_gateway_marker_error;
}

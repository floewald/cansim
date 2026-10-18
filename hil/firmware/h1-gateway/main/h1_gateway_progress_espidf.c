#include "h1_gateway_progress.h"
#include "driver/gpio.h"
#include "esp_rom_sys.h"
#include <stdbool.h>
#if !defined(H1_EXPECT_SESSION_V2_RUNTIME_MARKER)
#error "Runtime progress GPIO source requires its separate expected profile"
#endif
volatile esp_err_t h1_gateway_progress_error = ESP_FAIL;
static bool enabled;
static bool level(uint32_t high, uint32_t us) {
    const esp_err_t result = gpio_set_level(GPIO_NUM_25, high);
    if (result != ESP_OK) {
        h1_gateway_progress_error = result;
        enabled = false; /* Never retry a partial marker or alter gateway state. */
        return false;
    }
    esp_rom_delay_us(us);
    return true;
}
void h1_gateway_progress_emit(unsigned code) {
    if (!enabled || code == 0U || code > 31U) return;
    /* Fixed306us requested delay, independent of code. GPIO SDK overhead and
     * preemption add jitter; IRQs stay enabled. This profile is not timing-
     * equivalent to normal firmware. Complement and trailer reject bad frames. */
    if (!level(1U, 36U) || !level(0U, 36U)) return;
    for (unsigned i = 0; i < 10U; ++i) {
        const unsigned bit = ((code >> (i % 5U)) & 1U) ^ (i >= 5U ? 1U : 0U);
        if (!level(1U, bit != 0U ? 18U : 6U) || !level(0U, 6U)) return;
    }
    if (!level(1U, 18U)) return;
    (void)level(0U, 36U);
}
esp_err_t h1_gateway_progress_start(void) {
    enabled = false;
    const gpio_config_t config = {
        .pin_bit_mask = UINT64_C(1) << 25,
        .mode = GPIO_MODE_OUTPUT, .pull_up_en = GPIO_PULLUP_DISABLE,
        .pull_down_en = GPIO_PULLDOWN_DISABLE, .intr_type = GPIO_INTR_DISABLE
    };
    h1_gateway_progress_error = gpio_config(&config);
    if (h1_gateway_progress_error != ESP_OK) return h1_gateway_progress_error;
    h1_gateway_progress_error = gpio_set_level(GPIO_NUM_25, 0U);
    if (h1_gateway_progress_error == ESP_OK) enabled = true;
    return h1_gateway_progress_error;
}

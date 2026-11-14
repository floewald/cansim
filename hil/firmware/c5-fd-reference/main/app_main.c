#include "reference.h"
#include "esp_log.h"

static const char *const tag = "c5-fd";
#if C5_REFERENCE_GATEWAY
static const char *const role = "gateway";
#else
static const char *const role = "ecu";
#endif

/* Inspectable even in the default console-free image: 0 before the check,
 * 1 for a matching in-memory vector, -1 for failure. */
static volatile int rehearsal_result;

void app_main(void)
{
    rehearsal_result = c5_reference_rehearse() ? 1 : -1;
    if (rehearsal_result != 1) {
        ESP_LOGE(tag, "%s software rehearsal failed", role);
        return;
    }
    ESP_LOGI(tag, "%s software rehearsal passed", role);
#ifdef C5_REFERENCE_LISTEN_ONLY
    c5_reference_monitor_once();
#endif
}

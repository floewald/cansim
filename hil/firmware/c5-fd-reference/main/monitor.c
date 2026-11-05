#include "reference.h"

#include <inttypes.h>
#include "esp_attr.h"
#include "esp_log.h"
#include "esp_twai.h"
#include "esp_twai_onchip.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"

#if !SOC_TWAI_SUPPORT_FD
#error This monitor requires a CAN FD-capable controller
#endif

enum { capture_capacity = 16, capture_ms = 1000 };
static const char *const tag = "c5-fd-rx";

typedef enum {
    MONITOR_NOT_STARTED, MONITOR_CREATE, MONITOR_FILTER, MONITOR_REGISTER,
    MONITOR_ENABLE, MONITOR_CAPTURING, MONITOR_DISABLE, MONITOR_DELETE, MONITOR_COMPLETE,
} monitor_phase_t;

/* Retain progress and the original failure in console-free builds. COMPLETE
 * means the sample window closed successfully; consult capture for losses. */
static volatile struct {
    monitor_phase_t phase;
    esp_err_t error;
    monitor_phase_t cleanup_phase;
    esp_err_t cleanup_error;
} monitor_status;

typedef struct {
    twai_frame_header_t header;
    uint8_t data[TWAIFD_FRAME_MAX_LEN];
} sample_t;

/* The ISR is the sole producer. The task reads this RAM only after a
 * successful disable on the single-core C5. Static storage also outlives any
 * partial startup/shutdown failure for which IRQ quiescence is uncertain. */
static struct {
    sample_t records[capture_capacity];
    unsigned stored;
    uint32_t over_capacity;
    uint32_t read_errors;
    uint32_t error_callbacks;
    uint32_t bus_error_flags;
    uint32_t state_transition_mask;
} capture;

static bool IRAM_ATTR on_receive(twai_node_handle_t node,
                                 const twai_rx_done_event_data_t *event, void *context)
{
    if (capture.stored == capture_capacity) {
        if (capture.over_capacity < UINT32_MAX) {
            ++capture.over_capacity;
        }
        return false;
    }
    /* IDF already removed this frame from the FIFO before the callback.
     * Copy into an owned slot now; the driver's frame is valid only here. */
    sample_t *slot = &capture.records[capture.stored];
    twai_frame_t frame = {.buffer = slot->data, .buffer_len = sizeof(slot->data)};
    if (twai_node_receive_from_isr(node, &frame) != ESP_OK) {
        if (capture.read_errors < UINT32_MAX) {
            ++capture.read_errors;
        }
        return false;
    }
    slot->header = frame.header;
    ++capture.stored;
    return false;
}

static bool IRAM_ATTR on_error(twai_node_handle_t node,
                               const twai_error_event_data_t *event, void *context)
{
    /* The C5 HAL maps RX overrun to an error event without necessarily
     * setting a flag. An event count cannot establish how many frames fell out. */
    if (capture.error_callbacks < UINT32_MAX) {
        ++capture.error_callbacks;
    }
    capture.bus_error_flags |= event->err_flags.val;
    return false;
}

static bool IRAM_ATTR on_state_change(twai_node_handle_t node,
                                      const twai_state_change_event_data_t *event, void *context)
{
    capture.state_transition_mask |= 1u << event->new_sta;
    return false;
}

static void print_sample(unsigned index, const sample_t *sample)
{
    const twai_frame_header_t *h = &sample->header;
    unsigned length = h->rtr ? 0 : twaifd_dlc2len(h->dlc);
    if (!h->fdf && length > TWAI_FRAME_MAX_LEN) {
        length = TWAI_FRAME_MAX_LEN;
    }
    const char digits[] = "0123456789abcdef";
    char hex[2 * TWAIFD_FRAME_MAX_LEN + 1];
    for (unsigned i = 0; i < length; ++i) {
        hex[2 * i] = digits[sample->data[i] >> 4];
        hex[2 * i + 1] = digits[sample->data[i] & 15];
    }
    hex[2 * length] = 0;
    ESP_LOGI(tag, "rx=%u node_us=%" PRIu64 " id=0x%" PRIx32
             " ide=%u rtr=%u fd=%u brs=%u esi=%u dlc=%u length=%u data=%s",
             index, h->timestamp, h->id, (unsigned)h->ide, (unsigned)h->rtr,
             (unsigned)h->fdf, (unsigned)h->brs, (unsigned)h->esi, (unsigned)h->dlc,
             length, hex);
}

static bool succeeded(const char *operation, esp_err_t result)
{
    if (result != ESP_OK) {
        ESP_LOGE(tag, "%s failed: %s", operation, esp_err_to_name(result));
    }
    return result == ESP_OK;
}

static bool finish_operation(const char *operation, esp_err_t result)
{
    monitor_status.error = result;
    return succeeded(operation, result);
}

static void delete_after_failure(twai_node_handle_t node)
{
    monitor_status.cleanup_phase = MONITOR_DELETE;
    monitor_status.cleanup_error = twai_node_delete(node);
    succeeded("cleanup delete", monitor_status.cleanup_error);
}

void c5_reference_monitor_once(void)
{
    const twai_onchip_node_config_t config = {
        /* On v5.5.5 listen-only accepts tx=-1. The controller cannot ACK,
         * and the GPIO matrix never routes a TWAI output to the board. */
        .io_cfg = {.rx = C5_REFERENCE_RX_GPIO, .tx = -1, .quanta_clk_out = -1,
                   .bus_off_indicator = -1},
        .bit_timing.bitrate = C5_REFERENCE_NOMINAL_BITRATE,
        .data_timing.bitrate = C5_REFERENCE_DATA_BITRATE,
        .timestamp_resolution_hz = 1000000,
        .flags.enable_listen_only = true,
        .tx_queue_depth = 1, /* v5.5.5 allocates a FreeRTOS queue even for listeners. */
        .fail_retry_cnt = 0,
    };
    twai_node_handle_t node;
    monitor_status.phase = MONITOR_CREATE;
    if (!finish_operation("create listener", twai_new_node_onchip(&config, &node))) {
        return;
    }
    const twai_mask_filter_config_t accept_all = {.id = 0, .mask = 0};
    const twai_event_callbacks_t callbacks = {
        .on_rx_done = on_receive, .on_error = on_error, .on_state_change = on_state_change,
    };
    monitor_status.phase = MONITOR_FILTER;
    if (!finish_operation("configure filter", twai_node_config_mask_filter(node, 0, &accept_all))) {
        delete_after_failure(node);
        return;
    }
    monitor_status.phase = MONITOR_REGISTER;
    if (!finish_operation("register callbacks", twai_node_register_event_callbacks(node, &callbacks, NULL))) {
        delete_after_failure(node);
        return;
    }
    /* In v5.5.5 the C5 HAL waits for a controller state-change interrupt flag
     * without a deadline. The timed sample window starts after enable returns. */
    monitor_status.phase = MONITOR_ENABLE;
    if (!finish_operation("enable listener", twai_node_enable(node))) {
        monitor_status.cleanup_phase = MONITOR_DISABLE;
        monitor_status.cleanup_error = twai_node_disable(node);
        if (succeeded("disable after failed enable", monitor_status.cleanup_error)) {
            delete_after_failure(node);
        }
        return;
    }
    monitor_status.phase = MONITOR_CAPTURING;
    vTaskDelay(pdMS_TO_TICKS(capture_ms));
    monitor_status.phase = MONITOR_DISABLE;
    if (!finish_operation("disable listener", twai_node_disable(node))) {
        ESP_LOGE(tag, "capture stop unconfirmed");
        return;
    }
    monitor_status.phase = MONITOR_DELETE;
    if (!finish_operation("delete listener", twai_node_delete(node))) {
        return;
    }
    monitor_status.phase = MONITOR_COMPLETE;
    ESP_LOGI(tag, "stored=%u over_capacity=%" PRIu32 " read_errors=%" PRIu32
             " error_callbacks=%" PRIu32 " bus_error_flags=0x%" PRIx32
             " state_transition_mask=0x%" PRIx32 " hardware_loss=unknown",
             capture.stored, capture.over_capacity, capture.read_errors, capture.error_callbacks,
             capture.bus_error_flags, capture.state_transition_mask);
    for (unsigned i = 0; i < capture.stored; ++i) {
        print_sample(i, &capture.records[i]);
    }
}

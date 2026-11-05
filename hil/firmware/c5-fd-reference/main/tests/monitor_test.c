/* Include the real firmware to inspect its static debugger-visible evidence
 * after each fresh, deterministic process. No simulator or board is required. */
#include <assert.h>
#include <string.h>
#include "../monitor.c"

static const char *scenario;
static const twai_event_callbacks_t *callbacks;
static unsigned reads, disables, deletions;

static bool is(const char *name)
{
    return strcmp(name, scenario) == 0;
}

const char *esp_err_to_name(esp_err_t error)
{
    return "injected";
}

esp_err_t twai_new_node_onchip(const twai_onchip_node_config_t *config, twai_node_handle_t *node)
{
    assert(config->io_cfg.rx == 4 && config->io_cfg.tx == -1);
    assert(config->io_cfg.quanta_clk_out == -1 && config->io_cfg.bus_off_indicator == -1);
    assert(config->flags.enable_listen_only && !config->flags.enable_self_test &&
           !config->flags.enable_loopback && config->fail_retry_cnt == 0);
    assert(config->bit_timing.bitrate == 500000 && config->data_timing.bitrate == 2000000);
    assert(config->timestamp_resolution_hz == 1000000);
    *node = (twai_node_handle_t)(uintptr_t)1;
    return is("create") ? 1 : ESP_OK;
}

esp_err_t twai_node_config_mask_filter(twai_node_handle_t node, uint8_t index,
                                       const twai_mask_filter_config_t *filter)
{
    assert(!index && !filter->id && !filter->mask);
    return is("filter") || is("filter-delete") ? 2 : ESP_OK;
}

esp_err_t twai_node_register_event_callbacks(twai_node_handle_t node,
                                             const twai_event_callbacks_t *events, void *context)
{
    callbacks = events;
    return is("callbacks") ? 3 : ESP_OK;
}

esp_err_t twai_node_enable(twai_node_handle_t node)
{
    assert(callbacks && monitor_status.phase == MONITOR_ENABLE);
    return is("enable") || is("enable-stop") ? 4 : ESP_OK;
}

esp_err_t twai_node_disable(twai_node_handle_t node)
{
    ++disables;
    return is("stop") || is("enable-stop") ? 5 : ESP_OK;
}

esp_err_t twai_node_delete(twai_node_handle_t node)
{
    ++deletions;
    return is("delete") || is("filter-delete") ? 6 : ESP_OK;
}

esp_err_t twai_node_receive_from_isr(twai_node_handle_t node, twai_frame_t *frame)
{
    unsigned i = reads++;
    assert(frame->buffer_len == 64 && frame->buffer);
    if (i == 0) {
        return 7;
    }
    frame->header = (twai_frame_header_t){.id = 0x510, .fdf = 1, .brs = 1, .dlc = 9,
                                          .timestamp = 100 + i};
    if (i == 2) {
        frame->header = (twai_frame_header_t){.id = 0x12345, .ide = 1, .esi = 1, .fdf = 1, .dlc = 15};
    } else if (i == 3) {
        frame->header = (twai_frame_header_t){.id = 0x444, .dlc = 15};
    } else if (i == 4) {
        frame->header = (twai_frame_header_t){.id = 0x555, .rtr = 1, .dlc = 5};
    }
    memset(frame->buffer, (int)i, frame->buffer_len);
    return ESP_OK;
}

void vTaskDelay(unsigned ticks)
{
    assert(ticks == 1000 && monitor_status.phase == MONITOR_CAPTURING);
    if (is("frames")) {
        twai_error_event_data_t error = {.err_flags.val = 0};
        callbacks->on_error(NULL, &error, NULL);
        error.err_flags.val = 4;
        callbacks->on_error(NULL, &error, NULL);
        twai_state_change_event_data_t state = {.new_sta = TWAI_ERROR_WARNING};
        callbacks->on_state_change(NULL, &state, NULL);
        for (unsigned i = 0; i < 18; ++i) {
            callbacks->on_rx_done(NULL, NULL, NULL);
        }
    }
}

int main(int argc, char **argv)
{
    assert(argc == 2);
    scenario = argv[1];
    c5_reference_monitor_once();
    if (is("empty") || is("frames")) {
        assert(monitor_status.phase == MONITOR_COMPLETE && monitor_status.error == ESP_OK);
        assert(disables == 1 && deletions == 1);
        if (is("frames")) {
            assert(capture.stored == 16 && capture.over_capacity == 1 && capture.read_errors == 1);
            assert(capture.error_callbacks == 2 && capture.bus_error_flags == 4 && reads == 17);
        } else {
            assert(capture.stored == 0 && !capture.error_callbacks);
        }
    } else if (is("create")) {
        assert(monitor_status.phase == MONITOR_CREATE && monitor_status.error == 1 && !deletions);
    } else if (is("filter") || is("filter-delete") || is("callbacks")) {
        assert(monitor_status.phase == (is("callbacks") ? MONITOR_REGISTER : MONITOR_FILTER));
        assert(monitor_status.error == (is("callbacks") ? 3 : 2) && !disables && deletions == 1);
        assert(monitor_status.cleanup_error == (is("filter-delete") ? 6 : ESP_OK));
    } else if (is("enable") || is("enable-stop")) {
        assert(monitor_status.phase == MONITOR_ENABLE && monitor_status.error == 4 && disables == 1);
        assert(monitor_status.cleanup_error == (is("enable-stop") ? 5 : ESP_OK));
        assert(deletions == (is("enable") ? 1u : 0u));
    } else if (is("stop")) {
        assert(monitor_status.phase == MONITOR_DISABLE && monitor_status.error == 5);
        assert(disables == 1 && !deletions);
    } else {
        assert(is("delete") && monitor_status.phase == MONITOR_DELETE && monitor_status.error == 6);
        assert(disables == 1 && deletions == 1);
    }
    return 0;
}

#include "h0_board_config.h"

#include "esp_log.h"

#include <stdbool.h>
#include <stdio.h>

#include "esp_err.h"
#include "esp_timer.h"
#include "freertos/FreeRTOS.h"
#include "freertos/queue.h"
#include "freertos/task.h"

#include "h0/command.h"
#include "h0/runner.h"

#include "h0_twai_espidf.h"

static const char *const TAG = "cansim-h0";
static QueueHandle_t console_commands;
static h0_runner_t runner;

static uint64_t monotonic_millis(void) {
    return (uint64_t)(esp_timer_get_time() / 1000);
}

static void dispatch_runner_event(
    h0_runner_event_kind_t kind,
    const h0_can_frame_t *received_frame
);

static void execute_actions(const h0_runner_actions_t *actions) {
    if (actions->log_start_rejected) {
        ESP_LOGW(TAG, "run already active; explicit restart is required after it stops");
    }
    if (actions->log_start_requires_board_reset) {
        ESP_LOGE(
            TAG,
            "run remains locked after %s; reset this board before another attempt",
            h0_halt_reason_name(actions->start_requires_board_reset_reason)
        );
    }
    if (actions->log_pass) {
        ESP_LOGI(TAG, "PASS sequence=%u", actions->pass_sequence);
    }
    if (actions->log_halt) {
        ESP_LOGE(TAG, "STOP %s", h0_halt_reason_name(actions->halt_reason));
    }
    if (!actions->send_frame) {
        return;
    }

    const esp_err_t result = h0_twai_send_single_shot(&actions->frame);
    if (result == ESP_OK) {
        return;
    }

    ESP_LOGE(
        TAG,
        "single-shot TX queueing failed: %s",
        esp_err_to_name(result)
    );
    dispatch_runner_event(H0_RUNNER_EVENT_TX_FAILED, NULL);
}

static void dispatch_runner_event(
    h0_runner_event_kind_t kind,
    const h0_can_frame_t *received_frame
) {
    const h0_runner_event_t event = {
        .kind = kind,
        .now_ms = monotonic_millis(),
        .received_frame = received_frame,
    };
    h0_runner_actions_t actions;
    h0_runner_handle_event(&runner, &event, &actions);
    execute_actions(&actions);
}

static void console_task(void *unused) {
    (void)unused;
    char line[32];

    for (;;) {
        if (fgets(line, sizeof(line), stdin) == NULL) {
            clearerr(stdin);
            vTaskDelay(pdMS_TO_TICKS(20));
            continue;
        }

        const h0_console_command_t command = h0_parse_console_command(line);
        if (xQueueSend(console_commands, &command, pdMS_TO_TICKS(20)) != pdPASS) {
            ESP_LOGE(TAG, "console command queue full; command discarded");
        }
    }
}

static void process_console_commands(void) {
    h0_console_command_t command;
    while (xQueueReceive(console_commands, &command, 0) == pdPASS) {
        if (command == H0_CONSOLE_COMMAND_START_THREE) {
            dispatch_runner_event(H0_RUNNER_EVENT_START_THREE, NULL);
        } else {
            ESP_LOGW(TAG, "only the exact command 'start 3' is accepted");
        }
    }
}

static void process_received_frames(void) {
    h0_can_frame_t frame;
    while (h0_twai_try_receive(&frame)) {
        dispatch_runner_event(H0_RUNNER_EVENT_RX_FRAME, &frame);
    }
}

static void process_alerts(uint32_t alerts) {
    if ((alerts & TWAI_ALERT_BUS_OFF) != 0U) {
        dispatch_runner_event(H0_RUNNER_EVENT_BUS_OFF, NULL);
    } else if ((alerts & (TWAI_ALERT_BUS_ERROR | TWAI_ALERT_ARB_LOST |
                           TWAI_ALERT_ABOVE_ERR_WARN | TWAI_ALERT_ERR_PASS |
                           TWAI_ALERT_RX_QUEUE_FULL | TWAI_ALERT_RX_FIFO_OVERRUN |
                           TWAI_ALERT_TX_RETRIED | TWAI_ALERT_PERIPH_RESET)) != 0U) {
        dispatch_runner_event(H0_RUNNER_EVENT_BUS_ERROR, NULL);
    }

    // Process RX before TX success so a fast valid pong can be safely latched.
    if ((alerts & TWAI_ALERT_RX_DATA) != 0U) {
        process_received_frames();
    }
    if ((alerts & TWAI_ALERT_TX_SUCCESS) != 0U) {
        dispatch_runner_event(H0_RUNNER_EVENT_TX_SUCCESS, NULL);
    }
    if ((alerts & TWAI_ALERT_TX_FAILED) != 0U) {
        dispatch_runner_event(H0_RUNNER_EVENT_TX_FAILED, NULL);
    }
}

static void start_verified_h0(void) {
    const bool is_bench_ping = H0_BOARD_ROLE == H0_BOARD_ROLE_BENCH_PING;
    const h0_runner_role_t role = is_bench_ping
                                      ? H0_ROLE_BENCH_PING
                                      : H0_ROLE_BENCH_PONG;
    const char *const role_name = is_bench_ping ? "BenchPing" : "BenchPong";

    h0_runner_init(&runner, role);
    const esp_err_t start_result = h0_twai_install_and_start(
        H0_TWAI_TX_GPIO,
        H0_TWAI_RX_GPIO
    );
    if (start_result != ESP_OK) {
        ESP_LOGE(TAG, "TWAI start failed: %s", esp_err_to_name(start_result));
        return;
    }

    ESP_LOGI(
        TAG,
        "%s ready: Classic CAN 500 kbit/s, normal controller mode, no automatic TX",
        role_name
    );

    if (role == H0_ROLE_BENCH_PING) {
        console_commands = xQueueCreate(4, sizeof(h0_console_command_t));
        if (console_commands == NULL) {
            ESP_LOGE(TAG, "console queue allocation failed; leaving CAN receive-capable but TX idle");
            return;
        }
        if (xTaskCreate(console_task, "h0_console", 3072, NULL, 5, NULL) != pdPASS) {
            ESP_LOGE(TAG, "console task creation failed; leaving CAN receive-capable but TX idle");
            vQueueDelete(console_commands);
            console_commands = NULL;
            return;
        }
        ESP_LOGI(TAG, "type exactly: start 3");
    }

    for (;;) {
        if (role == H0_ROLE_BENCH_PING) {
            process_console_commands();
        }

        uint32_t alerts = 0;
        const esp_err_t alert_result = h0_twai_wait_alerts(
            &alerts,
            pdMS_TO_TICKS(10)
        );
        if (alert_result == ESP_OK) {
            process_alerts(alerts);
        } else if (alert_result != ESP_ERR_TIMEOUT) {
            ESP_LOGE(TAG, "TWAI alert read failed: %s", esp_err_to_name(alert_result));
            dispatch_runner_event(H0_RUNNER_EVENT_BUS_ERROR, NULL);
        }

        dispatch_runner_event(H0_RUNNER_EVENT_TIME_ADVANCED, NULL);
    }
}

void app_main(void) {
    if (H0_BOARD_WIRING_VERIFIED) {
        start_verified_h0();
        return;
    }

    ESP_LOGE(
        "cansim-h0",
        "H0 electrical tracer disabled: use the explicit physical profile after D4"
    );
}

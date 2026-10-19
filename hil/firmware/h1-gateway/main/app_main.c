#include "h1_board_config.h"
#include "h1_gateway_twai_espidf.h"
#include "h1_gateway_uart_espidf.h"

#include "driver/twai.h"
#include "esp_err.h"
#include "esp_random.h"
#include "esp_timer.h"
#include "freertos/FreeRTOS.h"
#include "h1/gateway_runtime.h"
#include "h1_session_v2_profile.h"
#if CONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE
#include "h1_gateway_guarded_v2_espidf.h"
#include "h1_gateway_progress.h"
#include "freertos/task.h"
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE)
/* Local diagnostic symbol only; GPIO/out-of-band exposure is a later opt-in
 * decision. Never print this record into the binary UART protocol. */
h1_gateway_diagnostics_t h1_gateway_source_fault_diagnostics;
#endif
#endif

#if CONFIG_CANSIM_H1_PHYSICAL_PROFILE && H1_BOARD_ROLE != H1_BOARD_ROLE_GATEWAY
#error "H1 gateway physical image requires H1_BOARD_ROLE_GATEWAY"
#endif

#if CONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE && !CONFIG_CANSIM_H1_PHYSICAL_PROFILE
#error "H1 H2 transmit profile requires the isolated physical profile"
#endif

#if !CONFIG_CANSIM_SESSION_V2_RX_PROFILE && !CONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE
static bool write_uart_packet(void *context, const h1_gateway_packet_t *packet) {
    (void)context;
    return h1_gateway_uart_write_packet(packet);
}

#if CONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE
enum { H1_H2_GRANT_DURATION_US = 30U * 1000U * 1000U };

static void make_h2_grant(uint8_t out_grant[16]) {
    esp_fill_random(out_grant, 16U);
    /* The portable core reserves an all-zero grant; keep the platform policy
     * deterministic about that edge without turning the grant into an ID. */
    out_grant[0] |= 1U;
}

static bool write_h2_response(
    h1_gateway_runtime_t *runtime,
    const h1_gateway_packet_t *packet
) {
    return h1_gateway_runtime_write_response(runtime, packet, write_uart_packet, NULL);
}

static void process_h2_request(h1_gateway_runtime_t *runtime, uint64_t now_us) {
    h1_gateway_packet_t response;
    uint8_t grant_id[16];
    h1_gateway_runtime_h2_result_t result;
    make_h2_grant(grant_id);
    result = h1_gateway_runtime_process_h2_tx_request(
        runtime,
        now_us,
        grant_id,
        now_us + H1_H2_GRANT_DURATION_US,
        &response
    );
    if (result == H1_GATEWAY_RUNTIME_H2_RESPONSE_READY) {
        (void)write_h2_response(runtime, &response);
        return;
    }
    if (result == H1_GATEWAY_RUNTIME_H2_MOTOR_ENQUEUE_READY &&
        h1_gateway_runtime_enqueue_pending_motor_target(
            runtime,
            now_us,
            h1_gateway_twai_h2_enqueue_motor_target,
            NULL,
            &response
        ) == H1_GATEWAY_RUNTIME_H2_RESPONSE_READY) {
        (void)write_h2_response(runtime, &response);
    }
}

static void report_h2_terminal(
    h1_gateway_runtime_t *runtime,
    uint32_t alerts,
    uint64_t now_us
) {
    h1_gateway_packet_t response;
    h1_gateway_tx_terminal_outcome_t outcome;
    uint64_t tx_id;
    if ((alerts & TWAI_ALERT_TX_SUCCESS) != 0U) {
        outcome = H1_GATEWAY_TX_TERMINAL_SUCCESS;
    } else if ((alerts & TWAI_ALERT_TX_FAILED) != 0U) {
        /* TWAI does not identify a more specific physical cause here. */
        outcome = H1_GATEWAY_TX_TERMINAL_CONTROLLER_ERROR;
    } else {
        return;
    }
    if (h1_gateway_runtime_h2_pending_tx_id(runtime, &tx_id) &&
        h1_gateway_runtime_h2_report_terminal(
            runtime, now_us, tx_id, outcome, &response
        )) {
        (void)write_h2_response(runtime, &response);
    }
}
#endif

static void report_alerts(h1_gateway_runtime_t *runtime, uint32_t alerts) {
    const uint32_t loss_alerts = TWAI_ALERT_BUS_OFF | TWAI_ALERT_BUS_ERROR |
                                 TWAI_ALERT_ERR_PASS | TWAI_ALERT_RX_QUEUE_FULL |
                                 TWAI_ALERT_RX_FIFO_OVERRUN | TWAI_ALERT_PERIPH_RESET;
    if ((alerts & loss_alerts) != 0U) {
        h1_gateway_runtime_note_unknown_loss(runtime);
    }
}

static void run_verified_gateway(void) {
    h1_gateway_runtime_t runtime;
    uint32_t boot_id = esp_random();
    if (boot_id == 0U) {
        boot_id = 1U;
    }
    h1_gateway_runtime_init(&runtime, boot_id, 1U);
#if CONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE
    h1_gateway_runtime_enable_h2_control(&runtime);
#endif
    if (h1_gateway_uart_start_protocol() != ESP_OK) {
        return;
    }
#if CONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE
    const esp_err_t start = h1_gateway_twai_start_h2_control(
        H1_TWAI_TX_GPIO,
        H1_TWAI_RX_GPIO
    );
#else
    const esp_err_t start = h1_gateway_twai_start_observation(
        H1_TWAI_TX_GPIO,
        H1_TWAI_RX_GPIO
    );
#endif
    if (start != ESP_OK) {
        return;
    }

    for (;;) {
        uint8_t byte;
        uint32_t alerts = 0U;
        h1_gateway_packet_t packet;
        const esp_err_t result = h1_gateway_twai_wait_alerts(&alerts, 0);
        if (h1_gateway_uart_try_read_byte(&byte, pdMS_TO_TICKS(10))) {
            const uint64_t now_us = (uint64_t)esp_timer_get_time();
            const h1_gateway_runtime_uart_result_t uart_result =
                h1_gateway_runtime_receive_uart_byte(&runtime, byte, now_us);
            if (uart_result == H1_GATEWAY_RUNTIME_CAPABILITY_RESPONSE_READY &&
                h1_gateway_runtime_peek_capability_response(&runtime, &packet)) {
                h1_gateway_runtime_capability_write_complete(
                    &runtime,
                    h1_gateway_runtime_write_response(&runtime, &packet, write_uart_packet, NULL)
                );
            }
#if CONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE
            if (uart_result == H1_GATEWAY_RUNTIME_H2_TX_REQUEST_READY) {
                process_h2_request(&runtime, now_us);
            }
#endif
        }
        if (result == ESP_OK) {
            h1_gateway_twai_observation_t observation;
            report_alerts(&runtime, alerts);
#if CONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE
            report_h2_terminal(&runtime, alerts, (uint64_t)esp_timer_get_time());
#endif
            while (h1_gateway_twai_try_receive(&observation)) {
                (void)h1_gateway_runtime_observe_classic(
                    &runtime, &observation.frame, observation.software_receive_time_us
                );
            }
        }
        if (h1_gateway_runtime_pop_evidence(&runtime, &packet) &&
            !h1_gateway_uart_write_packet(&packet)) {
            h1_gateway_runtime_write_failed(&runtime);
        }
    }
}

#endif
void app_main(void) {
    if (H1_BOARD_WIRING_VERIFIED && H1_BOARD_ROLE == H1_BOARD_ROLE_GATEWAY) {
#if CONFIG_CANSIM_SESSION_V2_RX_PROFILE
        h1_gateway_run_session_v2_rx();
#elif CONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE
        static h1_v2_guarded_runtime_t guarded;
        h1_gateway_diagnostics_t *diagnostics = NULL;
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE)
        diagnostics = &h1_gateway_source_fault_diagnostics;
#endif
#if defined(H1_EXPECT_SESSION_V2_RUNTIME_MARKER)
        /* Observer failure must never replace the actual gateway startup. */
        (void)h1_gateway_progress_start();
        h1_gateway_progress_emit(H1_PROGRESS_BOOT);
#endif
        h1_gateway_progress_emit(H1_PROGRESS_START_ENTER);
        const bool started = h1_gateway_guarded_v2_start_diagnosed(&guarded, H1_TWAI_TX_GPIO, H1_TWAI_RX_GPIO, diagnostics);
        h1_gateway_progress_emit(H1_PROGRESS_START_EXIT);
        if (started) {
            for (;;) {
                h1_gateway_guarded_v2_step_diagnosed(&guarded, diagnostics);
                /* Failed sources remain latched; avoid spinning or recovery. */
                h1_gateway_progress_emit(H1_PROGRESS_DELAY_ENTER);
                vTaskDelay(pdMS_TO_TICKS(1));
                h1_gateway_progress_emit(H1_PROGRESS_DELAY_EXIT);
            }
        }
        h1_gateway_progress_emit(H1_PROGRESS_START_FAILED);
#else
        run_verified_gateway();
#endif
        return;
    }

}

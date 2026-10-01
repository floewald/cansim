idf_component_register(
    SRCS
        "app_main.c"
        "h1_gateway_twai_espidf.c"
        "h1_gateway_uart_espidf.c"
        "../../h1-portable-cores/src/gateway_packet.c"
        "../../h1-portable-cores/src/gateway_payload.c"
        "../../h1-portable-cores/src/gateway_metadata.c"
        "../../h1-portable-cores/src/gateway_evidence_queue.c"
        "../../h1-portable-cores/src/gateway_session.c"
        "../../h1-portable-cores/src/gateway_runtime.c"
        "../../h1-portable-cores/src/gateway_core.c"
    INCLUDE_DIRS
        "."
        "../../h1-portable-cores/include"
        "../../h1-common"
    REQUIRES driver esp_timer
)

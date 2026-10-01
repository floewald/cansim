idf_component_register(
    SRCS
        "app_main.c"
        "h1_gateway_twai_espidf.c"
        "../../h1-portable-cores/src/gateway_packet.c"
        "../../h1-portable-cores/src/gateway_core.c"
    INCLUDE_DIRS
        "."
        "../../h1-portable-cores/include"
        "../../h1-common"
    REQUIRES driver esp_timer
)

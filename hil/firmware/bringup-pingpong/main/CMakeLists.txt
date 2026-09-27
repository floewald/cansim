idf_component_register(
    SRCS
        "app_main.c"
        "h0_twai_espidf.c"
    INCLUDE_DIRS "."
    REQUIRES driver esp_timer h0_core
)

idf_component_register(
    SRCS app_main.c rehearsal.c ../core/c5_fd.c ../active/policy.c
    PRIV_INCLUDE_DIRS ../core ../active
    PRIV_REQUIRES esp_driver_twai freertos log
)

if(C5_REFERENCE_ROLE STREQUAL "gateway")
    target_compile_definitions(${COMPONENT_LIB} PRIVATE C5_REFERENCE_GATEWAY=1)
else()
    target_compile_definitions(${COMPONENT_LIB} PRIVATE C5_REFERENCE_GATEWAY=0)
endif()

if(C5_REFERENCE_LISTEN_ONLY)
    target_sources(${COMPONENT_LIB} PRIVATE monitor.c)
    target_compile_definitions(${COMPONENT_LIB} PRIVATE
        C5_REFERENCE_LISTEN_ONLY=1
        C5_REFERENCE_RX_GPIO=${C5_REFERENCE_RX_GPIO}
        C5_REFERENCE_NOMINAL_BITRATE=${C5_REFERENCE_NOMINAL_BITRATE}
        C5_REFERENCE_DATA_BITRATE=${C5_REFERENCE_DATA_BITRATE}
    )
endif()

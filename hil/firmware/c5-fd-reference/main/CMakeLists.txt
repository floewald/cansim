idf_component_register(
    SRCS ../core/c5_fd.c ../active/policy.c
    PRIV_INCLUDE_DIRS ../core ../active ../bench
    PRIV_REQUIRES esp_driver_twai esp_driver_uart esp_timer esp_app_format esp_hw_support freertos log
)
if(C5_REFERENCE_RECEIVE)
    set(portable "${CMAKE_CURRENT_LIST_DIR}/../../h1-portable-cores")
    target_sources(${COMPONENT_LIB} PRIVATE ../receive/app_main.c
        ${portable}/src/gateway_packet.c
        ${portable}/src/gateway_packet_v3.c
        ${portable}/src/gateway_session_payload_v3.c
        ${portable}/src/gateway_evidence_payload_v3.c
        ${portable}/src/gateway_rx_runtime_v3.c)
    target_include_directories(${COMPONENT_LIB} PRIVATE ${portable}/include)
elseif(C5_REFERENCE_TELEMETRY)
    target_sources(${COMPONENT_LIB} PRIVATE ../telemetry/app_main.c ../telemetry/telemetry.c ../bench/protocol.c)
    target_include_directories(${COMPONENT_LIB} PRIVATE ../telemetry)
elseif(C5_REFERENCE_BENCH)
    target_sources(${COMPONENT_LIB} PRIVATE ../bench/app_main.c ../bench/protocol.c)
else()
    target_sources(${COMPONENT_LIB} PRIVATE app_main.c rehearsal.c)
endif()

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

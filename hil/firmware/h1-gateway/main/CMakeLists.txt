idf_component_register(
    SRCS
        "app_main.c"
        "h1_gateway_twai_espidf.c"
        "h1_gateway_twai_h2_espidf.c"
        "h1_gateway_uart_espidf.c"
        "../../h1-portable-cores/src/gateway_packet.c"
        "../../h1-portable-cores/src/fault_bench.c"
        "../../h1-portable-cores/src/gateway_payload.c"
        "../../h1-portable-cores/src/gateway_metadata.c"
        "../../h1-portable-cores/src/gateway_evidence_queue.c"
        "../../h1-portable-cores/src/gateway_session.c"
        "../../h1-portable-cores/src/gateway_runtime.c"
        "../../h1-portable-cores/src/gateway_core.c"
        "../../h1-portable-cores/src/gateway_tx_session.c"
    INCLUDE_DIRS
        "."
        "../../h1-portable-cores/include"
        "../../h1-common"
    REQUIRES driver esp_timer
)
if(H1_BUILD_PROFILE STREQUAL "fault-bench")
    target_compile_definitions(${COMPONENT_LIB} PRIVATE H1_EXPECT_FAULT_BENCH_PROFILE=1)
endif()
if(H1_BUILD_PROFILE STREQUAL "session-v2-rx" OR H1_BUILD_PROFILE STREQUAL "session-v2-guarded" OR H1_BUILD_PROFILE STREQUAL "session-v2-source-fault" OR H1_BUILD_PROFILE STREQUAL "session-v2-source-fault-marker" OR H1_BUILD_PROFILE STREQUAL "session-v2-runtime-marker")
    target_sources(${COMPONENT_LIB} PRIVATE
        ../../h1-portable-cores/src/gateway_packet_v2.c
        ../../h1-portable-cores/src/gateway_session_payload_v2.c
        ../../h1-portable-cores/src/gateway_evidence_payload_v2.c
        ../../h1-portable-cores/src/gateway_rx_runtime_v2.c
    )
    if(H1_BUILD_PROFILE STREQUAL "session-v2-rx")
        target_compile_definitions(${COMPONENT_LIB} PRIVATE H1_EXPECT_SESSION_V2_RX_PROFILE=1)
        target_sources(${COMPONENT_LIB} PRIVATE h1_gateway_session_v2_espidf.c)
    else()
        target_compile_definitions(${COMPONENT_LIB} PRIVATE H1_EXPECT_SESSION_V2_GUARDED_PROFILE=1)
        if(H1_BUILD_PROFILE STREQUAL "session-v2-source-fault" OR H1_BUILD_PROFILE STREQUAL "session-v2-source-fault-marker")
            # Component-wide: both startup injection and hard enqueue refusal
            # are present only in this independently identified test image.
            target_compile_definitions(${COMPONENT_LIB} PRIVATE H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE=1)
        endif()
        if(H1_BUILD_PROFILE STREQUAL "session-v2-source-fault-marker")
            target_compile_definitions(${COMPONENT_LIB} PRIVATE H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER=1)
            target_sources(${COMPONENT_LIB} PRIVATE h1_gateway_marker_espidf.c)
        endif()
        if(H1_BUILD_PROFILE STREQUAL "session-v2-runtime-marker")
            target_compile_definitions(${COMPONENT_LIB} PRIVATE H1_EXPECT_SESSION_V2_RUNTIME_MARKER=1)
            target_sources(${COMPONENT_LIB} PRIVATE h1_gateway_progress_espidf.c)
        endif()
        target_sources(${COMPONENT_LIB} PRIVATE
            h1_gateway_guarded_v2_espidf.c
            ../../h1-portable-cores/src/gateway_tx_payload_v2.c
            ../../h1-portable-cores/src/gateway_guarded_runtime_v2.c
        )
    endif()
endif()

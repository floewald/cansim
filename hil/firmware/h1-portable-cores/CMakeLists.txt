cmake_minimum_required(VERSION 3.20)
project(cansim_h1_portable_cores C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)

add_library(h1_gateway_core STATIC
    src/gateway_packet.c
    src/gateway_payload.c
    src/gateway_metadata.c
    src/gateway_evidence_queue.c
    src/gateway_session.c
    src/gateway_runtime.c
    src/gateway_core.c
    src/gateway_tx_session.c
)
target_include_directories(h1_gateway_core PUBLIC include)
target_compile_options(h1_gateway_core PRIVATE -Wall -Wextra -Werror -pedantic)

add_library(h1_motor_ecu_core STATIC src/motor_ecu.c src/servo_actuator.c src/servo_policy.c)
target_include_directories(h1_motor_ecu_core PUBLIC include)
target_compile_options(h1_motor_ecu_core PRIVATE -Wall -Wextra -Werror -pedantic)

add_executable(h1_portable_cores_tests tests/h1_portable_cores_tests.c)
target_link_libraries(h1_portable_cores_tests PRIVATE h1_gateway_core h1_motor_ecu_core)
target_compile_options(h1_portable_cores_tests PRIVATE -Wall -Wextra -Werror -pedantic)

enable_testing()
add_test(NAME h1_portable_cores_tests COMMAND h1_portable_cores_tests)

add_executable(h1_gateway_startup_vectors tests/gateway_startup_vectors.c)
target_link_libraries(h1_gateway_startup_vectors PRIVATE h1_gateway_core)
target_compile_options(h1_gateway_startup_vectors PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_gateway_startup_vectors_consistency
    COMMAND ${CMAKE_COMMAND}
        -DPRODUCER=$<TARGET_FILE:h1_gateway_startup_vectors>
        -DFIXTURE=${CMAKE_CURRENT_SOURCE_DIR}/../../fixtures/gateway-startup-producer-v1.hex
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/check_startup_vectors.cmake
)

# Host codec target. The opt-in RX-v2 ESP profile separately selects its needed
# sources; default/legacy firmware does not change protocol.
add_library(h1_gateway_v2_codec STATIC src/gateway_packet_v2.c src/gateway_session_payload_v2.c src/gateway_evidence_payload_v2.c src/gateway_tx_payload_v2.c)
target_link_libraries(h1_gateway_v2_codec PUBLIC h1_gateway_core)
target_compile_options(h1_gateway_v2_codec PRIVATE -Wall -Wextra -Werror -pedantic)
add_executable(h1_gateway_v2_codec_tests tests/gateway_v2_codec_tests.c)
target_link_libraries(h1_gateway_v2_codec_tests PRIVATE h1_gateway_v2_codec)
target_compile_options(h1_gateway_v2_codec_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_gateway_v2_codec_tests COMMAND h1_gateway_v2_codec_tests)
add_test(NAME h1_gateway_v2_vectors_consistency
    COMMAND ${CMAKE_COMMAND}
        -DPRODUCER=$<TARGET_FILE:h1_gateway_v2_codec_tests>
        -DFIXTURE=${CMAKE_CURRENT_SOURCE_DIR}/../../fixtures/gateway-envelope-v2.hex
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/check_startup_vectors.cmake
)
add_executable(h1_gateway_v2_payload_tests tests/gateway_v2_payload_tests.c)
target_link_libraries(h1_gateway_v2_payload_tests PRIVATE h1_gateway_v2_codec)
target_compile_options(h1_gateway_v2_payload_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_gateway_v2_payload_tests COMMAND h1_gateway_v2_payload_tests)
add_test(NAME h1_gateway_v2_payload_vectors_consistency
    COMMAND ${CMAKE_COMMAND}
        -DPRODUCER=$<TARGET_FILE:h1_gateway_v2_payload_tests>
        -DFIXTURE=${CMAKE_CURRENT_SOURCE_DIR}/../../fixtures/gateway-session-payload-v2.hex
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/check_startup_vectors.cmake
)

add_executable(h1_gateway_v2_evidence_tests tests/gateway_v2_evidence_tests.c)
target_link_libraries(h1_gateway_v2_evidence_tests PRIVATE h1_gateway_v2_codec)
target_compile_options(h1_gateway_v2_evidence_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_gateway_v2_evidence_tests COMMAND h1_gateway_v2_evidence_tests)
add_test(NAME h1_gateway_v2_evidence_vectors_consistency
    COMMAND ${CMAKE_COMMAND}
        -DPRODUCER=$<TARGET_FILE:h1_gateway_v2_evidence_tests>
        -DFIXTURE=${CMAKE_CURRENT_SOURCE_DIR}/../../fixtures/gateway-evidence-payload-v2.hex
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/check_startup_vectors.cmake
)

add_executable(h1_gateway_v2_tx_tests tests/gateway_v2_tx_tests.c)
target_link_libraries(h1_gateway_v2_tx_tests PRIVATE h1_gateway_v2_codec)
target_compile_options(h1_gateway_v2_tx_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_gateway_v2_tx_tests COMMAND h1_gateway_v2_tx_tests)
add_test(NAME h1_gateway_v2_tx_vectors_consistency
    COMMAND ${CMAKE_COMMAND}
        -DPRODUCER=$<TARGET_FILE:h1_gateway_v2_tx_tests>
        -DFIXTURE=${CMAKE_CURRENT_SOURCE_DIR}/../../fixtures/gateway-tx-payload-v2.hex
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/check_startup_vectors.cmake
)

# Stateful RX component is separate from grammar; the explicit RX-v2 profile
# also compiles these sources, while legacy ESP profiles remain unchanged.
add_library(h1_gateway_v2_rx_runtime STATIC src/gateway_rx_runtime_v2.c)
target_link_libraries(h1_gateway_v2_rx_runtime PUBLIC h1_gateway_v2_codec)
target_compile_options(h1_gateway_v2_rx_runtime PRIVATE -Wall -Wextra -Werror -pedantic)
add_executable(h1_gateway_v2_rx_runtime_tests tests/gateway_v2_rx_runtime_tests.c)
target_link_libraries(h1_gateway_v2_rx_runtime_tests PRIVATE h1_gateway_v2_rx_runtime)
target_compile_options(h1_gateway_v2_rx_runtime_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_gateway_v2_rx_runtime_tests COMMAND h1_gateway_v2_rx_runtime_tests)
add_test(NAME h1_gateway_v2_rx_runtime_vectors_consistency
    COMMAND ${CMAKE_COMMAND}
        -DPRODUCER=$<TARGET_FILE:h1_gateway_v2_rx_runtime_tests>
        -DFIXTURE=${CMAKE_CURRENT_SOURCE_DIR}/../../fixtures/gateway-rx-runtime-v2.hex
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/check_startup_vectors.cmake
)

add_library(h1_gateway_v2_guarded_runtime STATIC src/gateway_guarded_runtime_v2.c)
target_link_libraries(h1_gateway_v2_guarded_runtime PUBLIC h1_gateway_v2_rx_runtime)
target_compile_options(h1_gateway_v2_guarded_runtime PRIVATE -Wall -Wextra -Werror -pedantic)
add_executable(h1_gateway_v2_guarded_runtime_tests tests/gateway_v2_guarded_runtime_tests.c)
target_link_libraries(h1_gateway_v2_guarded_runtime_tests PRIVATE h1_gateway_v2_guarded_runtime)
target_compile_options(h1_gateway_v2_guarded_runtime_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_gateway_v2_guarded_runtime_tests COMMAND h1_gateway_v2_guarded_runtime_tests)
add_executable(h1_guarded_v2_platform_tests
    tests/gateway_guarded_v2_platform_tests.c
    ../h1-gateway/main/h1_gateway_guarded_v2_espidf.c
    ../h1-gateway/main/h1_gateway_twai_h2_espidf.c
)
target_include_directories(h1_guarded_v2_platform_tests PRIVATE tests/fakes ../h1-gateway/main)
target_link_libraries(h1_guarded_v2_platform_tests PRIVATE h1_gateway_v2_guarded_runtime)
target_compile_options(h1_guarded_v2_platform_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_guarded_v2_platform_tests COMMAND h1_guarded_v2_platform_tests)
add_executable(h1_progress_platform_tests
    tests/gateway_guarded_v2_platform_tests.c
    ../h1-gateway/main/h1_gateway_guarded_v2_espidf.c
    ../h1-gateway/main/h1_gateway_twai_h2_espidf.c)
target_include_directories(h1_progress_platform_tests PRIVATE tests/fakes ../h1-gateway/main)
target_link_libraries(h1_progress_platform_tests PRIVATE h1_gateway_v2_guarded_runtime)
target_compile_definitions(h1_progress_platform_tests PRIVATE H1_EXPECT_SESSION_V2_RUNTIME_MARKER=1)
target_compile_options(h1_progress_platform_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_progress_platform_tests COMMAND h1_progress_platform_tests)
add_executable(h1_progress_app_tests tests/gateway_progress_app_tests.c
    ../h1-gateway/main/app_main.c)
target_include_directories(h1_progress_app_tests PRIVATE tests/progress-fakes tests/fakes ../h1-gateway/main)
target_link_libraries(h1_progress_app_tests PRIVATE h1_gateway_v2_guarded_runtime)
target_compile_definitions(h1_progress_app_tests PRIVATE H1_EXPECT_SESSION_V2_RUNTIME_MARKER=1
    H1_EXPECT_SESSION_V2_GUARDED_PROFILE=1 CONFIG_CANSIM_H1_PHYSICAL_PROFILE=1
    CONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE=1 CONFIG_CANSIM_SESSION_V2_RUNTIME_MARKER=1)
target_compile_options(h1_progress_app_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_progress_app_tests COMMAND h1_progress_app_tests)
add_test(NAME h1_failed_discovery_regression
    COMMAND h1_guarded_v2_platform_tests --failed-discovery-regression)
add_executable(h1_source_fault_platform_tests
    tests/gateway_guarded_v2_platform_tests.c
    ../h1-gateway/main/h1_gateway_guarded_v2_espidf.c
    ../h1-gateway/main/h1_gateway_twai_h2_espidf.c)
target_include_directories(h1_source_fault_platform_tests PRIVATE tests/fakes ../h1-gateway/main)
target_link_libraries(h1_source_fault_platform_tests PRIVATE h1_gateway_v2_guarded_runtime)
target_compile_definitions(h1_source_fault_platform_tests PRIVATE H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE=1)
target_compile_options(h1_source_fault_platform_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_source_fault_platform_tests
    COMMAND h1_source_fault_platform_tests --source-fault-profile)
add_executable(h1_startup_diagnostics_tests
    tests/gateway_startup_diagnostics_tests.c
    ../h1-gateway/main/h1_gateway_guarded_v2_espidf.c
    ../h1-gateway/main/h1_gateway_uart_espidf.c
    ../h1-gateway/main/h1_gateway_twai_h2_espidf.c)
target_include_directories(h1_startup_diagnostics_tests PRIVATE tests/uart-fakes tests/fakes ../h1-gateway/main)
target_link_libraries(h1_startup_diagnostics_tests PRIVATE h1_gateway_v2_guarded_runtime h1_fault_bench_policy)
target_compile_definitions(h1_startup_diagnostics_tests PRIVATE H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE=1)
target_compile_options(h1_startup_diagnostics_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_startup_diagnostics_tests COMMAND h1_startup_diagnostics_tests)
add_executable(h1_gpio25_marker_tests tests/gateway_marker_tests.c
    ../h1-gateway/main/h1_gateway_marker_espidf.c)
target_include_directories(h1_gpio25_marker_tests PRIVATE tests/uart-fakes tests/fakes ../h1-gateway/main)
target_compile_definitions(h1_gpio25_marker_tests PRIVATE H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER=1)
target_compile_options(h1_gpio25_marker_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_gpio25_marker_tests COMMAND h1_gpio25_marker_tests)
add_executable(h1_gpio25_progress_tests tests/gateway_progress_tests.c
    ../h1-gateway/main/h1_gateway_progress_espidf.c)
target_include_directories(h1_gpio25_progress_tests PRIVATE tests/uart-fakes tests/fakes ../h1-gateway/main)
target_compile_definitions(h1_gpio25_progress_tests PRIVATE H1_EXPECT_SESSION_V2_RUNTIME_MARKER=1)
target_compile_options(h1_gpio25_progress_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_gpio25_progress_tests COMMAND h1_gpio25_progress_tests)
add_executable(h1_fault_signature_tests tests/gateway_fault_signature_tests.c
    ../h1-gateway/main/h1_gateway_guarded_v2_espidf.c
    ../h1-gateway/main/h1_gateway_uart_espidf.c
    ../h1-gateway/main/h1_gateway_twai_h2_espidf.c
    ../h1-gateway/main/h1_gateway_progress_espidf.c)
target_include_directories(h1_fault_signature_tests PRIVATE tests/uart-fakes tests/fakes ../h1-gateway/main)
target_link_libraries(h1_fault_signature_tests PRIVATE h1_gateway_v2_guarded_runtime h1_fault_bench_policy)
target_compile_definitions(h1_fault_signature_tests PRIVATE H1_EXPECT_SESSION_V2_RUNTIME_MARKER=1)
target_compile_options(h1_fault_signature_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_fault_signature_tests COMMAND h1_fault_signature_tests)
add_test(NAME h1_fault_signature_vectors_consistency
    COMMAND ${CMAKE_COMMAND}
        -DPRODUCER=$<TARGET_FILE:h1_fault_signature_tests>
        -DPRODUCER_ARG=--vectors
        -DFIXTURE=${CMAKE_CURRENT_SOURCE_DIR}/../../fixtures/gateway-fault-signatures-v2.hex
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/check_startup_vectors.cmake)
add_executable(h1_marker_startup_diagnostics_tests
    tests/gateway_startup_diagnostics_tests.c
    ../h1-gateway/main/h1_gateway_guarded_v2_espidf.c
    ../h1-gateway/main/h1_gateway_uart_espidf.c
    ../h1-gateway/main/h1_gateway_twai_h2_espidf.c
    ../h1-gateway/main/h1_gateway_marker_espidf.c)
target_include_directories(h1_marker_startup_diagnostics_tests PRIVATE tests/uart-fakes tests/fakes ../h1-gateway/main)
target_link_libraries(h1_marker_startup_diagnostics_tests PRIVATE h1_gateway_v2_guarded_runtime h1_fault_bench_policy)
target_compile_definitions(h1_marker_startup_diagnostics_tests PRIVATE
    H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE=1 H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER=1)
target_compile_options(h1_marker_startup_diagnostics_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_marker_startup_diagnostics_tests COMMAND h1_marker_startup_diagnostics_tests)
add_test(NAME h1_failed_discovery_vectors_consistency
    COMMAND ${CMAKE_COMMAND}
        -DPRODUCER=$<TARGET_FILE:h1_guarded_v2_platform_tests>
        -DPRODUCER_ARG=--diagnostic-vectors
        -DFIXTURE=${CMAKE_CURRENT_SOURCE_DIR}/../../fixtures/guarded-discovery-diagnostic-v2.hex
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/check_startup_vectors.cmake
)
add_test(NAME h1_gateway_v2_guarded_runtime_vectors_consistency
    COMMAND ${CMAKE_COMMAND}
        -DPRODUCER=$<TARGET_FILE:h1_gateway_v2_guarded_runtime_tests>
        -DFIXTURE=${CMAKE_CURRENT_SOURCE_DIR}/../../fixtures/gateway-guarded-runtime-v2.hex
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/check_startup_vectors.cmake
)

add_executable(h1_session_v2_rx_cli_vectors tests/session_v2_rx_cli_vectors.c)
target_link_libraries(h1_session_v2_rx_cli_vectors PRIVATE h1_gateway_v2_rx_runtime)
target_compile_options(h1_session_v2_rx_cli_vectors PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_session_v2_rx_cli_vectors_consistency
    COMMAND ${CMAKE_COMMAND}
        -DPRODUCER=$<TARGET_FILE:h1_session_v2_rx_cli_vectors>
        -DFIXTURE=${CMAKE_CURRENT_SOURCE_DIR}/../../fixtures/session-v2-rx-cli.hex
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/check_startup_vectors.cmake
)
add_test(NAME h1_session_v2_profile_contract
    COMMAND ${CMAKE_COMMAND}
        -DC_COMPILER=${CMAKE_C_COMPILER}
        -DPROFILE_DIRECTORY=${CMAKE_CURRENT_SOURCE_DIR}/../h1-gateway/main
        -DPROBE=${CMAKE_CURRENT_SOURCE_DIR}/tests/session_v2_profile_probe.c
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/session_v2_profile_contract.cmake
)

add_executable(h1_servo_actuator_tests
    tests/h1_servo_actuator_tests.c
    ../h1-motor-ecu/main/h1_motor_servo_espidf.c
)
target_include_directories(h1_servo_actuator_tests PRIVATE
    tests/fakes
    ../h1-motor-ecu/main
)
target_link_libraries(h1_servo_actuator_tests PRIVATE h1_motor_ecu_core)
target_compile_options(h1_servo_actuator_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_servo_actuator_tests COMMAND h1_servo_actuator_tests)
add_test(NAME h1_servo_config_contract
    COMMAND ${CMAKE_COMMAND}
        -DC_COMPILER=${CMAKE_C_COMPILER}
        -DBOARD_HEADER=${CMAKE_CURRENT_SOURCE_DIR}/../h1-common/h1_board_config.h
        -DTEST_DIRECTORY=${CMAKE_CURRENT_BINARY_DIR}/servo-config-checks
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/servo_config_contract.cmake
)

add_library(h1_fault_bench_policy STATIC src/fault_bench.c)
target_include_directories(h1_fault_bench_policy PUBLIC include)
target_compile_options(h1_fault_bench_policy PRIVATE -Wall -Wextra -Werror -pedantic)
add_executable(h1_fault_bench_tests tests/h1_fault_bench_tests.c)
target_link_libraries(h1_fault_bench_tests PRIVATE h1_fault_bench_policy h1_gateway_core h1_motor_ecu_core)
target_compile_options(h1_fault_bench_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_fault_bench_tests COMMAND h1_fault_bench_tests)

# Explicit v3 receive grammar and portable owner. No deployed firmware profile.
add_library(h1_gateway_v3_codec STATIC src/gateway_packet_v3.c src/gateway_evidence_payload_v3.c)
target_link_libraries(h1_gateway_v3_codec PUBLIC h1_gateway_core)
target_compile_options(h1_gateway_v3_codec PRIVATE -Wall -Wextra -Werror -pedantic)
add_executable(h1_gateway_v3_tests tests/gateway_v3_tests.c)
target_link_libraries(h1_gateway_v3_tests PRIVATE h1_gateway_v3_codec h1_gateway_v2_codec)
target_compile_options(h1_gateway_v3_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_gateway_v3_tests COMMAND h1_gateway_v3_tests)
add_test(NAME h1_gateway_v3_vectors_consistency
    COMMAND ${CMAKE_COMMAND}
        -DPRODUCER=$<TARGET_FILE:h1_gateway_v3_tests>
        -DFIXTURE=${CMAKE_CURRENT_SOURCE_DIR}/../../fixtures/gateway-receive-v3.hex
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/check_startup_vectors.cmake
)

add_library(h1_gateway_v3_session_codec STATIC src/gateway_session_payload_v3.c)
target_link_libraries(h1_gateway_v3_session_codec PUBLIC h1_gateway_v3_codec)
target_compile_options(h1_gateway_v3_session_codec PRIVATE -Wall -Wextra -Werror -pedantic)
add_executable(h1_gateway_v3_session_tests tests/gateway_v3_session_tests.c)
target_link_libraries(h1_gateway_v3_session_tests PRIVATE h1_gateway_v3_session_codec)
target_compile_options(h1_gateway_v3_session_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_gateway_v3_session_tests COMMAND h1_gateway_v3_session_tests)
add_test(NAME h1_gateway_v3_session_vectors_consistency
    COMMAND ${CMAKE_COMMAND}
        -DPRODUCER=$<TARGET_FILE:h1_gateway_v3_session_tests>
        -DFIXTURE=${CMAKE_CURRENT_SOURCE_DIR}/../../fixtures/gateway-session-payload-v3.hex
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/check_startup_vectors.cmake
)

add_library(h1_gateway_v3_rx_runtime STATIC src/gateway_rx_runtime_v3.c)
target_link_libraries(h1_gateway_v3_rx_runtime PUBLIC h1_gateway_v3_session_codec)
target_compile_options(h1_gateway_v3_rx_runtime PRIVATE -Wall -Wextra -Werror -pedantic)
add_executable(h1_gateway_v3_rx_runtime_tests tests/gateway_v3_rx_runtime_tests.c)
target_link_libraries(h1_gateway_v3_rx_runtime_tests PRIVATE h1_gateway_v3_rx_runtime)
target_compile_options(h1_gateway_v3_rx_runtime_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME h1_gateway_v3_rx_runtime_tests COMMAND h1_gateway_v3_rx_runtime_tests)
add_test(NAME h1_gateway_v3_rx_runtime_vectors_consistency
    COMMAND ${CMAKE_COMMAND}
        -DPRODUCER=$<TARGET_FILE:h1_gateway_v3_rx_runtime_tests>
        -DFIXTURE=${CMAKE_CURRENT_SOURCE_DIR}/../../fixtures/gateway-rx-runtime-v3.hex
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/check_startup_vectors.cmake
)

# Finite non-actuating C5 fixture policy, without ESP-IDF or physical access.
add_executable(c5_telemetry_policy_tests
    ../c5-fd-reference/telemetry/telemetry.c
    ../c5-fd-reference/telemetry/tests/policy_test.c)
target_include_directories(c5_telemetry_policy_tests PRIVATE ../c5-fd-reference/telemetry)
target_compile_options(c5_telemetry_policy_tests PRIVATE -Wall -Wextra -Werror -pedantic)
add_test(NAME c5_telemetry_policy_tests COMMAND c5_telemetry_policy_tests)
add_test(NAME c5_telemetry_payloads_consistency
    COMMAND ${CMAKE_COMMAND}
        -DPRODUCER=$<TARGET_FILE:c5_telemetry_policy_tests>
        -DFIXTURE=${CMAKE_CURRENT_SOURCE_DIR}/../../fixtures/c5-telemetry-payloads.hex
        -P ${CMAKE_CURRENT_SOURCE_DIR}/tests/check_startup_vectors.cmake)

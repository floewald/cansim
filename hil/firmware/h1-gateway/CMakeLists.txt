cmake_minimum_required(VERSION 3.16)

set(
    H1_BUILD_PROFILE "safe" CACHE STRING
    "H1 profile: safe, physical, h2-tx, fault-bench, session-v2-rx, session-v2-guarded, session-v2-source-fault, session-v2-source-fault-marker, or session-v2-runtime-marker"
)
set_property(CACHE H1_BUILD_PROFILE PROPERTY STRINGS safe physical h2-tx fault-bench session-v2-rx session-v2-guarded session-v2-source-fault session-v2-source-fault-marker session-v2-runtime-marker)

set(H1_COMMON_DIRECTORY "${CMAKE_CURRENT_LIST_DIR}/../h1-common")
set(H1_LOCAL_BOARD_CONFIG "${H1_COMMON_DIRECTORY}/h1_board_config.local.h")
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${H1_LOCAL_BOARD_CONFIG}")
set(SDKCONFIG_DEFAULTS "${CMAKE_CURRENT_LIST_DIR}/sdkconfig.defaults")
set(SDKCONFIG "${CMAKE_BINARY_DIR}/sdkconfig")

if(H1_BUILD_PROFILE STREQUAL "safe")
    if(EXISTS "${H1_LOCAL_BOARD_CONFIG}")
        message(FATAL_ERROR
            "H1 safe profile refuses a local physical board configuration. "
            "Use a separate physical build after the H1 preflight, or remove it."
        )
    endif()
    message(STATUS "Cansim H1 gateway profile: safe (TWAI startup disabled)")
elseif(H1_BUILD_PROFILE STREQUAL "physical")
    if(NOT EXISTS "${H1_LOCAL_BOARD_CONFIG}")
        message(FATAL_ERROR "H1 physical profile requires ${H1_LOCAL_BOARD_CONFIG}")
    endif()
    list(APPEND SDKCONFIG_DEFAULTS "${CMAKE_CURRENT_LIST_DIR}/h1-physical.defaults")
    message(STATUS "Cansim H1 gateway profile: physical (isolated bench only)")
elseif(H1_BUILD_PROFILE STREQUAL "session-v2-rx")
    if(NOT EXISTS "${H1_LOCAL_BOARD_CONFIG}")
        message(FATAL_ERROR "session-v2-rx requires ${H1_LOCAL_BOARD_CONFIG}")
    endif()
    list(APPEND SDKCONFIG_DEFAULTS "${CMAKE_CURRENT_LIST_DIR}/session-v2-rx.defaults")
    message(STATUS "Cansim gateway profile: explicit session-v2 receive-only")
elseif(H1_BUILD_PROFILE STREQUAL "h2-tx")
    if(NOT EXISTS "${H1_LOCAL_BOARD_CONFIG}")
        message(FATAL_ERROR "H1 H2-TX profile requires ${H1_LOCAL_BOARD_CONFIG}")
    endif()
    list(APPEND SDKCONFIG_DEFAULTS "${CMAKE_CURRENT_LIST_DIR}/h1-h2-tx.defaults")
    message(STATUS "Cansim H1 gateway profile: H2 fixed motor-target TX (isolated bench only)")
elseif(H1_BUILD_PROFILE STREQUAL "session-v2-guarded")
    if(NOT EXISTS "${H1_LOCAL_BOARD_CONFIG}")
        message(FATAL_ERROR "session-v2-guarded requires ${H1_LOCAL_BOARD_CONFIG}")
    endif()
    list(APPEND SDKCONFIG_DEFAULTS "${CMAKE_CURRENT_LIST_DIR}/session-v2-guarded.defaults")
    message(STATUS "Cansim gateway profile: explicit session-v2 guarded fixed target")
elseif(H1_BUILD_PROFILE STREQUAL "session-v2-source-fault")
    if(NOT EXISTS "${H1_LOCAL_BOARD_CONFIG}")
        message(FATAL_ERROR "session-v2-source-fault requires ${H1_LOCAL_BOARD_CONFIG}")
    endif()
    list(APPEND SDKCONFIG_DEFAULTS "${CMAKE_CURRENT_LIST_DIR}/session-v2-source-fault.defaults")
    message(STATUS "Cansim gateway profile: startup Source-fault diagnostic test; no application CAN TX")
elseif(H1_BUILD_PROFILE STREQUAL "session-v2-source-fault-marker")
    if(NOT EXISTS "${H1_LOCAL_BOARD_CONFIG}")
        message(FATAL_ERROR "session-v2-source-fault-marker requires ${H1_LOCAL_BOARD_CONFIG}")
    endif()
    list(APPEND SDKCONFIG_DEFAULTS "${CMAKE_CURRENT_LIST_DIR}/session-v2-source-fault-marker.defaults")
    message(STATUS "Cansim gateway profile: Source fault with GPIO25 stage markers; no application CAN TX")
elseif(H1_BUILD_PROFILE STREQUAL "session-v2-runtime-marker")
    if(NOT EXISTS "${H1_LOCAL_BOARD_CONFIG}")
        message(FATAL_ERROR "session-v2-runtime-marker requires ${H1_LOCAL_BOARD_CONFIG}")
    endif()
    list(APPEND SDKCONFIG_DEFAULTS "${CMAKE_CURRENT_LIST_DIR}/session-v2-runtime-marker.defaults")
    message(STATUS "Cansim gateway profile: normal guarded behavior plus GPIO25 runtime progress")
elseif(H1_BUILD_PROFILE STREQUAL "fault-bench")
    if(NOT EXISTS "${H1_LOCAL_BOARD_CONFIG}")
        message(FATAL_ERROR "H1 fault-bench profile requires ${H1_LOCAL_BOARD_CONFIG}")
    endif()
    list(APPEND SDKCONFIG_DEFAULTS "${CMAKE_CURRENT_LIST_DIR}/h1-fault-bench.defaults")
    message(STATUS "Cansim H1 gateway profile: bounded serial fault (isolated bench only)")
else()
    message(FATAL_ERROR "unsupported H1_BUILD_PROFILE; select one of the documented profiles")
endif()

if("$ENV{IDF_PATH}" STREQUAL "")
    message(FATAL_ERROR "H1 gateway requires IDF_PATH to point at pinned ESP-IDF")
endif()

file(
    STRINGS "${CMAKE_CURRENT_LIST_DIR}/idf-version.txt"
    H1_IDF_REVISION_LINE
    REGEX "^ESP-IDF revision: [0-9a-f]+$"
)
string(REGEX REPLACE "^ESP-IDF revision: " "" H1_REQUIRED_IDF_REVISION "${H1_IDF_REVISION_LINE}")
if(H1_REQUIRED_IDF_REVISION STREQUAL "")
    message(FATAL_ERROR "could not read the required ESP-IDF revision from idf-version.txt")
endif()
find_program(H1_GIT_EXECUTABLE NAMES git)
if(NOT H1_GIT_EXECUTABLE)
    message(FATAL_ERROR "H1 gateway requires Git to verify the pinned ESP-IDF checkout")
endif()
execute_process(
    COMMAND "${H1_GIT_EXECUTABLE}" -C "$ENV{IDF_PATH}" rev-parse HEAD
    RESULT_VARIABLE H1_IDF_REVISION_RESULT
    OUTPUT_VARIABLE H1_ACTUAL_IDF_REVISION
    OUTPUT_STRIP_TRAILING_WHITESPACE
    ERROR_VARIABLE H1_IDF_REVISION_ERROR
)
if(NOT H1_IDF_REVISION_RESULT EQUAL 0)
    message(FATAL_ERROR "could not read ESP-IDF revision at $ENV{IDF_PATH}: ${H1_IDF_REVISION_ERROR}")
endif()
if(NOT "${H1_ACTUAL_IDF_REVISION}" STREQUAL "${H1_REQUIRED_IDF_REVISION}")
    message(FATAL_ERROR
        "H1 gateway requires ESP-IDF revision ${H1_REQUIRED_IDF_REVISION}, but IDF_PATH resolves "
        "to ${H1_ACTUAL_IDF_REVISION}. See idf-version.txt."
    )
endif()

include($ENV{IDF_PATH}/tools/cmake/project.cmake)
project(cansim_h1_gateway)

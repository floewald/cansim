cmake_minimum_required(VERSION 3.16)

set(
    H0_BUILD_PROFILE "safe" CACHE STRING
    "H0 profile: safe (no TWAI startup) or physical (D4-verified board only)"
)
set_property(CACHE H0_BUILD_PROFILE PROPERTY STRINGS safe physical)

set(H0_LOCAL_BOARD_CONFIG "${CMAKE_CURRENT_LIST_DIR}/main/h0_board_config.local.h")
# A local physical capability file appearing after configuration must trigger a
# fresh profile check rather than changing a previously-safe build silently.
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${H0_LOCAL_BOARD_CONFIG}")

set(SDKCONFIG_DEFAULTS "${CMAKE_CURRENT_LIST_DIR}/sdkconfig.defaults")
# Keep each ignored profile's generated SDK configuration beside its build
# output. A physical-profile default must never be inherited from a safe build.
set(SDKCONFIG "${CMAKE_BINARY_DIR}/sdkconfig")
if(H0_BUILD_PROFILE STREQUAL "safe")
    if(EXISTS "${H0_LOCAL_BOARD_CONFIG}")
        message(FATAL_ERROR
            "H0 safe profile refuses a local physical board configuration. "
            "Use a separate -B build-physical-* directory with "
            "-D H0_BUILD_PROFILE=physical after D4, or remove the local file."
        )
    endif()
    message(STATUS "Cansim H0 profile: safe (TWAI startup disabled)")
elseif(H0_BUILD_PROFILE STREQUAL "physical")
    if(NOT EXISTS "${H0_LOCAL_BOARD_CONFIG}")
        message(FATAL_ERROR
            "H0 physical profile requires the ignored D4 board configuration: "
            "${H0_LOCAL_BOARD_CONFIG}"
        )
    endif()
    list(APPEND SDKCONFIG_DEFAULTS "${CMAKE_CURRENT_LIST_DIR}/h0-physical.defaults")
    message(STATUS "Cansim H0 profile: physical (local D4 board configuration enabled)")
else()
    message(FATAL_ERROR
        "H0_BUILD_PROFILE must be 'safe' or 'physical', not '${H0_BUILD_PROFILE}'"
    )
endif()

if("$ENV{IDF_PATH}" STREQUAL "")
    message(FATAL_ERROR "H0 requires IDF_PATH to point at the pinned ESP-IDF checkout")
endif()

file(
    STRINGS "${CMAKE_CURRENT_LIST_DIR}/idf-version.txt"
    H0_IDF_REVISION_LINE
    REGEX "^ESP-IDF revision: [0-9a-f]+$"
)
string(REGEX REPLACE "^ESP-IDF revision: " "" H0_REQUIRED_IDF_REVISION "${H0_IDF_REVISION_LINE}")
if(H0_REQUIRED_IDF_REVISION STREQUAL "")
    message(FATAL_ERROR "could not read the required ESP-IDF revision from idf-version.txt")
endif()

find_program(H0_GIT_EXECUTABLE NAMES git)
if(NOT H0_GIT_EXECUTABLE)
    message(FATAL_ERROR "H0 requires Git to verify the pinned ESP-IDF checkout")
endif()

execute_process(
    COMMAND "${H0_GIT_EXECUTABLE}" -C "$ENV{IDF_PATH}" rev-parse HEAD
    RESULT_VARIABLE H0_IDF_REVISION_RESULT
    OUTPUT_VARIABLE H0_ACTUAL_IDF_REVISION
    OUTPUT_STRIP_TRAILING_WHITESPACE
    ERROR_VARIABLE H0_IDF_REVISION_ERROR
)
if(NOT H0_IDF_REVISION_RESULT EQUAL 0)
    message(FATAL_ERROR
        "could not read ESP-IDF revision at $ENV{IDF_PATH}: ${H0_IDF_REVISION_ERROR}"
    )
endif()
if(NOT "${H0_ACTUAL_IDF_REVISION}" STREQUAL "${H0_REQUIRED_IDF_REVISION}")
    message(FATAL_ERROR
        "H0 requires ESP-IDF revision ${H0_REQUIRED_IDF_REVISION}, but IDF_PATH resolves "
        "to ${H0_ACTUAL_IDF_REVISION}. See idf-version.txt."
    )
endif()

include($ENV{IDF_PATH}/tools/cmake/project.cmake)
project(cansim_h0_bringup_pingpong)

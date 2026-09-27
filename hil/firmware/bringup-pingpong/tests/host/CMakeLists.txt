cmake_minimum_required(VERSION 3.20)
project(cansim_h0_core_tests C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)

set(H0_CORE_ROOT "${CMAKE_CURRENT_LIST_DIR}/../../components/h0_core")

add_library(h0_core STATIC
    "${H0_CORE_ROOT}/src/command.c"
    "${H0_CORE_ROOT}/src/protocol.c"
    "${H0_CORE_ROOT}/src/runner.c"
)
target_include_directories(h0_core PUBLIC "${H0_CORE_ROOT}/include")
target_compile_options(h0_core PRIVATE -Wall -Wextra -Werror -pedantic)

add_executable(h0_core_tests h0_core_tests.c)
target_link_libraries(h0_core_tests PRIVATE h0_core)
target_compile_options(h0_core_tests PRIVATE -Wall -Wextra -Werror -pedantic)

enable_testing()
add_test(NAME h0_core_tests COMMAND h0_core_tests)

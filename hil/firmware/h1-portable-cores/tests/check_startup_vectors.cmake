# The regular Rust gate consumes a checked-in synthetic fixture without a C
# toolchain. The selected portable-C gate ensures it is still actual output.
execute_process(COMMAND "${PRODUCER}" ${PRODUCER_ARG}
    OUTPUT_VARIABLE actual
    ERROR_VARIABLE detail
    RESULT_VARIABLE result)
if(NOT result EQUAL 0)
    message(FATAL_ERROR "Gateway fixture producer failed: ${detail}")
endif()
file(READ "${FIXTURE}" expected)
if(NOT "${actual}" STREQUAL "${expected}")
    message(FATAL_ERROR
        "Gateway fixture differs from current producer. Regenerate and review it, then run the corresponding Rust contracts. Do not blindly update expected outcomes.")
endif()

# Compile the actual profile guard with synthetic macros; no SDK or local board.
function(check_profile name expected)
    execute_process(COMMAND "${C_COMPILER}" -std=c11 -Wall -Wextra -Werror
        -fsyntax-only "-I${PROFILE_DIRECTORY}" -DH1_BOARD_ROLE_GATEWAY=1
        ${ARGN} "${PROBE}" RESULT_VARIABLE result ERROR_VARIABLE diagnostic)
    if(expected STREQUAL "pass")
        if(NOT result EQUAL 0)
            message(FATAL_ERROR "${name}: ${diagnostic}")
        endif()
    elseif(result EQUAL 0 OR NOT diagnostic MATCHES "session.v2")
        message(FATAL_ERROR "${name}: expected profile refusal, got ${result}: ${diagnostic}")
    endif()
endfunction()
set(valid -DH1_EXPECT_SESSION_V2_RX_PROFILE=1 -DCONFIG_CANSIM_SESSION_V2_RX_PROFILE=1
    -DCONFIG_CANSIM_H1_PHYSICAL_PROFILE=1 -DH1_BOARD_ROLE=1)
check_profile(default pass)
check_profile(v2 pass ${valid})
check_profile(no_expected fail -DCONFIG_CANSIM_SESSION_V2_RX_PROFILE=1
    -DCONFIG_CANSIM_H1_PHYSICAL_PROFILE=1 -DH1_BOARD_ROLE=1)
check_profile(no_config fail -DH1_EXPECT_SESSION_V2_RX_PROFILE=1)
check_profile(no_physical fail -DH1_EXPECT_SESSION_V2_RX_PROFILE=1
    -DCONFIG_CANSIM_SESSION_V2_RX_PROFILE=1 -DH1_BOARD_ROLE=1)
check_profile(wrong_role fail -DH1_EXPECT_SESSION_V2_RX_PROFILE=1
    -DCONFIG_CANSIM_SESSION_V2_RX_PROFILE=1 -DCONFIG_CANSIM_H1_PHYSICAL_PROFILE=1 -DH1_BOARD_ROLE=2)
check_profile(h2 fail ${valid} -DCONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE=1)
check_profile(fault fail ${valid} -DCONFIG_CANSIM_H1_FAULT_BENCH_PROFILE=1)
set(guarded -DH1_EXPECT_SESSION_V2_GUARDED_PROFILE=1 -DCONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE=1
    -DCONFIG_CANSIM_H1_PHYSICAL_PROFILE=1 -DH1_BOARD_ROLE=1)
check_profile(guarded pass ${guarded})
check_profile(guarded_no_expected fail -DCONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE=1
    -DCONFIG_CANSIM_H1_PHYSICAL_PROFILE=1 -DH1_BOARD_ROLE=1)
check_profile(guarded_no_config fail -DH1_EXPECT_SESSION_V2_GUARDED_PROFILE=1)
check_profile(guarded_no_physical fail -DH1_EXPECT_SESSION_V2_GUARDED_PROFILE=1
    -DCONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE=1 -DH1_BOARD_ROLE=1)
check_profile(guarded_wrong_role fail -DH1_EXPECT_SESSION_V2_GUARDED_PROFILE=1
    -DCONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE=1 -DCONFIG_CANSIM_H1_PHYSICAL_PROFILE=1 -DH1_BOARD_ROLE=2)
check_profile(guarded_rx fail ${guarded} ${valid})
check_profile(guarded_h2 fail ${guarded} -DCONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE=1)
check_profile(guarded_fault fail ${guarded} -DCONFIG_CANSIM_H1_FAULT_BENCH_PROFILE=1)
check_profile(guarded_wrong_expectation fail ${valid} -DH1_EXPECT_SESSION_V2_GUARDED_PROFILE=1)
set(source_fault ${guarded} -DH1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE=1
    -DCONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_PROFILE=1)
check_profile(source_fault pass ${source_fault})
check_profile(source_fault_missing_expectation fail ${guarded}
    -DCONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_PROFILE=1)
check_profile(source_fault_missing_config fail ${guarded}
    -DH1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE=1)
check_profile(source_fault_without_guarded fail
    -DH1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE=1 -DCONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_PROFILE=1)
check_profile(source_fault_rx fail ${source_fault} ${valid})
check_profile(source_fault_h2 fail ${source_fault} -DCONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE=1)
check_profile(source_fault_legacy_fault fail ${source_fault} -DCONFIG_CANSIM_H1_FAULT_BENCH_PROFILE=1)
check_profile(source_fault_wrong_role fail
    -DH1_EXPECT_SESSION_V2_GUARDED_PROFILE=1 -DCONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE=1
    -DCONFIG_CANSIM_H1_PHYSICAL_PROFILE=1 -DH1_BOARD_ROLE=2
    -DH1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE=1 -DCONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_PROFILE=1)

#ifndef CANSIM_SESSION_V2_PROFILE_H
#define CANSIM_SESSION_V2_PROFILE_H
/* Independent of Kconfig dependencies: cached/forced configurations must not
 * silently build another protocol under a session-v2 image manifest. */
#if defined(H1_EXPECT_SESSION_V2_RUNTIME_MARKER) && (!CONFIG_CANSIM_SESSION_V2_RUNTIME_MARKER || !defined(H1_EXPECT_SESSION_V2_GUARDED_PROFILE) || !CONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE || CONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_PROFILE || CONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_MARKER || defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE) || defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER))
#error "session-v2 runtime marker requires its own normal guarded image; no Source-fault injection"
#endif
#if CONFIG_CANSIM_SESSION_V2_RUNTIME_MARKER && !defined(H1_EXPECT_SESSION_V2_RUNTIME_MARKER)
#error "session-v2 runtime marker configuration cannot enter another image"
#endif
#if defined(H1_EXPECT_SESSION_V2_RUNTIME_MARKER) && (H1_TWAI_TX_GPIO == 25 || H1_TWAI_RX_GPIO == 25)
#error "session-v2 runtime marker conflicts with a configured CAN pin"
#endif
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER) && (!CONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_MARKER || !defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE) || !CONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_PROFILE)
#error "session-v2 GPIO25 marker requires its separate source-fault test image"
#endif
#if CONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_MARKER && !defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
#error "session-v2 GPIO25 marker configuration cannot enter another image"
#endif
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER) && (H1_TWAI_TX_GPIO == 25 || H1_TWAI_RX_GPIO == 25)
#error "session-v2 GPIO25 marker conflicts with a configured CAN pin"
#endif
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE) && (!CONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_PROFILE || !CONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE || !defined(H1_EXPECT_SESSION_V2_GUARDED_PROFILE))
#error "session-v2 source fault requires its explicit guarded test configuration"
#endif
#if CONFIG_CANSIM_SESSION_V2_SOURCE_FAULT_PROFILE && !defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_PROFILE)
#error "session-v2 source fault configuration cannot enter another image"
#endif
#if defined(H1_EXPECT_SESSION_V2_RX_PROFILE) && !CONFIG_CANSIM_SESSION_V2_RX_PROFILE
#error "session-v2-rx build requires its matching protocol configuration"
#endif
#if defined(H1_EXPECT_SESSION_V2_GUARDED_PROFILE) && !CONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE
#error "session-v2-guarded build requires its matching protocol configuration"
#endif
#if CONFIG_CANSIM_SESSION_V2_RX_PROFILE
#if !defined(H1_EXPECT_SESSION_V2_RX_PROFILE) || CONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE || !CONFIG_CANSIM_H1_PHYSICAL_PROFILE || CONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE || CONFIG_CANSIM_H1_FAULT_BENCH_PROFILE || H1_BOARD_ROLE != H1_BOARD_ROLE_GATEWAY
#error "session v2 RX requires its explicit gateway-only physical build; no H2/fault mixing"
#endif
#endif
#if CONFIG_CANSIM_SESSION_V2_GUARDED_PROFILE
#if !defined(H1_EXPECT_SESSION_V2_GUARDED_PROFILE) || CONFIG_CANSIM_SESSION_V2_RX_PROFILE || !CONFIG_CANSIM_H1_PHYSICAL_PROFILE || CONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE || CONFIG_CANSIM_H1_FAULT_BENCH_PROFILE || H1_BOARD_ROLE != H1_BOARD_ROLE_GATEWAY
#error "session-v2 guarded requires its explicit gateway-only physical build; no RX/H2/fault mixing"
#endif
#endif
#endif

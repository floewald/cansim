#ifndef CANSIM_H0_BOARD_CONFIG_H
#define CANSIM_H0_BOARD_CONFIG_H

#include "sdkconfig.h"

/*
 * This tracked default is deliberately safe: it prevents TWAI installation and
 * thus all application CAN traffic. Do not edit it for a physical run.
 *
 * After D4 is complete, copy h0_board_config.local.h.example to the ignored
 * h0_board_config.local.h, fill in observed role/pins there, and build with
 * the explicit project-level physical profile.
 */
#define H0_BOARD_ROLE_BENCH_PING 1
#define H0_BOARD_ROLE_BENCH_PONG 2

#if CONFIG_CANSIM_H0_PHYSICAL_PROFILE
#include "h0_board_config.local.h"
#endif

#ifndef H0_BOARD_WIRING_VERIFIED
#define H0_BOARD_WIRING_VERIFIED 0
#endif

#if H0_BOARD_WIRING_VERIFIED != 0 && H0_BOARD_WIRING_VERIFIED != 1
#error "H0_BOARD_WIRING_VERIFIED must be 0 or 1"
#endif

#if H0_BOARD_WIRING_VERIFIED
#ifndef H0_BOARD_ROLE
#error "Verified H0 board configuration must declare H0_BOARD_ROLE"
#endif
#ifndef H0_TWAI_TX_GPIO
#error "Verified H0 board configuration must declare H0_TWAI_TX_GPIO"
#endif
#ifndef H0_TWAI_RX_GPIO
#error "Verified H0 board configuration must declare H0_TWAI_RX_GPIO"
#endif
#if H0_BOARD_ROLE != H0_BOARD_ROLE_BENCH_PING && \
    H0_BOARD_ROLE != H0_BOARD_ROLE_BENCH_PONG
#error "H0_BOARD_ROLE must be BenchPing or BenchPong"
#endif
#if H0_TWAI_TX_GPIO < 0 || H0_TWAI_RX_GPIO < 0 || \
    H0_TWAI_TX_GPIO == H0_TWAI_RX_GPIO
#error "Verified H0 TWAI GPIOs must be distinct non-negative values"
#endif
#else
/*
 * The safe profile still compiles the physical application functions, so
 * FreeRTOS/TWAI integration is checked without making their runtime branch
 * reachable. These placeholders never reach h0_twai_install_and_start().
 */
#ifndef H0_BOARD_ROLE
#define H0_BOARD_ROLE H0_BOARD_ROLE_BENCH_PING
#endif
#ifndef H0_TWAI_TX_GPIO
#define H0_TWAI_TX_GPIO (-1)
#endif
#ifndef H0_TWAI_RX_GPIO
#define H0_TWAI_RX_GPIO (-1)
#endif
#endif

#endif

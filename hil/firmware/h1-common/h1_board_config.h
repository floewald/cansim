#ifndef CANSIM_H1_BOARD_CONFIG_H
#define CANSIM_H1_BOARD_CONFIG_H

#include "sdkconfig.h"

/*
 * The H1 images share one ignored, observed-board configuration.  The local
 * file deliberately names one board role at a time: build and flash the
 * gateway, then change the local role before building the motor ECU.  This is
 * less convenient than silently guessing, but prevents a board image from
 * being built for an unknown physical role.
 */
#define H1_BOARD_ROLE_GATEWAY 1
#define H1_BOARD_ROLE_MOTOR_ECU 2

#if CONFIG_CANSIM_H1_PHYSICAL_PROFILE
#include "h1_board_config.local.h"
#endif

#ifndef H1_BOARD_WIRING_VERIFIED
#define H1_BOARD_WIRING_VERIFIED 0
#endif

#if H1_BOARD_WIRING_VERIFIED != 0 && H1_BOARD_WIRING_VERIFIED != 1
#error "H1_BOARD_WIRING_VERIFIED must be 0 or 1"
#endif

#if H1_BOARD_WIRING_VERIFIED
#ifndef H1_BOARD_ROLE
#error "Verified H1 configuration must declare H1_BOARD_ROLE"
#endif
#ifndef H1_TWAI_TX_GPIO
#error "Verified H1 configuration must declare H1_TWAI_TX_GPIO"
#endif
#ifndef H1_TWAI_RX_GPIO
#error "Verified H1 configuration must declare H1_TWAI_RX_GPIO"
#endif
#if H1_BOARD_ROLE != H1_BOARD_ROLE_GATEWAY && \
    H1_BOARD_ROLE != H1_BOARD_ROLE_MOTOR_ECU
#error "H1_BOARD_ROLE must be gateway or motor ECU"
#endif
#if H1_TWAI_TX_GPIO < 0 || H1_TWAI_RX_GPIO < 0 || \
    H1_TWAI_TX_GPIO == H1_TWAI_RX_GPIO
#error "Verified H1 TWAI GPIOs must be distinct non-negative values"
#endif
#else
/* Safe builds compile the adapters but never start a controller. */
#ifndef H1_BOARD_ROLE
#define H1_BOARD_ROLE H1_BOARD_ROLE_GATEWAY
#endif
#ifndef H1_TWAI_TX_GPIO
#define H1_TWAI_TX_GPIO (-1)
#endif
#ifndef H1_TWAI_RX_GPIO
#define H1_TWAI_RX_GPIO (-1)
#endif
#endif

#endif

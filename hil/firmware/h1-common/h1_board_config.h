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

/* Servo output is a separate optional physical motor-ECU decision. */
#ifndef H1_SERVO_ENABLED
#define H1_SERVO_ENABLED 0
#endif

#if H1_SERVO_ENABLED != 0 && H1_SERVO_ENABLED != 1
#error "H1_SERVO_ENABLED must be 0 or 1"
#endif

#if H1_SERVO_ENABLED
#if !CONFIG_CANSIM_H1_PHYSICAL_PROFILE || !H1_BOARD_WIRING_VERIFIED || \
    H1_BOARD_ROLE != H1_BOARD_ROLE_MOTOR_ECU
#error "Servo output requires the verified physical motor-ECU role"
#endif
#if !defined(H1_SERVO_EXTERNAL_POWER_VERIFIED) || H1_SERVO_EXTERNAL_POWER_VERIFIED != 1
#error "Servo output requires H1_SERVO_EXTERNAL_POWER_VERIFIED 1"
#endif
#if !defined(H1_SERVO_PINOUT_VERIFIED) || H1_SERVO_PINOUT_VERIFIED != 1
#error "Servo output requires H1_SERVO_PINOUT_VERIFIED 1"
#endif
#ifndef H1_SERVO_GPIO
#error "Servo output requires an explicit H1_SERVO_GPIO"
#elif H1_SERVO_GPIO != 18 && H1_SERVO_GPIO != 19 && H1_SERVO_GPIO != 23 && \
      H1_SERVO_GPIO != 25 && H1_SERVO_GPIO != 26 && H1_SERVO_GPIO != 27 && \
      H1_SERVO_GPIO != 32 && H1_SERVO_GPIO != 33
#error "H1_SERVO_GPIO must be an allowed free output pin: 18,19,23,25,26,27,32,33"
#elif H1_SERVO_GPIO == H1_TWAI_TX_GPIO || H1_SERVO_GPIO == H1_TWAI_RX_GPIO
#error "H1_SERVO_GPIO must not overlap the configured CAN GPIOs"
#endif
#else
#ifndef H1_SERVO_GPIO
#define H1_SERVO_GPIO (-1)
#endif
#endif

/* A fault experiment is a separate test image, never a normal-image setting.
 * UART damage and silent status are forbidden with actuators or H2 commands. */
#ifndef H1_EXPECT_FAULT_BENCH_PROFILE
#define H1_EXPECT_FAULT_BENCH_PROFILE 0
#endif
#if H1_EXPECT_FAULT_BENCH_PROFILE && !CONFIG_CANSIM_H1_FAULT_BENCH_PROFILE
#error "Selected fault-bench build requires its generated fault configuration"
#endif
#if CONFIG_CANSIM_H1_FAULT_BENCH_PROFILE
#if !H1_EXPECT_FAULT_BENCH_PROFILE
#error "Fault configuration requires the separate fault-bench build profile"
#endif
#define H1_FAULT_BENCH_ENABLED 1
#if !CONFIG_CANSIM_H1_PHYSICAL_PROFILE || !H1_BOARD_WIRING_VERIFIED
#error "Fault bench requires verified isolated physical configuration"
#endif
#if CONFIG_CANSIM_H2_PHYSICAL_TX_PROFILE
#error "Fault bench forbids H2 gateway CAN commands"
#endif
#if H1_SERVO_ENABLED
#error "Fault bench forbids servo output"
#endif
#else
#define H1_FAULT_BENCH_ENABLED 0
#endif

#endif

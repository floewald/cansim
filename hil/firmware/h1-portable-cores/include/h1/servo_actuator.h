#ifndef CANSIM_H1_SERVO_ACTUATOR_H
#define CANSIM_H1_SERVO_ACTUATOR_H

#include <stdint.h>

enum {
    H1_SERVO_REFRESH_HZ = 50,
    H1_SERVO_PERIOD_US = 20000,
    H1_SERVO_MIN_PULSE_US = 900,
    H1_SERVO_MAX_PULSE_US = 2100,
};

/*
 * Pure SM-S2309S mapping for motor-target-v1 ticks: 0 -> 900 us,
 * 500 -> 1500 us, 1000 -> 2100 us. Larger targets clamp at 1000.
 * Linear interpolation rounds to the nearest whole microsecond (half up).
 * This computes a pulse width only; it does not enable or drive PWM.
 */
uint16_t h1_servo_target_to_pulse_us(uint16_t target_ticks);

#endif

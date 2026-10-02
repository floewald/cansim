#include "h1/servo_actuator.h"

#include "h1/motor_ecu.h"

uint16_t h1_servo_target_to_pulse_us(uint16_t target_ticks) {
    const uint32_t maximum_target = H1_MOTOR_MAX_POSITION_TICKS;
    const uint32_t pulse_span = H1_SERVO_MAX_PULSE_US - H1_SERVO_MIN_PULSE_US;
    const uint32_t bounded_target = target_ticks > maximum_target ? maximum_target : target_ticks;

    return (uint16_t)(H1_SERVO_MIN_PULSE_US +
                      (bounded_target * pulse_span + maximum_target / 2U) / maximum_target);
}

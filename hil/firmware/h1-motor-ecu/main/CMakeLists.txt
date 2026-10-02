idf_component_register(
    SRCS
        "app_main.c"
        "h1_motor_twai_espidf.c"
        "h1_motor_servo_espidf.c"
        "../../h1-portable-cores/src/motor_ecu.c"
        "../../h1-portable-cores/src/servo_actuator.c"
        "../../h1-portable-cores/src/servo_policy.c"
    INCLUDE_DIRS
        "."
        "../../h1-portable-cores/include"
        "../../h1-common"
    REQUIRES driver esp_timer esp_driver_ledc
)

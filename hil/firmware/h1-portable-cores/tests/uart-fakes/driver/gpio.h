#ifndef CANSIM_UART_TEST_GPIO_H
#define CANSIM_UART_TEST_GPIO_H
#include "esp_err.h"
#include <stdint.h>
enum { GPIO_NUM_1 = 1, GPIO_NUM_3 = 3, GPIO_NUM_25 = 25,
       GPIO_MODE_OUTPUT = 1, GPIO_PULLUP_DISABLE = 0, GPIO_PULLDOWN_DISABLE = 0,
       GPIO_INTR_DISABLE = 0 };
typedef struct { uint64_t pin_bit_mask; int mode, pull_up_en, pull_down_en, intr_type; } gpio_config_t;
esp_err_t gpio_config(const gpio_config_t *);
esp_err_t gpio_set_level(int, uint32_t);
#endif

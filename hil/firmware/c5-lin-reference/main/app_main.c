#include "lin.h"
/* Debugger-readable self-check. Default build performs no interface setup. */
volatile unsigned c5_lin_role = LIN_ROLE;
volatile lin_result c5_lin_self_check;
#ifdef C5_LIN_MONITOR
void c5_lin_monitor(void);
#endif
void app_main(void) {
    const uint8_t response[] = {0x4a, 0x55, 0x93, 0xe5, 0x96};
    c5_lin_self_check = lin_validate(lin_pid(0x10), response, sizeof(response));
#ifdef C5_LIN_MONITOR
    c5_lin_monitor();
#endif
}

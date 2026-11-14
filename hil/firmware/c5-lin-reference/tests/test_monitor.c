#include <assert.h>
#include <string.h>
#define C5_LIN_RX_GPIO 1
#define C5_LIN_BAUD 19200
#include "../main/monitor.c"
static int step;
static int fail_install;
esp_err_t uart_param_config(int port, const uart_config_t *c) { assert(port == 1 && c->baud_rate == 19200); return 0; }
esp_err_t uart_set_pin(int p, int tx, int rx, int rts, int cts) { assert(p == 1 && tx == -1 && rx == 1 && rts == -1 && cts == -1); return 0; }
esp_err_t uart_driver_install(int p, int rx, int tx, int n, void *q, int flags) { (void)q; assert(p == 1 && rx == 1024 && tx == 0 && n == 32 && flags == 0); return fail_install ? 7 : 0; }
int uart_read_bytes(int p, void *dst, unsigned count, int wait) { assert(p == 1 && count == 7 && wait == 0); const unsigned char data[] = {0x55,0x50,0x4a,0x55,0x93,0xe5,0x96}; memcpy(dst, data, 7); return 7; }
esp_err_t uart_driver_delete(int p) { assert(p == 1); return 0; }
unsigned xTaskGetTickCount(void) { return 0; }
int xQueueReceive(QueueHandle_t q, void *out, unsigned ticks) { (void)q; assert(ticks == 1000); uart_event_t *e = out; if (step == 0) { e->type = UART_BREAK; e->size = 0; } else if (step == 1) { e->type = UART_DATA; e->size = 7; } else return 0; ++step; return 1; }
int main(void) { c5_lin_monitor(); assert(c5_lin_capture.phase == 4 && c5_lin_capture.stored == 2); assert(c5_lin_capture.records[0].type == UART_BREAK); assert(c5_lin_capture.records[1].retained == 7 && c5_lin_capture.records[1].bytes[6] == 0x96); assert(c5_lin_capture.discarded_bytes == 0 && c5_lin_capture.short_reads == 0);
    memset((void *)&c5_lin_capture, 0, sizeof(c5_lin_capture));
    fail_install = 1;
    c5_lin_monitor();
    assert(c5_lin_capture.phase == 1 && c5_lin_capture.error == 7);
}

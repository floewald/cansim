"""Execute the actual bench worker against SDK types and deterministic platform fakes."""
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import tempfile
P=Path(__file__).resolve().parents[2]
spec=importlib.util.spec_from_file_location('monitor_tests',P/'main/tests/test_monitor.py')
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
H=dict(m.PLATFORM_HEADERS)
H.update({
'esp_err.h': '#pragma once\n#include <assert.h>\ntypedef int esp_err_t;\n#define ESP_OK 0\n#define ESP_FAIL -1\n#define ESP_ERROR_CHECK(x) assert((x)==0)\n',
'esp_app_desc.h':'#pragma once\n#include <stdint.h>\ntypedef struct {uint8_t app_elf_sha256[32];} esp_app_desc_t;\nconst esp_app_desc_t *esp_app_get_description(void);\n',
'esp_mac.h':'#include <stdint.h>\n#define ESP_MAC_WIFI_STA 0\nint esp_read_mac(uint8_t *,int);\n',
'esp_random.h':'#include <stdint.h>\nuint32_t esp_random(void);\n',
'esp_system.h':'int esp_reset_reason(void);\n',
'esp_timer.h':'#include <stdint.h>\nint64_t esp_timer_get_time(void);\n',
'driver/uart.h':'''#pragma once
#include <stddef.h>
typedef struct {int baud_rate,data_bits,parity,stop_bits,flow_ctrl,source_clk;} uart_config_t;
#define UART_NUM_0 0
#define UART_DATA_8_BITS 8
#define UART_PARITY_DISABLE 0
#define UART_STOP_BITS_1 1
#define UART_HW_FLOWCTRL_DISABLE 0
#define UART_SCLK_DEFAULT 0
#define UART_PIN_NO_CHANGE -1
int uart_param_config(int,const uart_config_t *);
int uart_set_pin(int,int,int,int,int);
int uart_driver_install(int,int,int,int,void*,int);
int uart_tx_chars(int,const char*,unsigned);
int uart_read_bytes(int,void*,unsigned,unsigned);
''',
'freertos/FreeRTOS.h':'''#pragma once
#include <assert.h>
typedef int BaseType_t;
#define pdTRUE 1
#define pdFALSE 0
#define pdPASS 1
#define portMAX_DELAY 0xffffffffu
#define pdMS_TO_TICKS(x) (x)
''',
'freertos/queue.h':'''#pragma once
#include "FreeRTOS.h"
typedef void *QueueHandle_t;
QueueHandle_t xQueueCreate(unsigned,unsigned);
int xQueueReceive(QueueHandle_t,void*,unsigned);
int xQueuePeek(QueueHandle_t,void*,unsigned);
int xQueueOverwrite(QueueHandle_t,const void*);
int xQueueSend(QueueHandle_t,const void*,unsigned);
int xQueueSendFromISR(QueueHandle_t,const void*,BaseType_t*);
''',
'freertos/task.h':'''#pragma once
void vTaskDelay(unsigned);
void vTaskDelete(void*);
void vTaskPrioritySet(void*,unsigned);
int xTaskCreate(void(*)(void*),const char*,unsigned,void*,unsigned,void*);
'''
})
def main():
    import argparse
    a=argparse.ArgumentParser();a.add_argument('--sdk',required=True,type=Path);sdk=a.parse_args().sdk
    with tempfile.TemporaryDirectory() as tmp:
        d=Path(tmp)
        for name,body in H.items():
            f=d/name;f.parent.mkdir(parents=True,exist_ok=True);f.write_text(body)
        for role in (0,1):
            binary=d/f'worker-{role}'
            subprocess.run(['cc','-std=gnu11','-Wall','-Wextra','-Werror','-Wno-unused-parameter','-fsanitize=address,undefined',f'-DC5_REFERENCE_GATEWAY={role}',
                '-I',str(d),'-I',str(P/'bench'),'-I',str(P/'active'),'-I',str(P/'core'),
                '-I',str(sdk/'components/esp_driver_twai/include'),'-I',str(sdk/'components/hal/include'),
                str(P/'bench/tests/firmware_test.c'),str(P/'bench/protocol.c'),str(P/'active/policy.c'),str(P/'core/c5_fd.c'),'-o',str(binary)],check=True)
            for case in ('success','late-enable','enable-fail','tx-fail','stop-fail','rx-overflow','wrong-frame'):
                r=subprocess.run([binary,case],check=True,capture_output=True,text=True)
                status=json.loads(r.stdout)
                assert status['protocol']==1 and status['role']==('gateway' if role else 'ecu')
                if case=='success': assert status['admitted']==status['matched']==status['tx_ok']==1 and status['phase']==3
                elif case in ('late-enable','enable-fail','wrong-frame'): assert status['admitted']==0 or (case=='wrong-frame' and role==1)
                else: assert status['phase']==4
    print('14 actual-worker scenarios pass against SDK TWAI types; JSON producer parsed')
if __name__=='__main__':main()

#include "../app_main.c"
static const char *scenario;
static uint64_t clock_ms=1000;
static snapshot_t last;
static unsigned sends,disables,delivered;
static const twai_event_callbacks_t *callbacks;
static twai_frame_t retained;
static uint8_t retained_bytes[12];
static bool is(const char *s) {return !strcmp(scenario,s);}
int64_t esp_timer_get_time(void) {return clock_ms*1000;}
void vTaskDelay(unsigned ticks) {clock_ms+=ticks; if(clock_ms>1020) atomic_store(&revoked,true);}
void vTaskDelete(void *p) {}
void vTaskPrioritySet(void *p,unsigned n) {assert(n==6);}
int xTaskCreate(void(*fn)(void*),const char*n,unsigned s,void*a,unsigned pr,void*h) {return 1;}
QueueHandle_t xQueueCreate(unsigned n,unsigned s) {return (void*)1;}
int xQueueReceive(QueueHandle_t q,void*out,unsigned ticks) {
    if(q==commands) {*(work_t*)out=(work_t){.command={.kind=BENCH_PREP,.sequence=123,.value=677},.start=1000};return 1;}
    if(q==receives && delivered<2 && (!C5_REFERENCE_GATEWAY || sends)) {
        c5_fd_gateway_t g={.mode=C5_EXCHANGE}; c5_fd_ecu_t e={.mode=C5_EXCHANGE};
        c5_fd_frame_t request; assert(c5_fd_gateway_request(&g,123,677,&request));
        if(C5_REFERENCE_GATEWAY) assert(c5_fd_ecu_reply(&e,&request,out)); else *(c5_fd_frame_t*)out=request;
        if(is("wrong-frame")) ((c5_fd_frame_t*)out)->brs=false;
        delivered++;return 1;
    }
    return 0;
}
int xQueuePeek(QueueHandle_t q,void*out,unsigned t) {*(snapshot_t*)out=last;return 1;}
int xQueueOverwrite(QueueHandle_t q,const void*in) {last=*(const snapshot_t*)in;return 1;}
int xQueueSend(QueueHandle_t q,const void*p,unsigned t) {return 1;}
int xQueueSendFromISR(QueueHandle_t q,const void*p,BaseType_t*w) {return 1;}
esp_err_t twai_new_node_onchip(const twai_onchip_node_config_t*c,twai_node_handle_t*n) {
    assert(c->io_cfg.tx==4 && c->io_cfg.rx==5 && c->bit_timing.bitrate==500000 && c->data_timing.bitrate==2000000);
    assert(c->fail_retry_cnt==0 && !c->flags.enable_loopback && !c->flags.enable_self_test && !c->flags.enable_listen_only);
    *n=(void*)1;return 0;
}
esp_err_t twai_node_config_mask_filter(twai_node_handle_t n,uint8_t i,const twai_mask_filter_config_t*f) {return 0;}
esp_err_t twai_node_register_event_callbacks(twai_node_handle_t n,const twai_event_callbacks_t*c,void*v) {callbacks=c;return 0;}
esp_err_t twai_node_enable(twai_node_handle_t n) {
    if(is("late-enable")) clock_ms=6000;
    if(is("rx-overflow")) atomic_store(&rx_dropped,1);
    return is("enable-fail")?7:0;
}
esp_err_t twai_node_disable(twai_node_handle_t n) {
    disables++;
    if(sends) assert(!memcmp(retained.buffer,retained_bytes,12));
    return is("stop-fail")?9:0;
}
esp_err_t twai_node_transmit(twai_node_handle_t n,const twai_frame_t*f,int timeout) {
    sends++;assert(sends==1 && timeout==0 && f->header.fdf && f->header.brs && f->header.dlc==9 && f->buffer_len==12);
    retained=*f;memcpy(retained_bytes,f->buffer,12);
    twai_tx_done_event_data_t e={.is_tx_success=!is("tx-fail")}; callbacks->on_tx_done(n,&e,NULL);
    return 0;
}
esp_err_t twai_node_receive_from_isr(twai_node_handle_t n,twai_frame_t*f) {return 1;}
int esp_read_mac(uint8_t*m,int i) {memset(m,1,6);return 0;}
const esp_app_desc_t *esp_app_get_description(void) {static esp_app_desc_t a;return &a;}
uint32_t esp_random(void) {return 42;}
int esp_reset_reason(void) {return 1;}
int uart_param_config(int n,const uart_config_t*c) {return 0;}
int uart_set_pin(int a,int b,int c,int d,int e) {return 0;}
int uart_driver_install(int a,int b,int c,int d,void*e,int f) {return 0;}
int uart_tx_chars(int n,const char*s,unsigned l) {fwrite(s,1,l,stdout);return l;}
int uart_read_bytes(int n,void*p,unsigned l,unsigned t) {return 0;}
int main(int argc,char**argv) {
    assert(argc==2);scenario=argv[1];
    commands=(void*)1;receives=(void*)2;snapshots=(void*)3;
    atomic_store(&go,true);boot=42;
    worker(NULL);
    assert(sends<=1 && disables<=1 && atomic_load(&revoked));
    if(is("enable-fail")||is("late-enable")) assert(!sends);
    output("STATUS",true);
    return 0;
}

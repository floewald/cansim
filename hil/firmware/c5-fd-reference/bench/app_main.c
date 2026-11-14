/* Isolated, synthetic one-exchange bench profile. CAN is inactive at boot. */
#include <inttypes.h>
#include <stdio.h>
#include <string.h>
#include <stdatomic.h>
#include "protocol.h"
#include "policy.h"
#include "driver/uart.h"
#include "esp_app_desc.h"
#include "esp_mac.h"
#include "esp_random.h"
#include "esp_system.h"
#include "esp_timer.h"
#include "esp_twai.h"
#include "esp_twai_onchip.h"
#include "freertos/FreeRTOS.h"
#include "freertos/queue.h"
#include "freertos/task.h"

enum { IDLE, STARTING, READY, CLOSED, FAULT };
typedef struct { int phase, error, close_error; unsigned admitted, matched; } snapshot_t;
typedef struct { bench_command_t command; uint64_t start; } work_t;
static QueueHandle_t commands, receives, snapshots;
static atomic_bool revoked, go;
static atomic_uint errors, tx_done, tx_ok, rx_dropped, states;
static uint32_t boot;
static uint64_t deadline;
static uint32_t selected_sequence;
static bool used, go_used;
static uint64_t now_ms(void) { return (uint64_t)esp_timer_get_time()/1000; }
static bool expired(uint64_t end) { return atomic_load(&revoked) || now_ms() >= end; }

static bool on_rx(twai_node_handle_t node, const twai_rx_done_event_data_t *e, void *ctx) {
    (void)e; (void)ctx;
    c5_fd_frame_t f = {0};
    twai_frame_t raw = {.buffer=f.data, .buffer_len=sizeof(f.data)};
    if (twai_node_receive_from_isr(node,&raw) != ESP_OK) { atomic_fetch_add(&errors,1); return false; }
    f.id=raw.header.id; f.length=twaifd_dlc2len(raw.header.dlc);
    f.extended=raw.header.ide; f.remote=raw.header.rtr; f.fd=raw.header.fdf; f.brs=raw.header.brs;
    BaseType_t wake=pdFALSE;
    if (xQueueSendFromISR(receives,&f,&wake)!=pdTRUE) atomic_fetch_add(&rx_dropped,1);
    return wake==pdTRUE;
}
static bool on_tx(twai_node_handle_t node, const twai_tx_done_event_data_t *e, void *ctx) {
    (void)node; (void)ctx;
    atomic_fetch_add(&tx_done,1);
    if(e->is_tx_success) atomic_fetch_add(&tx_ok,1); else atomic_fetch_add(&errors,1);
    return false;
}
static bool on_error(twai_node_handle_t node, const twai_error_event_data_t *e, void *ctx) {
    (void)node; (void)e; (void)ctx; atomic_fetch_add(&errors,1); return false;
}
static bool on_state(twai_node_handle_t node, const twai_state_change_event_data_t *e, void *ctx) {
    (void)node; (void)ctx;
    atomic_fetch_or(&states,1u<<e->new_sta);
    if(e->new_sta==TWAI_ERROR_BUS_OFF) atomic_fetch_add(&errors,1);
    return false;
}
static void publish(snapshot_t *s) { xQueueOverwrite(snapshots,s); }
static void worker(void *arg) {
    (void)arg;
    work_t w;
    xQueueReceive(commands,&w,portMAX_DELAY);
    const uint64_t end=w.start+5000;
    active_session_t policy={0};
    snapshot_t s={.phase=STARTING};
    twai_node_handle_t node=NULL;
    bool enable_attempted=false;
    /* SDK keeps this frame pointer through completion. Static storage survives
       failed shutdown too; neither payload nor node is recycled in this boot. */
    static c5_fd_frame_t outgoing;
    static twai_frame_t raw;
    if (!active_arm(&policy,C5_REFERENCE_GATEWAY ? ACTIVE_GATEWAY : ACTIVE_ECU,
                    w.command.sequence,w.command.value,w.start,end) || expired(end)) goto closing;
    twai_onchip_node_config_t cfg={
        .io_cfg={.tx=4,.rx=5,.quanta_clk_out=-1,.bus_off_indicator=-1},
        .bit_timing.bitrate=500000,.data_timing.bitrate=2000000,
        .tx_queue_depth=1,.fail_retry_cnt=0,.timestamp_resolution_hz=1000000,
    };
    s.error=twai_new_node_onchip(&cfg,&node); if(s.error) goto closing;
    if(expired(end)) goto closing;
    const twai_mask_filter_config_t filter={.id=0,.mask=0};
    s.error=twai_node_config_mask_filter(node,0,&filter); if(s.error) goto closing;
    const twai_event_callbacks_t cb={.on_rx_done=on_rx,.on_tx_done=on_tx,.on_error=on_error,.on_state_change=on_state};
    s.error=twai_node_register_event_callbacks(node,&cb,NULL); if(s.error) goto closing;
    if(expired(end)) goto closing;
    /* Unbounded SDK wait: supervisor remains available unless SDK disables IRQs.
       Watchdogs remain enabled. Host timeout never claims cancellation. */
    enable_attempted=true;
    s.error=twai_node_enable(node); if(s.error) goto closing;
    if(expired(end)) goto closing;
    s.phase=READY; publish(&s);
    while(!expired(end)) {
        if(atomic_load(&errors)||atomic_load(&rx_dropped)) { s.error=ESP_FAIL; break; }
        bool send=false;
        c5_fd_frame_t incoming;
        if(C5_REFERENCE_GATEWAY && atomic_exchange(&go,false)) send=active_request(&policy,now_ms(),&outgoing);
        if(xQueueReceive(receives,&incoming,0)==pdTRUE) {
            if(C5_REFERENCE_GATEWAY) {
                if(active_accept(&policy,now_ms(),&incoming)) s.matched++;
            } else if(active_reply(&policy,now_ms(),&incoming,&outgoing)) { s.matched++; send=true; }
        }
        if(send && !expired(end) && !atomic_load(&errors) && !atomic_load(&rx_dropped)) {
            raw=(twai_frame_t){.header={.id=outgoing.id,.dlc=9,.fdf=true,.brs=true},.buffer=outgoing.data,.buffer_len=12};
            s.error=twai_node_transmit(node,&raw,0);
            if(!s.error) s.admitted++;
            publish(&s);
            if(s.error) break;
        }
        publish(&s);
        vTaskDelay(pdMS_TO_TICKS(1));
    }
closing:
    active_revoke(&policy);
    atomic_store(&revoked,true);
    if(enable_attempted) s.close_error=twai_node_disable(node);
    /* Intentionally retain node/frame/callback storage; no reuse or recovery. */
    s.phase=(s.error||s.close_error||atomic_load(&errors)||atomic_load(&rx_dropped)) ? FAULT : CLOSED;
    publish(&s);
    vTaskDelete(NULL);
}
static void output(const char *reply, bool accepted) {
    snapshot_t s={0}; xQueuePeek(snapshots,&s,0);
    uint8_t mac[6]; esp_read_mac(mac,ESP_MAC_WIFI_STA);
    const esp_app_desc_t *app=esp_app_get_description();
    char hash[65]; for(unsigned i=0;i<32;i++) snprintf(hash+2*i,3,"%02x",app->app_elf_sha256[i]);
    char line[900];
    int n=snprintf(line,sizeof(line),"{\"protocol\":1,\"reply\":\"%s\",\"accepted\":%s,\"role\":\"%s\",\"boot\":%"PRIu32",\"mac\":\"%02x%02x%02x%02x%02x%02x\",\"elf\":\"%s\",\"reset\":%d,\"tx_gpio\":4,\"rx_gpio\":5,\"nominal\":500000,\"data\":2000000,\"used\":%s,\"revoked\":%s,\"phase\":%d,\"error\":%d,\"close_error\":%d,\"admitted\":%u,\"matched\":%u,\"tx_done\":%u,\"tx_ok\":%u,\"errors\":%u,\"rx_dropped\":%u,\"states\":%u}\n",
      reply,accepted?"true":"false",C5_REFERENCE_GATEWAY?"gateway":"ecu",boot,
      mac[0],mac[1],mac[2],mac[3],mac[4],mac[5],hash,esp_reset_reason(),used?"true":"false",atomic_load(&revoked)?"true":"false",s.phase,s.error,s.close_error,s.admitted,s.matched,atomic_load(&tx_done),atomic_load(&tx_ok),atomic_load(&errors),atomic_load(&rx_dropped),atomic_load(&states));
    if(n<=0 || n>=(int)sizeof(line)) return;
    uint64_t end=now_ms()+150;
    for(int offset=0;offset<n && now_ms()<end;) {
        int sent=uart_tx_chars(UART_NUM_0,line+offset,n-offset);
        if(sent>0) offset+=sent;
        vTaskDelay(pdMS_TO_TICKS(1));
    }
}
void app_main(void) {
    /* Outrank the CAN worker so a non-critical SDK spin cannot starve expiry
       or status. IRQ-disabled SDK waits still depend on the interrupt watchdog. */
    vTaskPrioritySet(NULL,6);
    boot=esp_random(); if(!boot) boot=1;
    commands=xQueueCreate(1,sizeof(work_t)); receives=xQueueCreate(4,sizeof(c5_fd_frame_t)); snapshots=xQueueCreate(1,sizeof(snapshot_t));
    assert(commands && receives && snapshots);
    snapshot_t s={.phase=IDLE}; publish(&s);
    const uart_config_t cfg={.baud_rate=115200,.data_bits=UART_DATA_8_BITS,.parity=UART_PARITY_DISABLE,.stop_bits=UART_STOP_BITS_1,.flow_ctrl=UART_HW_FLOWCTRL_DISABLE,.source_clk=UART_SCLK_DEFAULT};
    ESP_ERROR_CHECK(uart_param_config(UART_NUM_0,&cfg));
    ESP_ERROR_CHECK(uart_set_pin(UART_NUM_0,11,12,UART_PIN_NO_CHANGE,UART_PIN_NO_CHANGE));
    ESP_ERROR_CHECK(uart_driver_install(UART_NUM_0,1024,0,0,NULL,0));
    assert(xTaskCreate(worker,"fd-bench",4096,NULL,4,NULL)==pdPASS);
    char line[96]; size_t size=0; bool overflow=false;
    for(;;) {
        if(used && now_ms()>=deadline) atomic_store(&revoked,true);
        unsigned char ch;
        if(uart_read_bytes(UART_NUM_0,&ch,1,pdMS_TO_TICKS(10))!=1) continue;
        if(ch=='\n') {
            line[size]=0; bench_command_t c;
            bool ok=!overflow && bench_parse(line,boot,&c);
            const char *reply="INVALID";
            if(ok) {
                static const char *names[]={"ID","STATUS","PREP","GO","CLOSE"}; reply=names[c.kind];
                if(c.kind==BENCH_PREP) {
                    ok=!used && !atomic_load(&revoked);
                    if(ok) {
                        used=true; selected_sequence=c.sequence;
                        work_t w={.command=c,.start=now_ms()}; deadline=w.start+5000;
                        s=(snapshot_t){.phase=STARTING}; publish(&s);
                        ok=xQueueSend(commands,&w,0)==pdTRUE;
                        if(!ok) atomic_store(&revoked,true);
                    }
                } else if(c.kind==BENCH_GO) {
                    snapshot_t current; xQueuePeek(snapshots,&current,0);
                    ok=C5_REFERENCE_GATEWAY && !go_used && used && c.sequence==selected_sequence && !expired(deadline) && current.phase==READY && !current.admitted;
                    if(ok) { go_used=true; atomic_store(&go,true); }
                } else if(c.kind==BENCH_CLOSE) atomic_store(&revoked,true);
            }
            output(reply,ok); size=0; overflow=false;
        } else if(ch=='\r' || ch==0 || ch>126 || ch<32) overflow=true;
        else if(size<sizeof(line)-1) line[size++]=(char)ch;
        else overflow=true;
    }
}

#include "h1/gateway_session_payload_v3.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define CHECK(x) do {if(!(x)){fprintf(stderr,"line %d: %s\n",__LINE__,#x);exit(1);}}while(0)
static h1_v2_proposal_t proposal(void) {
    h1_v2_proposal_t p={7,2,{0}};memset(p.nonce,0x11,16);return p;
}
static h1_v2_identity_t identity(void) {
    h1_v2_identity_t p={7,3,{0}};memset(p.nonce,0x11,16);return p;
}
static h1_v3_capabilities_t caps(void) {return (h1_v3_capabilities_t){true,true,500000,2000000};}
static void check_and_emit(const char *name,h1_v3_session_message_t m,size_t length) {
    h1_gateway_packet_v3_t p,again,bad;
    h1_v3_session_message_t decoded,sentinel;
    uint8_t bytes[259];size_t n;
    CHECK(h1_gateway_v3_payload_encode(&m,&p)==H1_V2_PAYLOAD_OK);
    CHECK(p.payload_length==length);
    CHECK(h1_gateway_v3_payload_decode(&p,&decoded)==H1_V2_PAYLOAD_OK);
    CHECK(h1_gateway_v3_payload_encode(&decoded,&again)==H1_V2_PAYLOAD_OK);
    CHECK(p.type==again.type && p.request_id==again.request_id && p.payload_length==again.payload_length && memcmp(p.payload,again.payload,length)==0);
    memset(&sentinel,0x5a,sizeof(sentinel));
    for(size_t end=0;end<length;end++) {
        bad=p;bad.payload_length=(uint16_t)end;decoded=sentinel;
        CHECK(h1_gateway_v3_payload_decode(&bad,&decoded)!=H1_V2_PAYLOAD_OK);
        CHECK(memcmp(&decoded,&sentinel,sizeof(decoded))==0);
    }
    bad=p;bad.payload[bad.payload_length++]=0;decoded=sentinel;
    CHECK(h1_gateway_v3_payload_decode(&bad,&decoded)!=H1_V2_PAYLOAD_OK);
    CHECK(memcmp(&decoded,&sentinel,sizeof(decoded))==0);
    bad=p;bad.request_id=0;CHECK(h1_gateway_v3_payload_decode(&bad,&decoded)!=H1_V2_PAYLOAD_OK);
    if (p.type==H1_GATEWAY_V3_DISCOVERY_REPORT || p.type==H1_GATEWAY_V3_READY) {
        size_t cap=p.type==H1_GATEWAY_V3_DISCOVERY_REPORT?25U:65U;
        for(unsigned modes=0;modes<256;modes++) {
            bad=p;bad.payload[cap+4]=(uint8_t)modes;
            CHECK((h1_gateway_v3_payload_decode(&bad,&decoded)==H1_V2_PAYLOAD_OK)==(modes==3));
        }
        bad=p;memset(&bad.payload[cap],0,4);CHECK(h1_gateway_v3_payload_decode(&bad,&decoded)!=H1_V2_PAYLOAD_OK);
        bad=p;memset(&bad.payload[cap+5],0,4);CHECK(h1_gateway_v3_payload_decode(&bad,&decoded)!=H1_V2_PAYLOAD_OK);
    }
    if (p.type==H1_GATEWAY_V3_START || p.type==H1_GATEWAY_V3_READY || p.type==H1_GATEWAY_V3_STOP || p.type==H1_GATEWAY_V3_STOPPED) {
        bad=p;memset(&bad.payload[16],0,16);CHECK(h1_gateway_v3_payload_decode(&bad,&decoded)!=H1_V2_PAYLOAD_OK);
    }
    if (p.type==H1_GATEWAY_V3_READY || p.type==H1_GATEWAY_V3_STOPPED) {
        bad=p;bad.payload[p.type==H1_GATEWAY_V3_READY?64:48]=1;
        CHECK(h1_gateway_v3_payload_decode(&bad,&decoded)!=H1_V2_PAYLOAD_OK);
    }
    m.request_id=0;again=p;CHECK(h1_gateway_v3_payload_encode(&m,&again)!=H1_V2_PAYLOAD_OK);
    CHECK(memcmp(&again,&p,sizeof(p))==0);
    CHECK(h1_gateway_v3_encode(&p,bytes,sizeof(bytes),&n)==H1_GATEWAY_PACKET_OK);
    printf("%s ",name);for(size_t i=0;i<n;i++)printf("%02x",bytes[i]);puts("");
}
int main(void) {
    h1_v3_session_message_t m={0};m.request_id=1;m.type=H1_GATEWAY_V3_DISCOVER;
    check_and_emit("discover",m,0);
    m.type=H1_GATEWAY_V3_DISCOVERY_REPORT;m.body.report=(h1_v3_report_t){7,11,2,H1_V2_STOPPED,{0}};m.body.report.capabilities=caps();
    check_and_emit("report",m,34);
    h1_gateway_packet_v3_t p,before;memset(&before,0xa5,sizeof(before));p=before;
    m.body.report.state=(h1_v2_capture_state_t)256;
    CHECK(h1_gateway_v3_payload_encode(&m,&p)!=H1_V2_PAYLOAD_OK);CHECK(memcmp(&p,&before,sizeof(p))==0);
    m.type=H1_GATEWAY_V3_START;m.body.proposal=proposal();check_and_emit("start",m,32);
    m.body.proposal.predecessor_epoch=UINT64_MAX;CHECK(h1_gateway_v3_payload_encode(&m,&p)==H1_V2_PAYLOAD_OK);
    m.type=H1_GATEWAY_V3_READY;m.body.ready=(h1_v3_ready_t){0};m.body.ready.proposal=proposal();m.body.ready.capture_epoch=3;m.body.ready.configuration=11;m.body.ready.next_sequence=42;m.body.ready.device_time_us=1000;m.body.ready.capabilities=caps();
    check_and_emit("ready",m,74);
    m.body.ready.proposal.predecessor_epoch=UINT64_MAX;m.body.ready.capture_epoch=0;p=before;
    CHECK(h1_gateway_v3_payload_encode(&m,&p)!=H1_V2_PAYLOAD_OK);CHECK(memcmp(&p,&before,sizeof(p))==0);
    m.type=H1_GATEWAY_V3_STOP;m.body.identity=identity();check_and_emit("stop",m,32);
    m.type=H1_GATEWAY_V3_STOPPED;m.body.stopped=(h1_v3_stopped_t){0};m.body.stopped.identity=identity();m.body.stopped.next_sequence=43;m.body.stopped.device_time_us=2000;check_and_emit("stopped",m,50);
    CHECK(h1_gateway_v3_payload_encode(&m,&p)==H1_V2_PAYLOAD_OK);
    for(unsigned tag=1;tag<=2;tag++) {
        h1_gateway_packet_v3_t bad=p;h1_v3_session_message_t decoded;
        bad.payload[49]=(uint8_t)tag;bad.payload[50]=1;bad.payload_length=tag==1?59:58;
        CHECK(h1_gateway_v3_payload_decode(&bad,&decoded)!=H1_V2_PAYLOAD_OK);
    }
    m.type=H1_GATEWAY_V3_REFUSED;m.body.refused=(h1_v3_refused_t){0};m.body.refused.operation=H1_GATEWAY_V3_START;m.body.refused.reason=H1_V2_REFUSAL_BUSY;m.body.refused.context=H1_V2_CONTEXT_PROPOSAL;m.body.refused.value.proposal=proposal();check_and_emit("refused",m,35);
    m.body.refused.context=H1_V2_CONTEXT_NONE;p=before;CHECK(h1_gateway_v3_payload_encode(&m,&p)!=H1_V2_PAYLOAD_OK);CHECK(memcmp(&p,&before,sizeof(p))==0);
    return 0;
}

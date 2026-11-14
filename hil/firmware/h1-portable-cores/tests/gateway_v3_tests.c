/* Real portable C producer, synthetic input. No controller or serial I/O. */
#include "h1/gateway_packet_v3.h"
#include "h1/gateway_evidence_payload_v3.h"
#include "h1/gateway_packet_v2.h"
#include "../src/gateway_framing.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define CHECK(x) do { if (!(x)) {fprintf(stderr,"line %d: %s\n",__LINE__,#x);exit(1);} } while (0)
static void emit(const char *name, const h1_gateway_packet_v3_t *p) {
    uint8_t bytes[259];size_t n=0;
    CHECK(h1_gateway_v3_encode(p,bytes,sizeof(bytes),&n)==H1_GATEWAY_PACKET_OK);
    printf("%s ",name);for(size_t i=0;i<n;i++)printf("%02x",bytes[i]);puts("");
}
static h1_v3_evidence_t evidence(void) {
    h1_v3_evidence_t v={0};
    v.metadata.identity.boot=7;v.metadata.identity.capture_epoch=3;
    memset(v.metadata.identity.nonce,0x11,16);
    v.metadata.configuration=11;v.metadata.stream_sequence=42;v.metadata.device_time_us=1000;
    v.kind=H1_V2_EVIDENCE_FRAME;
    v.body.observation.frame.identifier=0x101;
    v.body.observation.frame.is_fd=true;
    v.body.observation.frame.is_extended=true;
    v.body.observation.frame.bit_rate_switch=true;
    v.body.observation.frame.error_state_indicator=true;
    v.body.observation.frame.dlc=15;
    memset(v.body.observation.frame.data,0xab,64);
    return v;
}
static void payload_tests(void) {
    h1_v3_evidence_t v=evidence(), decoded, sentinel;
    h1_gateway_packet_v3_t p, output, before;
    memset(&before,0xa5,sizeof(before));memset(&sentinel,0x5a,sizeof(sentinel));
    CHECK(h1_gateway_v3_evidence_encode(&v,&p)==H1_V2_PAYLOAD_OK);
    CHECK(p.payload_length==129);
    CHECK(h1_gateway_v3_evidence_decode(&p,&decoded)==H1_V2_PAYLOAD_OK);
    CHECK(decoded.body.observation.frame.data[63]==0xab);
    emit("fd64",&p);
    for(size_t n=0;n<p.payload_length;n++) {
        h1_gateway_packet_v3_t bad=p;bad.payload_length=(uint16_t)n;decoded=sentinel;
        CHECK(h1_gateway_v3_evidence_decode(&bad,&decoded)!=H1_V2_PAYLOAD_OK);
        CHECK(memcmp(&decoded,&sentinel,sizeof(decoded))==0);
    }
    for(unsigned flags=0;flags<256;flags++) {
        h1_gateway_packet_v3_t bad=p;bad.payload[59]=(uint8_t)flags;
        bool valid=(flags&~31U)==0 && (flags&4U)!=0 && (flags&2U)==0;
        CHECK((h1_gateway_v3_evidence_decode(&bad,&decoded)==H1_V2_PAYLOAD_OK)==valid);
    }
    v.body.observation.capture_point=(h1_v2_capture_point_t)256;output=before;
    CHECK(h1_gateway_v3_evidence_encode(&v,&output)!=H1_V2_PAYLOAD_OK);
    CHECK(memcmp(&output,&before,sizeof(output))==0);
    v=evidence();v.body.observation.frame.is_remote=true;
    CHECK(h1_gateway_v3_evidence_encode(&v,&output)!=H1_V2_PAYLOAD_OK);
    v=evidence();v.body.observation.frame.is_fd=false;v.body.observation.frame.dlc=8;
    CHECK(h1_gateway_v3_evidence_encode(&v,&output)!=H1_V2_PAYLOAD_OK);
    CHECK(memcmp(&output,&before,sizeof(output))==0);
    for(unsigned dlc=0;dlc<16;dlc++)for(unsigned flags=0;flags<4;flags++) {
        v=evidence();v.body.observation.frame.dlc=(uint8_t)dlc;
        v.body.observation.frame.bit_rate_switch=(flags&1U)!=0;
        v.body.observation.frame.error_state_indicator=(flags&2U)!=0;
        CHECK(h1_gateway_v3_evidence_encode(&v,&p)==H1_V2_PAYLOAD_OK);
        CHECK(h1_gateway_v3_evidence_decode(&p,&decoded)==H1_V2_PAYLOAD_OK);
        CHECK(decoded.body.observation.frame.dlc==dlc);
        CHECK(decoded.body.observation.frame.bit_rate_switch==v.body.observation.frame.bit_rate_switch);
        CHECK(decoded.body.observation.frame.error_state_indicator==v.body.observation.frame.error_state_indicator);
    }
    v=evidence();v.kind=H1_V2_EVIDENCE_CAPABILITIES;
    v.body.capabilities.supports_classic_can=true;v.body.capabilities.supports_can_fd=true;
    v.body.capabilities.nominal_bitrate_bps=500000;v.body.capabilities.data_bitrate_bps=2000000;
    CHECK(h1_gateway_v3_evidence_encode(&v,&p)==H1_V2_PAYLOAD_OK);emit("capabilities",&p);
    CHECK(h1_gateway_v3_evidence_decode(&p,&decoded)==H1_V2_PAYLOAD_OK);
    v.body.capabilities.data_bitrate_bps=0;
    CHECK(h1_gateway_v3_evidence_encode(&v,&p)!=H1_V2_PAYLOAD_OK);
    v.body.capabilities.supports_can_fd=false;
    CHECK(h1_gateway_v3_evidence_encode(&v,&p)==H1_V2_PAYLOAD_OK);emit("classic_capabilities",&p);
}
static void header_tests(void) {
    uint8_t raw[14]={3,0,1,0,1,0,0,0,0,0},bytes[259];size_t n;
    h1_gateway_packet_v3_t decoded;
    const unsigned offsets[]={0,1,2,3,8,9};
    const uint8_t values[]={2,1,0x10,1,1,1};
    for(size_t i=0;i<sizeof(offsets)/sizeof(offsets[0]);i++) {
        uint8_t body[14];memcpy(body,raw,14);body[offsets[i]]=values[i];
        uint32_t crc=h1_gateway_crc32c(body,10);
        for(unsigned k=0;k<4;k++)body[10+k]=(uint8_t)(crc>>(8*k));
        CHECK(h1_cobs_encode(body,14,bytes,258,&n)==H1_GATEWAY_PACKET_OK);bytes[n++]=0;
        CHECK(h1_gateway_v3_decode(bytes,n,&decoded)!=H1_GATEWAY_PACKET_OK);
    }

}

static void envelope_tests(void) {
    h1_gateway_packet_v3_t p={0},decoded,sentinel;
    uint8_t bytes[259],bad[259],before[259];size_t n=0,unchanged;
    p.type=H1_GATEWAY_V3_EVIDENCE;p.payload_length=242;memset(p.payload,0xab,242);
    CHECK(h1_gateway_v3_encode(&p,bytes,sizeof(bytes),&n)==H1_GATEWAY_PACKET_OK);
    CHECK(h1_gateway_v3_decode(bytes,n,&decoded)==H1_GATEWAY_PACKET_OK);
    emit("max_envelope",&p);
    memset(before,0x5a,sizeof(before));memset(&sentinel,0xa5,sizeof(sentinel));
    for(size_t cap=0;cap<n;cap++) {
        memcpy(bad,before,sizeof(bad));unchanged=12345;
        CHECK(h1_gateway_v3_encode(&p,bad,cap,&unchanged)!=H1_GATEWAY_PACKET_OK);
        CHECK(unchanged==12345 && memcmp(bad,before,sizeof(bad))==0);
    }
    for(size_t i=0;i<n-1;i++)for(unsigned bit=0;bit<8;bit++) {
        memcpy(bad,bytes,n);bad[i]^=(uint8_t)(1U<<bit);decoded=sentinel;
        CHECK(h1_gateway_v3_decode(bad,n,&decoded)!=H1_GATEWAY_PACKET_OK);
        CHECK(memcmp(&decoded,&sentinel,sizeof(decoded))==0);
    }
    for(size_t end=0;end<n;end++)CHECK(h1_gateway_v3_decode(bytes,end,&decoded)!=H1_GATEWAY_PACKET_OK);
    h1_gateway_packet_v2_t legacy={0};legacy.type=H1_GATEWAY_V2_DISCOVER;
    CHECK(h1_gateway_v2_decode(bytes,n,&legacy)!=H1_GATEWAY_PACKET_OK);
    CHECK(h1_gateway_v2_encode(&legacy,bad,sizeof(bad),&unchanged)==H1_GATEWAY_PACKET_OK);
    CHECK(h1_gateway_v3_decode(bad,unchanged,&decoded)!=H1_GATEWAY_PACKET_OK);
    p.type=(h1_gateway_v3_type_t)0x101;unchanged=12345;memcpy(bad,before,sizeof(bad));
    CHECK(h1_gateway_v3_encode(&p,bad,sizeof(bad),&unchanged)!=H1_GATEWAY_PACKET_OK);
    CHECK(unchanged==12345 && memcmp(bad,before,sizeof(bad))==0);
    h1_gateway_v3_stream_t stream;h1_gateway_packet_result_t detail;
    h1_gateway_v3_stream_init(&stream);
    for(size_t i=0;i<258;i++)CHECK(h1_gateway_v3_stream_push(&stream,1,&decoded,&detail)==H1_GATEWAY_STREAM_NO_PACKET);
    CHECK(h1_gateway_v3_stream_push(&stream,1,&decoded,&detail)==H1_GATEWAY_STREAM_ENCODED_TOO_LARGE);
    for(size_t i=0;i<n;i++)CHECK(h1_gateway_v3_stream_push(&stream,bytes[i],&decoded,&detail)==H1_GATEWAY_STREAM_NO_PACKET);
    for(size_t i=0;i<n;i++)CHECK(h1_gateway_v3_stream_push(&stream,bytes[i],&decoded,&detail)==(i==n-1?H1_GATEWAY_STREAM_PACKET:H1_GATEWAY_STREAM_NO_PACKET));
    /* Exercise the shared COBS primitive beyond the old 128-byte envelope. */
    uint8_t raw[256],encoded[258],roundtrip[256];size_t enc_len,dec_len;
    memset(raw,0x55,sizeof(raw));
    CHECK(h1_cobs_encode(raw,sizeof(raw),encoded,sizeof(encoded),&enc_len)==H1_GATEWAY_PACKET_OK);
    CHECK(enc_len==258 && encoded[0]==255);
    CHECK(h1_cobs_decode(encoded,enc_len,roundtrip,sizeof(roundtrip),&dec_len)==H1_GATEWAY_PACKET_OK);
    CHECK(dec_len==256 && memcmp(raw,roundtrip,256)==0);
}
int main(void) {header_tests();envelope_tests();payload_tests();return 0;}

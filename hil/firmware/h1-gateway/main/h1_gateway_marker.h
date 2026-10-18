#ifndef CANSIM_GATEWAY_MARKER_H
#define CANSIM_GATEWAY_MARKER_H
#include "esp_err.h"
/* Codes 2..9 are startup_stage+1. Complete frames are observations, never
 * readiness or fault recovery. Only the separate marker image drives GPIO25. */
enum {
    H1_MARKER_ENTRY = 1, H1_MARKER_START_FAILED = 10,
    H1_MARKER_FIRST_STEP = 11, H1_MARKER_FIRST_RX = 12,
    H1_MARKER_FIRST_PREPARED = 13, H1_MARKER_WRITE_BEGIN = 14,
    H1_MARKER_WRITE_ACCEPTED = 15, H1_MARKER_WRITE_UNCERTAIN = 16
};
#if defined(H1_EXPECT_SESSION_V2_SOURCE_FAULT_MARKER)
extern volatile esp_err_t h1_gateway_marker_error;
esp_err_t h1_gateway_marker_start(void);
void h1_gateway_marker_emit(unsigned code);
#else
static inline void h1_gateway_marker_emit(unsigned code) { (void)code; }
#endif
#endif

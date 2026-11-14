#ifndef CANSIM_C5_REFERENCE_H
#define CANSIM_C5_REFERENCE_H

#include <stdbool.h>

bool c5_reference_rehearse(void);

#ifdef C5_REFERENCE_LISTEN_ONLY
void c5_reference_monitor_once(void);
#endif

#endif

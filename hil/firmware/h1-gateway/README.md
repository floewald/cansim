# H1 ESP32 gateway firmware

This is a named ESP-IDF wrapper around `h1_gateway_core`, not H0 and not a
general USB-to-CAN bridge. Its `safe` image never starts TWAI. Its physical
image is fixed to 500 kbit/s Classic CAN, starts in application-TX-disarmed
state, has no serial command parser, no arbitrary raw-frame endpoint, and no
TWAI transmit function. It starts normal-mode TWAI only so the isolated gateway
can acknowledge the motor ECU's fixed status and heartbeat traffic.

It logs its fixed capability profile and controller alerts locally. It does not
yet encode capability/events to USB, enforce a `GrantId`, queue TX, produce
physical recording facts, or prove CAN behaviour. Those are later H1 slices.

Use `../tools/h1ctl` from the repository root for all supported commands.

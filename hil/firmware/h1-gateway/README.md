# H1 ESP32 gateway firmware

This is a named ESP-IDF wrapper around `h1_gateway_core`, not H0 and not a
general USB-to-CAN bridge. Its `safe` image never starts TWAI. Its physical
image is fixed to 500 kbit/s Classic CAN, starts in application-TX-disarmed
state, and has no arbitrary raw-frame endpoint. It starts normal-mode TWAI so
the isolated gateway can acknowledge the motor ECU's fixed status and heartbeat
traffic. The `physical` profile is receive-only; the separate `h2-tx` profile
enables only the guarded Arm → one exact motor target → controller result →
Disarm protocol.

Its physical profile disables ESP-IDF app/bootloader console output on UART0;
the only expected reset noise is ESP32 ROM boot output. Its USB/UART0 carries
versioned COBS/CRC capability, CAN observation, and loss packets. H2 adds
correlated grant/command outcomes. Use Cansim to open that binary stream;
do not attach a text monitor concurrently. Host tests and compiled images are
not a complete HIL command/status proof or durable recording.

Use `../tools/h1ctl` from the repository root for all supported commands.

The explicit `session-v2-rx` profile is a separate receive-only tracer using the
portable v2 runtime. It is incompatible with the legacy desktop/CLI, offers no
Arm/target API and keeps its own source-bound build/flash manifest. See the
[receive CLI procedure](../../docs/session-v2-rx-cli.md). A compiled image is
not a flashed or HIL-verified startup repair; default profiles stay unchanged.

The separate `session-v2-guarded` profile now binds the portable guarded runtime
to one serialized UART/TWAI loop and single-shot fixed-target enqueue. It has
its own source/hash-bound `v2-guarded-build`/`v2-guarded-flash` workflow; RX-v2
and legacy H2 images cannot substitute. Software platform/manifest checks are
not physical acceptance or native integration. See the
[guarded profile procedure](../../docs/session-v2-guarded-profile.md) before
building; no flash or new hardware run is implied.

The separate `session-v2-runtime-marker` profile brackets runtime operations on
GPIO25, without startup fault injection or watchdog-policy changes. Normal
images emit no runtime pulses. See [runtime progress](../../docs/gateway-runtime-progress.md)
for its intentionally perturbed timing, codes, manifest and pending HIL gates.

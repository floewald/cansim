# H1 local board configuration

`h1_board_config.local.h` is intentionally ignored. It records the observed
role and TWAI GPIO mapping for exactly one board image. The H1 helper refuses a
physical build, flash, or monitor unless this file says the same role requested
on the command line.

The present isolated ESP32/SN65HVD230 bench uses the observed candidate mapping
`GPIO21 -> CTX`, `CRX -> GPIO22`, at 500 kbit/s Classic CAN. Copy the example
only after recording the actual board, port, wiring, shared ground, and roughly
60-ohm unpowered CANH-to-CANL reading in the H1 run record. The checked-in
`safe` profile never includes the local file and never starts TWAI.

Optionally copy `h1_port_bindings.local.example` to the ignored
`h1_port_bindings.local` and record the observed USB-UART port for each role.
`h1ctl` then refuses a different port. This is a useful local tripwire, not a
hardware identity proof: USB port names can change. The operator must still
check the physical board/role and record that mapping for every HIL attempt.

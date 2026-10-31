# HIL fixtures

- [H0 first-bench setup](h0-first-bench-setup.md): confirmed GPIO/module-label
  mapping and remaining electrical preflight for the isolated two-ESP32 tracer.
- [H0 run record](h0-run-record-template.md): per-attempt evidence template;
  copy it into local notes rather than committing serial logs or device data.
- [Bounded fault-bench evidence](fault-bench-2026-10-09.md): real serial
  damage/recovery, ECU status pause/heartbeat and restoration, with a small
  original-byte regression prefix. Startup causes remain open.
- [Malformed startup prefix](startup-2026-10-10-prefix.md): four original-derived
  host bytes for offline codec/adapter/worker lockout regressions, not a repair
  or a complete hardware trace.
- [Synthetic Rust first-fault bytes](rust-first-fault-synthetic.json): actual
  Rust guarded-runtime output checked by its `native_startup_fixture_is_actual_rust_producer_output`
  regression and consumed by the desktop startup-failure composition test.
  Synthetic boot7/configuration1, Failed source/CAN-alert sample; no physical
  topology, wire timing, hardware capture or incident reproduction is claimed.

Store small, non-confidential HIL scenarios and expected results here once the
wire protocol is defined. Fixtures should state bitrate, topology, gateway/ECU
firmware revision, expected causal event sequence, and accepted timing
tolerances.

The [H0 ping/pong run-record template](h0-run-record-template.md) is already
available for the isolated electrical bring-up. It is a manual evidence record,
not an automated Cansim fixture or a substitute for later gateway/HIL tests.

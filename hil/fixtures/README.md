# HIL fixtures

- [H0 first-bench setup](h0-first-bench-setup.md): confirmed GPIO/module-label
  mapping and remaining electrical preflight for the isolated two-ESP32 tracer.
- [H0 run record](h0-run-record-template.md): per-attempt evidence template;
  copy it into local notes rather than committing serial logs or device data.

Store small, non-confidential HIL scenarios and expected results here once the
wire protocol is defined. Fixtures should state bitrate, topology, gateway/ECU
firmware revision, expected causal event sequence, and accepted timing
tolerances.

The [H0 ping/pong run-record template](h0-run-record-template.md) is already
available for the isolated electrical bring-up. It is a manual evidence record,
not an automated Cansim fixture or a substitute for later gateway/HIL tests.

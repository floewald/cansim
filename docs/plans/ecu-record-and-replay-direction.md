# Long-running ECU evidence and replay direction

The user wants to investigate difficult intermittent faults by recording CAN/
LIN traffic and ECU variables over a long period, then replaying evidence and,
where possible, reproducing the scenario in a simulation. This is a target for
later discovery and implementation, not an implemented capability or a
prerequisite for the immediate servo demo. No HIL activity is authorized here.
The user prefers an optional VS Code companion now; a Cansim-integrated code
editor may be revisited later, but is not a prerequisite.

## Three different outcomes

1. **Evidence playback:** reopen the facts actually captured, navigate the
   original CAN/LIN observations, available ECU variable samples and diagnostic
   events together, and inspect the time before/after a fault. The display must
   identify each source and preserve unknown/missing data rather than filling it
   in as if it were measured. This does not execute an ECU.
2. **Scenario replay in simulation:** feed a documented subset of captured
   external inputs, initial conditions and timing into an explicitly selected
   compatible virtual model; compare the simulated outputs with the recorded
   outputs. The model and inputs must cover the behavior being investigated.
   A mismatch is evidence, not permission to rewrite the recording. It is not
   proof that the original physical ECU executed identically.
3. **Deterministic software re-execution:** reproduce internal execution only
   for a specifically supported target/backend that can capture all relevant
   nondeterministic inputs and execution state. Recorded variables alone do
   not provide this guarantee. Target/probe trace capabilities, firmware/build
   identity and interrupt/peripheral/clock behavior matter; support and
   feasibility must be established per target, not assumed for ESP or Traveo.
   For comparison, [rr](https://rr-project.org/) describes a particular Linux
   user-space record/replay approach, not an embedded solution for this project.

## What to capture and why

- Original timestamped CAN/CAN FD and LIN observations, their network/source,
  identity, timestamp domains, capture loss and adapter capabilities.
- Selected ECU variable values, source (debug probe or instrumented telemetry),
  matching firmware build/symbol identity, type, sampling policy and timestamps.
  Unavailable, optimized-out, overwritten and unsampled values remain explicit;
  polling does not prove every intermediate change was observed. More signals
  or higher rates can increase target/probe/load and can perturb timing.
- Lifecycle, resets, clock changes, diagnostics and explicitly observed
  interruptions, including debugger attachment/halt/resume and any known
  watchdog effects. Multiple ECUs/probes may have independent clocks; record
  calibration and uncertainty if available, never imply alignment by display.
- Optional trigger events for a selected fault, with an explicit bounded
  pre-trigger and post-trigger window. A ring buffer can keep recent history,
  but choosing it means old evidence is overwritten; expose its policy, window
  and gaps. See the [Linux kernel tracer description](https://docs.kernel.org/trace/debugging.html)
  as one example, not evidence that any chosen ECU supports this mechanism.
- Recording health: chosen resource budget, sustained/burst rates, write
  backlog, exact/unknown loss, disk/target buffer limits and incomplete
  shutdown/recovery. Long-running means until operator stop or an explicit
  resource/failure limit; no storage is literally infinite. Rolling deletion
  remains an explicit policy, not the default.

For scale only: 100 selected variables sampled 10 times per second with an
illustrative 16 bytes per sample is about 1.38 GB per day before indexes,
metadata or other traffic. Actual cost depends on representation, compression,
rate and source. This estimate is not an achieved capacity or performance test.

## Incremental path

1. Finish the existing R2L/M2a long-running recorder contract and meaningful
   virtual/fake load tests: explicit resource policy, health/loss, chunking,
   recovery and time-range reopen. Keep current finite recordings honestly
   scoped; do not treat them as endless capture.
2. Add a protocol-neutral **read-only variable-source boundary**, first with a
   deterministic fake backend and matching build/source identity. It must work
   for different ECU/probe backends rather than encode ESP-specific assumptions.
   Define unavailable/stale/sample and clock semantics before GUI rendering;
   expose equivalent structured API facts for AI and scripts.
3. Compose recorded typed bus facts and sampled variables in one offline
   analysis view with explicit source/clock domains, links to original evidence
   and honest gaps. A first trigger/preserved pre/post window is a separate
   selectable storage policy and requires its own bounds, retention and tests.
4. Create one owned virtual reproduction: capture a known simulated incident,
   replay defined inputs/initial state into the matching model, compare outputs,
   and run near-miss tests for missing input, changed model, loss and timing.
   Keep historical playback, virtual re-execution and physical transmission
   separate. Never automatically transmit captured traffic onto a physical bus.
5. For a real ECU, choose one probe/backend, firmware and supported observation
   mode with the owner; measure overhead, clock uncertainty and actual loss.
   JTAG may halt/reset or alter watchdogs and output peripherals, so source
   selection and any debugger or bench use require fresh permission and the
   existing [physical safety rules](../safety/physical-bus-and-automation.md).
   Real ESP/Traveo sampling, instruction trace and faithful re-execution remain
   research and hardware acceptance work, not guaranteed by this roadmap.

Anchors: [R2L long-running recording](mvp-milestone-roadmap.md#long-running-recording-milestone-r2l),
backlog M2a/T2, D8/L10, M4/M5 and the [editor/debugger direction](editor-debugger-direction.md).

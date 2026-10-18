# Controlled Source-fault HIL — unexpected silence

Result: **FAIL**, stopped after the single fault-image discovery check.
The expected positive DiscoveryReport/Failed was not received. Normal-image
restoration and the healthy baseline remain pending; the test image is still
installed. This is not historical root-cause resolution or fault-path acceptance.

## Scope and identity

The user approved the complete [controlled procedure](../docs/session-v2-source-fault.md)
with “Okay go in”, answering the named preflight/procedure question: gateway
`/dev/cu.usbserial-0001`, ECU `/dev/cu.usbserial-6`, isolated Classic CAN
500000 bit/s, unchanged shared GND/termination, all actuators disconnected.
Both ports existed and were unowned before opening hardware; no owner was
terminated. ECU, analyser and wiring were not opened or changed.

Clean source/main/origin/main: `74a60ab3d2070002a3f3a9c0a6fd0c8c67cede78`
([PR #81](https://github.com/floewald/cansim/pull/81)). This receipt-only branch
starts there. Both prepared manifests were reverified against that source,
pinned ESP-IDF v5.5.5 `b774170ff46c393eeb5e495ea37936038d3f4f4f`, unchanged
observed gateway GPIO21 TX/GPIO22 RX config, flash arguments and all image hashes.

| Artifact | SHA-256 |
| --- | --- |
| Fault gateway application | `6165522c4c29fbfec938c3ebf4630b0b2a1a43c23308c4ec3d8d8219472c34c6` |
| Fault manifest | `4462dc3f968f47a65e3105d94c0d9c34ceaf0fe32c398c8805b1a27a79a9b03f` |
| Prepared normal application, not restored | `ce96efe02ee93de2a84ea2e4cbe327f9aae3c0d0688547c4366984c4ea2639a9` |
| Prepared normal manifest | `17afa8e747a676942192b4cc4a2f32d81c8adfc92c07ff1ac3fdac18d987efd4` |
| RX-only host executable | `80c1012f6fd5a7797be1474e3b83a53cdaf1da74c972dfb397330669139c1c8a` |

## Observed attempt

1. One `v2-source-fault-flash --role gateway --port /dev/cu.usbserial-0001
   --isolated-bench`: exit0, all three written image hashes verified, documented
   RTS hard reset. No subsequent flash/reset/retry.
2. One RX-only `session-v2-rx-bench` with `--seconds 1`, `--diagnostics fault.diag`
   and `--record fault.csrs`: exit1. Three identical 16-byte Discover request1
   writes and flushes locally accepted; every read timed out. No reply bytes,
   report, Start/Ready, CAN frames, control or Stop. Host state Failed with
   `capture-control reply deadline expired; device boundary unconfirmed`.
   No device boot/configuration/epoch was observed.
3. Diagnostics retained35 events/48 bytes, truncation None; omitted records/
   bytes0/0. These are host retention counts, not proof of device delivery or
   whole-bus completeness. No concurrent analyser measurement was taken.
4. Writer submitted/acknowledged3 records, finalized true. Independent offline
   `--inspect fault.csrs` exit0: LiveEsp32Gateway, Finalized,3 records; same
   failed summary, zero frames, Stop unconfirmed. Finalized storage is not
   successful discovery/capture acceptance.
5. Both ports unowned after closure. **Gateway remains on the fault image**;
   restoration was not attempted because the procedure's required positive
   failure report was absent. No Arm or application CAN command was sent.

Originals stay local/ignored in
`hil/artifacts/session-v2-source-fault-HBVgUn/`; no raw fixture promoted.

| Original | SHA-256 |
| --- | --- |
| `fault-flash.log` | `f594be374919f41030a3346139dae716f8964fefe8cae55ef92bbb0972c9496d` |
| `fault.log` | `58d65f25b63c9f7b63774fa6a6d087cbbc33b2772c6acf1839234ebf27721bf2` |
| `fault.diag` | `be63a135314fa443f13aca2e39d79c66abaa9461a16c343dc065daf059f8b1d2` |
| `fault.csrs` | `4b1830ffc773e875dd9b2f7a48a5724f8ec11f71e2420cbf1c3ae4c0ad99fdae` |
| `fault-inspect.log` | `8f8c18eb59b471e31619f945a6e6640a03a0f36c26619de0d9b8e0c1fedb724e` |

## Unresolved boundary / next decision

| Candidate boundary | What this run establishes | Missing discriminating evidence |
| --- | --- | --- |
| Device startup/runtime | Verified flash consumed the intended image | Live successful startup, injected Source state and main-loop progress not observed |
| Host-to-device UART | OS accepted three writes/flushes | Device-pin arrival and parser consumption not observed |
| Failed diagnostic reply | No bytes reached the host reader | Handler execution, UART TX and physical return path not observed |

No cause is assigned; passing component tests do not explain this HIL silence.
Existing original/synthetic regressions remain separate, not a claimed
reproduction of this new on-device result. No speculative repair, wire change,
reset-until-green or second Connect.

User decision requested: restore the prepared normal image plus one bounded
five-second receive/store/reopen baseline, or preserve the fault image for a
separately planned analyser/software investigation. Source-bound manifests
must be revalidated against the selected clean revision before later flashing;
this documentation receipt changes Git identity, not firmware behavior.
No further physical action follows from this record itself. Electrical fault
generation, real controller-alert detection, original intermittent cause,
native UI/control, load and actuator shutdown remain unproved.

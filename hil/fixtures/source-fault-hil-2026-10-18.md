# Controlled Source-fault HIL — unexpected silence

**Probe-label correction, 2026-10-18:** operator confirmed yellow CH3/D2 is on
the gateway's D21/CTX, not ECU D21 as the earlier saved preset/notes below
claimed. Historical mapping text is retained as recorded, not endorsed as a
verified ECU observation. D2 high is not evidence that the ECU was silent.
Current preset/docs/static regression now use Gateway D21/CTX; no probe moved,
no new capture or hardware action. UART D0/TX0 and D1/RX0 findings are unchanged.
Focused preset check first rejected the old ECU label, then passed the corrected
label and rejection near misses; this is metadata validation, not electrical
continuity, firmware readiness or incident-root-cause proof.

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

## Follow-up — one paired observation, no restoration

Operator requested an analyser follow-up with the bench/image still in place.
At clean receipt-only20d8e09 (firmware/host source74a60ab), a selected fx2lafw
scan found Saleae Logic, conn1.6,D0..D7. No serial/analyser owner was present;
ports unowned before/after. No flash, deliberate reset, Arm/control or wiring
change. Existing mapping: CH1/D0 gatewayTX0, CH2/D1 gatewayRX0, CH3/D2 ECUCTX,
CH4/D3 gatewayCRX. Physical clip placement/contact not independently inspected.

One8MHz/160M-sample/no-trigger capture completed exit0, exactly20s of samples
and no reported transfer failure. One RX-only --seconds1 run during acquisition
exited1 on discovery deadline, no reply/Ready/frames. Independent stream reopen
exit0 retained Finalized3records and the same failed summary. No restoration.

Offline115200/8N1 UART: **all48 D1 bytes exactly match original host writes**;
first request about5.325s into capture, all3requests contained. **D0 stays high
for all160M samples**, decoded0bytes. The request reaches the probed RX lane;
internal consumption/startup/handler execution and TX clip contact remain
unproved. D2 high throughout,D3 active; no clean CAN acceptance is claimed.
Optional offline CAN annotations were noisy/inconclusive; decoder interrupted
to bound output, without interrupting acquisition or hardware.

Originals stay ignored in hil/artifacts/source-fault-paired-NXBi6G/, no promotion.

| Original | SHA-256 |
| --- | --- |
| waveform.sr | b6940b26083834a055e444089ef4a0fcb088a5efd7c55e314b94e608b2e7e816 |
| host.diag | 36606f00309bf559fac0ee02ec97acd0a94771239e540cb576428b5b61e5e2ee |
| host.log | 95ae2c94fad65aab97f468305dfb16807071472268cc7ba10a2652f9ee972cba |
| receive.csrs | ee10af6134bf0d1dae8bb0266ed7aa145237131ac4441870f5d4befc598a72a4 |
| gateway-rx.bin | 5c217cf900b4f9c90ec4530f86254d7c837503699af164b22116b7bd3477fcd9 |
| gateway-tx.bin | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 |

Next inspect startup return/Failed diagnostic service and real UART-driver
seams. This original capture is not a claimed deterministic reproducer.
If progress remains invisible, propose minimal diagnostic firmware with
successful-start, loop/request and reply-write observations. A spare GPIO
without instrumentation proves nothing; verify a free output pin first.
EN can show reset assertion, not parser/application progress.
No repair/instrumentation flash, restoration or extra run follows from this
completed observation. Test image remains installed.

## Ground correction — single paired check, same silence

Operator identified the loose connection as **gateway ESP GND to its own CAN
transceiver GND**, not the inter-transceiver ground or analyser-only lead.
After power-off/reseat advice, operator freshly confirmed ground fully seated,
both ESPs powered again and no servo connected. Power restoration is reported,
not independent boot evidence. This topology correction justifies the named
comparison, not an unchanged retry.

At clean receipt-only eaab73e, same firmware/host source74a60ab and executable
hash above, one20s/8MHz/160M-sample four-channel acquisition completed exit0,
exactly160M samples, no reported transfer error. One host RX-only --seconds1
attempt while sampling exited1 on the same discovery deadline. No flash,
deliberate reset, Arm/control, second attempt or wiring action by the agent.
Ports were unowned before/after; no other analyser owner, no process killed.

D1/RX0 decoded48bytes exactly equal all host writes. D0/TX0 sampled high for
all160M samples and decoded0bytes. D2 constant high, D3 active; no CAN-health
claim. Original diagnostics35events/48bytes untruncated; no Ready/CAN/Stop.
Independent reopen exit0 retained Finalized3records and the same failed summary.

The reported ground correction/re-power **did not resolve the observed UART
silence**. It does not prove a software root cause or rule out other electrical
or probe faults. Do not repeat hardware attempts without a new discriminating
experiment. Next investigate initialization/loop admission and UART driver/
Failed diagnostic seams; instrumentation would be separately scoped.
Fault image still installed, no restoration. Analyser and serial ports released.

Originals ignored in hil/artifacts/source-fault-ground-fixed-mFlbDQ/:

| Original | SHA-256 |
| --- | --- |
| waveform.sr | 177c11c96f5264a9dd2e960f08e25fd0815491213883497791309a599ad85388 |
| host.diag | 41a5c7b2f33a4f379ede4898babe5dead508ce6120f26d07013c54b8a301952c |
| host.log | da354947cfa4aaf8bc599f0f7abcfa1ce713b941d3b2a61bfea8a9af7b95f32e |
| receive.csrs | 188d8789bbc36e6bb85a2d0d339f1be1be9948b56de1636b549b2f3d637fa813 |
| gateway-rx.bin | 5c217cf900b4f9c90ec4530f86254d7c837503699af164b22116b7bd3477fcd9 |
| gateway-tx.bin | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 |

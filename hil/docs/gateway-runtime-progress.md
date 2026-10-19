# Gateway runtime progress — diagnostic preparation

Purpose: locate the last returned gateway operation around the observed
`TG0WDT_SYS_RESET`. See the [original paired observations](../fixtures/native-handshake-paired-2026-10-18.md)
and [active plan](../../docs/plans/native-handshake-diagnostics.md).
No historical root cause, new deployment or physical run is claimed.

## Separate image, same guarded policy

`session-v2-runtime-marker` is normal guarded-v2 behavior plus GPIO25 output.
It does **not** inject Source failure and is not the old
`session-v2-source-fault-marker` image. UART0 remains binary115200/8N1, CAN
Classic500000, source/authority faults remain latched, normal watchdog settings
and the actual scheduler delay remain unchanged. Explicit Arm is still required
for the fixed target; this diagnostic preparation authorizes no CAN command.

Software preparation on a clean tracked revision:

```sh
hil/firmware/tools/h1ctl host-test
hil/firmware/tools/h1ctl v2-runtime-marker-build --role gateway
```

The separate `build-session-v2-runtime-marker` manifest binds exact source,
profile, SDK, board config and image hashes. Building opens no hardware.
`v2-runtime-marker-flash` exists but needs a separately approved, fresh named
procedure: verify gateway0001/ECU6, isolated bench, GND/termination, absent servo,
free GPIO25 and serial ownership. Do not substitute another profile's image.
Receipt-only commits invalidate the build's exact source-HEAD match for a
future flash; verify/rebuild the selected deployment revision first.

Existing wiring: CH1/D0 TX0, CH2/D1 RX0, CH3/D2 gateway D21/CTX, CH4/D3 gateway
D22/CRX, CH5/D4 gateway D25/GPIO25 and shared reference GND. This is a historical
mapping, not a new wiring confirmation. Attach/change probes only with target
power off after checking ratings; never probe CANH/CANL with these logic inputs.

## Runtime codes

| Codes | Operation / meaning |
| --- | --- |
| 1 | Observer boot entry |
| 2 /3 | Gateway startup enter / returned |
| 4 /19 | Platform step enter / returned |
| 5 /6 | CAN-alert SDK read enter / returned |
| 7 /8 | UART SDK read enter / returned |
| 9 /10 | Portable UART-byte admission enter / returned |
| 11 /12 | UART SDK write enter / returned |
| 13 /14 | CAN SDK receive enter / returned |
| 15 /16 | Portable CAN observation enter / returned |
| 17 /18 | Guarded dispatch enter / returned |
| 20 /21 | Actual `vTaskDelay(1 tick)` enter / resumed |
| 22 | Known fault early return, followed by step-exit19 |
| 23 | Busy/reentrant refusal, followed by step-exit19 |
| 24 | Startup returned failure |

**Returned is not success.** An SDK error, empty read or refused command can
still have a valid return marker. A failed-source step may continue diagnostic
read-only work; no pulse grants authority or clears a fault. A missing exit can
mean the call did not return, preemption, broken probe, lost samples, observer
failure or reset. It is a region to investigate, not proof of a causal line.

## Distinct compact pulse frame

Idle low. Header36us high +36us low; five LSB-first code bits and then five
complemented bits. Each bit: high6us for0 or18us for1, low6us. Trailer18us high
+36us low. Only complete codes1..31 with correct complement and a fully observed
trailer are usable. This differs deliberately from the older slow pulse-count
format. GPIO failure disables further emission without retry or changing the
gateway's state; a partial marker is not an operation receipt.

Each frame requests306us delay; GPIO SDK overhead/preemption adds jitter.
Interrupts remain enabled and no watchdog is fed by this observer. A full
UART-byte path adds four frames =1224us requested delay per byte, plus SDK
overhead. The unchanged256-byte pass can therefore add313.344ms just for those
markers; CAN/output markers add more. Normal protocol deadlines can expire and
buffer/queue loss may be induced or a race hidden. This image is suitable only
for a bounded low-rate diagnostic experiment, **not** timing-equivalence,
throughput or representative-load acceptance. Do not increase watchdog limits
or silently relax guards to make it pass.

Keep the full waveform and original host bytes. Check actual samples/rate and
warnings before decoding; preempted/ambiguous pulse widths stay unknown.
Observe delay-entry20 then resumed21 to separate step completion from scheduler
resumption. ROM boot output/reset reason gives an independent reset boundary.
Host fake-call tests establish instrumentation placement/format, not ESP
scheduling, a reproduced watchdog fault or a repaired historical incident.

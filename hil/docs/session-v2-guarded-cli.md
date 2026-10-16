# Headless guarded-v2 fixed cycle

This separately selected finite verifier is not the legacy H2/native screen,
generic transmitter or servo-motion test. It uses the existing audited owner
and optional traffic recorder on one source. Native migration remains open.

## Software demo — no hardware

From the repository root:

```sh
capture_dir=$(mktemp -d /tmp/cansim-guarded-demo.XXXXXX)
cargo run --locked -p cansim-esp32-serial --example session-v2-guarded-bench --offline -- \
  --demo --audit "$capture_dir/commands.audit" --record "$capture_dir/capture.csrs"
cargo run --locked -p cansim-esp32-serial --example session-v2-rx-bench --offline -- \
  --inspect "$capture_dir/capture.csrs"
```

Expect a synthetic-source label, one target 725, controller-success observation,
confirmed Disarm, nonzero frames and clean capture Stop, then separate audit/
trace finish results. Replies are existing C-produced fixture bytes, not live
C execution or hardware evidence. The decoded last status is a historical CAN
observation, not a command ACK or measured shaft angle. Reopen must report
`SyntheticCFixture`, `Finalized` and a healthy source summary.

Outputs are create-new; parent directories must exist. The optional stream is
created before the source. Required-audit path checks precede the port factory;
its actual scoped writer is created after Ready, before any Arm. Keep pending
sidecars beside incomplete files; never remove them to fabricate completion.
The audit is a separate private file. Reopening either file grants no authority.
If handshake/scoped-audit setup fails after opening, original retained records
are drained to an unfinalized optional prefix after source closure. That prefix
has no invented terminal summary and the original setup error still fails the run.

## Hardware preparation — requires fresh permission

The gateway needs the separate `session-v2-guarded` image, not RX-v2 or legacy
H2. Existing native H2 controls still speak v1 and cannot use this image. The
[2026-10-17 recorded deployment](../fixtures/session-v2-guarded-2026-10-17.md)
is guarded-v2 with one successful audited CAN cycle. That historical receipt
does not replace fresh preflight. The ECU fixture does not need changing solely
for this gateway protocol.

For an agreed source-bound build, use a clean selected checkout and the existing
[firmware procedure](../firmware/README.md):

```sh
hil/firmware/tools/h1ctl v2-guarded-build --role gateway
```

Before flash/open/run, freshly confirm roles and exact ports, isolated 500-kbit/s
Classic-CAN wiring, two-end termination/shared ground, servo disconnected,
compatible ECU and serial ownership. Do not kill another owner. Verify the
selected build manifest/image hashes and approve the exact flash and one-cycle
action under the [safety contract](../../docs/safety/physical-bus-and-automation.md).
Historical gateway `0001` and ECU `6` assignments are examples, not fresh proof.

Only after that authorization, the separate gateway flash command is:

```sh
hil/firmware/tools/h1ctl v2-guarded-flash --role gateway \
  --port /dev/cu.usbserial-0001 --isolated-bench
```

For the separately approved single attempt:

```sh
capture_dir=$(mktemp -d "$PWD/hil/artifacts/session-v2-guarded-XXXXXX")
cargo run --locked -p cansim-esp32-serial --example session-v2-guarded-bench --offline -- \
  --port /dev/cu.usbserial-0001 --profile session-v2-guarded \
  --execute-one-cycle --isolated-bench --servo-disconnected \
  --target 725 --seconds 10 \
  --audit "$capture_dir/commands.audit" --record "$capture_dir/capture.csrs" \
  > "$capture_dir/host.log" 2>&1
cargo run --locked -p cansim-esp32-serial --example session-v2-rx-bench --offline -- \
  --inspect "$capture_dir/capture.csrs" > "$capture_dir/inspect.log" 2>&1
```

The execution flag deliberately covers Arm → one target → controller-success
observation → Disarm → capture Stop. It is not ordinary Connect. Duration is
1..30 seconds (default 10); physical target 0..1000. Synthetic mode only has its
725 fixture. No profile fallback, auto-rearm or authentication is inferred.

## Evidence and failure handling

Require zero exit status, matching source, nonzero admitted CAN frames, controller
success, confirmed Disarm/Stop, healthy required audit, acknowledged/finished
optional trace and independent offline reopen. Inspect actual status separately:
frame count/controller success do not prove ECU effect or servo movement.

Preserve the first logs/files even on failure. An observed fault/deadline causes
no new retry or hidden cleanup Disarm/Stop. Already queued/in-progress operations
cannot be preempted. Resource closure is not permission revocation or actuator
stop. Audit/trace finalizers run after source join; all results are printed even
when the original run failed. A finalized file can retain failed/unconfirmed
capture state. Do not reset/reflash/retry until the first failure is analyzed;
restoring another image needs separate authorization.

This is low-rate finite software: existing 8192-record/256-KiB source and 4-MiB
trace bounds remain. Ready-to-audit setup performs synchronous file preparation
before background intake; slow storage can delay progress and needs HIL feedback.
The deadline is checked between operations, not hard preemption of OS I/O or
storage joins. No losslessness, load/soak, indefinite capture, native/multi-source
operation, deployed firmware or physical servo proof follows from these tests.
See the [slice plan](../../docs/plans/guarded-v2-headless-bench.md).

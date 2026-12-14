# Shared wire3 background receive and export

Base synchronized main `5e24a4d` (PR154); one bounded application slice in the
approved telemetry-first batch. Compose the existing wire3 owner, exclusive
registry and offline archive; no new wire/firmware/physical access or TX route.

The shared service starts a worker and returns immediately. Reserve the shared
exclusive lease before scheduling the opener; snapshots/pages/control never
perform I/O or join a live worker. Stop is an explicit finite operation: if
already capturing, request protocol Stop once; before capture, cancel intake
rather than activate a new capture. Shutdown/drop close resources without
claiming protocol Stop. Source adapters still must bound blocking calls.

Each start explicitly sets a 1 ms..30 s maximum worker lifetime; expiry closes
resources without fabricating a clean Stop. It is a host wall-clock bound, not
a hard cancellation of in-flight OS operations. Source protocol clocks retain
the existing owner semantics. No automatic reconnect, retry or new session.
Finite retained records remain bounded by the existing config; passive pages
are <=256 records with session-specific cursors and no hidden display eviction.
The background owner retains its reservation until completed worker collection;
on drop, any still-running worker retains it until source teardown. No I/O or
storage call under a view lock.

Final source receipt and archive outcome are independent. After closed source
collection, an explicit archive job writes the existing private finite format
on another worker. Status is inspectable while storage blocks; storage failure
cannot mutate source health or hold the connection reservation. No live journal,
prefix salvage, unbounded stream, resumption or restored authority is implied.

Acceptance (red first): return while opener blocks, shared lease excludes another
owner, early Stop/cancel never activates, drop retains a blocked worker lease,
actual C-produced Ready/FD64/Stopped through background owner and archive reader,
foreign/future cursors, source failure and explicit timeout stay unconfirmed,
slow/failing export cannot hold source ownership and preserves failed receipt.
One bounded ownership/lifecycle review and final core/docs gates.

AI/API: shared typed start/status/page/stop/shutdown/collect/export operations
are the application boundary for both clients. No GUI-only implementation.
The named next slice is native provider/tool/schema/UI composition; product
endpoint and current physical preflight are still not supplied by this layer.

## Verified checkpoint

Nine focused background tests and fourteen existing finite-owner tests pass;
strict application lint and docs checks pass. The actual C5 SDK UART transcript
passes through background Stop into a finalized archive and reopens identically.
One bounded review found a separate-operation cancellation gap after Stop write.
The red third-write regression observed one extra read; rechecking Shutdown and
lifetime after the write removes it. Both shutdown and expiry variants now
preserve an unconfirmed receipt and release the port/lease correctly. Reviewer
passed inspection-only closure, without rerunning tests.

Full core gate passes; log `/tmp/c5-background-core-gate.log`.
Focused evidence: `/tmp/c5-background-tests.log`,
`/tmp/c5-background-clippy.log`, `/tmp/c5-background-docs.log`, and the red
`/tmp/c5-background-stop-race-red.log`. No serial/firmware/hardware action.
The next native/API composition must expose source status separately from
archive outcome and require explicit selected physical capture authority.

## Incremental physical recording — 2026-11-16

Base `a80fadb`, branch `codex/c5-continuous-recording`. Hardware operation is the
user's priority. This extends the physical wire3 path; synthetic ports and
C-produced fixtures test that implementation, not a new virtual feature.

Deliver a recorded receive mode through the existing workspace owner, native
Run view and shared MCP connection. Preserve finite capture and its archive.
The new mode respects the provider’s explicit source lifetime limit, with a rolling
live evidence window and a create-new incremental recording with a per-run byte
budget (4 KiB..4 GiB). File creation precedes port opening on a worker. Source
I/O, storage I/O and UI/API requests have separate owners; no disk wait or join
under source/view/workspace locks. Start grants reception, never application TX.

Every completed I/O batch contributes original records to a bounded recording
queue and compact source commitment. Released live records use absolute indices;
stale cursors report missing history rather than silently skipping it. The
incremental reader verifies ordered, integrity-checked records and pages the
verified prefix; a truncated/damaged file never becomes a finalized recording.
Only an exact source commitment can finalize the complete recording. A suffix
must never masquerade as the old complete finite receipt.

Recording exhaustion, backpressure or disk failure permanently closes that
recording's admission and remains visible independently of source health. It
does not stop reception or invent device Stop. Stop is deliberate; shutdown and
lifetime expiry close resources without confirmed Stop. Source teardown releases
its lease independently of slow storage finalization. No reconnect, retry,
automatic cleanup, linked files, firmware change or new transmit capability.

| Claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Bounded physical intake past finite caps | C wire3 fixture and generated FD64 stream, rolling offsets | Old cursor and bad sequence remain explicit | Sustained bench throughput |
| Original data survives recording | Incremental strict-reader round trip beyond 8192 records | Foreign/content-mismatched commitment, corruption/truncation | Power-loss durability on all filesystems |
| Storage cannot stall source lifecycle | Blocked/failing sink and queue saturation tests | Stop/close while writer is blocked | Arbitrary OS serial-driver stalls |
| Same UI/API authority | Workspace admission and real MCP tests, actual component tests | Stale/revoked/duplicate requests, remote path refusal | Sustained hardware behavior |

AI/API coverage: `cansim_capture_start_recorded` uses the same reviewed target,
grant and attempt counter; existing status, page and Stop observe the same owner.
Recording counters/failure/finalization and live history range are structured.
Native composition chooses recording paths; clients choose only duration and
byte budget. Final source and storage outcomes remain independently inspectable.

Verification: focused red/green tests, one bounded adversarial review of history
truth and lifecycle under storage failure, one final core gate, native Rust and
frontend gates and an inert native walkthrough. HIL follows only after current
bench/ownership confirmation with a named bounded traffic procedure. No new
physical acceptance is claimed by this plan or the existing twenty-frame run.

### Firmware limit found during integration

The production receive firmware sets `capture_end = now_us() + 30000000` on
Start. The C5 provider therefore refuses requests above 30 seconds before file
creation or port opening. The workspace status exposes that limit to UI/MCP.
The generic background owner supports up to 24 hours for future providers;
synthetic tests beyond 30 seconds do not establish C5 support. This slice delivers
incremental recording and saved-history access, not continuous hardware capture.
Longer sessions require an explicit duration negotiation with compatible firmware,
old-firmware refusal and fresh bounded HIL acceptance in the next slice.

Native gate maintenance: two existing ticket fixtures differed only in their
implementation fingerprint after PR186 changed the journal source. Updating the
fingerprint changes no ticket behavior or expected verdicts.

### Native software acceptance — 2026-11-16

An isolated `Cansim Batch Acceptance` app (port 1436, its own application-data
root) exercised Run → Capture → Recorded capture. The 64 MiB default budget and
30-second provider limit rendered correctly; Start remained disabled with the
placeholder endpoint, read-only policy and no grant. Saved recordings were
listed and read through the actual background file jobs: a synthetic C-fixture
file showed six verified records/finalized, and an interrupted fixture showed
four verified records/incomplete with no established Stop. Both were labelled
synthetic; original records are expandable. No physical source was opened,
configured, enabled, flashed or commanded. AI sharing remained off.
The walkthrough found and fixed missing visible provenance, with a failing
component assertion followed by the passing correction.

### Verification checkpoint and blocked physical acceptance

Software verification is complete for the current product code: 419 application
and 686 remaining core tests (1,105 total), core format/strict lint, 158 native
tests/native strict lint, reference Node 24.21.0/npm 11.19.0 clean install,
frontend build/full aggregate, and 397 Markdown sources. The final core report
stopped on a test still requesting 60 seconds through the newly capped C5 test
provider. That test was corrected to 30 seconds and the core test step resumed
with `cargo test --locked --workspace --exclude cansim-desktop --exclude
cansim-application --all-targets`; unchanged application results were retained.
The resumed command, focused MCP checks and affected automation lint passed.
Local logs: `target/cansim/c5-continuous/`; initial failed receipts are retained.
Named lifecycle/history review and the provider-limit follow-up have no open
P1/P2 findings. Native provenance correction has a red/green component test.

After fresh operator confirmation, one physical native Recorded capture was
attempted on 2026-11-16. Gateway 7250/ECU 7242, isolated 500k/2M CAN FD, TX4/RX5,
shared ground, termination, STB grounded, no actuator; both serial ports free.
The prepared firmware package and selected source/runner hashes matched the
commissioning manifest. A passive ECU ID confirmed expected MAC/ELF/profile,
phase 0, unused window and zero errors. No explicit reset or flash occurred.

The native capture timed out during Discover, before capture Start. No ECU
PREP/GO or application CAN burst was sent. The new recorder finalized the failed
source evidence correctly: LiveEsp32Gateway provenance, one completed local
Discover write at host 802074–802197 microseconds, no read records, zero frames,
source Failed, Stop unconfirmed. Local write success is not device receipt.
The 206-byte file and its strict-reader output are preserved under
`~/Documents/Cansim-evidence/c5-recorded-native-20261116-175135/`;
SHA-256 `8a60a123b992415972305195ec86a83e0d2a81c27382d7a2cb899155f8bf422f`.
Passive ECU preflight is under `c5-recorded-preflight-20261116-175037/`.
Original physical bytes remain local. Both ports were free afterward; native
access remains faulted, AI sharing off, and no retry or fault clearing occurred.

| Hypothesis/boundary | Current evidence | Next discriminating check |
| --- | --- | --- |
| Newly requested ECU burst causes failure | Ruled out for this attempt: never dispatched | None needed for this branch |
| USB/UART delivery or gateway response path | Local Discover write succeeded; no inbound bytes recorded | One separately reviewed, short analyser capture of gateway UART TX/RX during a connection |
| Host loses an actual response | Not established; no independent UART capture | Compare analyser response with host original bytes |
| Espressif firmware/electrical fault, or same Classic incident | Unknown; this timeout does not assign root cause | Only investigate after locating the UART boundary |

The physical happy path remained open. On 2026-12-14,
[PR187](https://github.com/floewald/cansim/pull/187) merged at `13a90b8` as
a software foundation. This leaves real FD payload acceptance, continuous
hardware operation and the cause of the earlier timeout unresolved.

### Gateway UART comparison on 2026-11-19

One standalone Discover used the product serial opener on gateway 7250 after
the bench was powered again. ECU 7242 was present and no actuator was connected.
A six-second, 2 MHz analyser capture observed gateway TX (CH1) and RX (CH2)
against shared ground. All 16 request bytes and all 50 reply bytes matched the
host observations. The correlated DiscoveryReport indicated Idle, epoch zero,
500 kbit/s nominal and 2 Mbit/s data. The host read completed about 9.8 ms
after its write returned. Evidence is local in
`~/Documents/Cansim-evidence/c5-uart-discover-20261119-YL0uDk/`.
The helper issued only Discover. This establishes a good exchange for comparison.
The Nov 16 timeout still has no simultaneous UART trace.

Wire3 timeout receipts now identify the exchange (Discover/DiscoveryReport,
Start/Ready or Stop/Stopped). The existing first-fault path carries this text
to native status, MCP and the saved summary. Original receipts keep their
historical text. The owner regression checks each pending exchange immediately
before and at the deadline, first-fault reporting, and the write count after
another poll.

A local memory-port replay fed the 50 bytes decoded from gateway TX through
the real receive owner at all 51 possible two-part split positions. Each
accepted the report and produced one Start in memory. A silent port with the
same Discover request matched the failed attempt’s host-side symptom with
one write. Replay used synthetic timing. It tests fragmentation of this
specific valid report and cannot locate the missing Nov 16 reply. Reproducer
and result are local in `~/Documents/Cansim-evidence/c5-offline-discover-20261119-xOhnVp/`.

The next physical comparison is one native recorded receive session on 7250
with the same two UART probes. The prior recording is saved. The workbench
requires operator fault review and a fresh capture grant before Start.

The operator released the saved attempt and reported that the recovery controls
looked scattered among instructions. The capture screen now groups the fault
and its next action above the CAN frame table. Settings, recording history and
diagnostics share a side inspector. A released receipt no longer causes the
footer to report an unsaved archive or a device Stop verdict. Permission and
hardware operations still use the same owner. The browser check used the
production component with a synthetic fault in light and dark themes. Native
visual acceptance of the revised layout and the new paired hardware run are
pending. Core and frontend gates passed.

### Paired native Connect on 2026-11-19

One operator grant on gateway 7250 was consumed by native Run → Capture.
Recorded mode used a 1 MiB budget and a 30 s lifetime. The host sent
Discover and Start and obtained DiscoveryReport and Ready. Gateway RX matched
all 64 host request bytes across these exchanges. Gateway TX matched all 140
host reply bytes, including a Ready split across two host reads. First
Discover write to completed report read took about 8.5 ms on the host clock.
Stop was requested from Capturing and confirmed. The reopened 959-byte
recording was finalized with 11 verified records, zero frames and no first
fault. No ECU burst was requested. Both ESP serial ports were free afterward.

The 2 MHz analyser supplied 33,239,040 of 40,000,000 requested samples and
logged USB transfer errors. Its trace ends before Stop. The Stop exchange has
host evidence only. Originals and byte comparison are local in
`~/Documents/Cansim-evidence/c5-native-uart-20261119-Fbun1q/`. This is a
successful startup comparison using the existing native backend and revised
Run UI. The intermittent Nov 16 timeout remains unexplained. Recorded-mode
acceptance with real FD payloads remains open.

# V2.4d — recorded finite background RX owner

Base `9adc2c9` (PR #45); branch `codex/session-v2-recorded-owner`.
Software-only deep lane, second recording-batch outcome.

## Outcome and acceptance

Attach the existing finite storage worker before opening the one RX source.
Send the whole attempt's settled original records directly, independently of
the evictable passive view. Preserve the current stream schema: this is not
mid-session record intervals, guarded audit, UI/native or indefinite capture.

| Boundary | Guarantee / failure rule | Evidence and near miss |
| --- | --- | --- |
| Start → recorder/source | Only a fresh accepting recorder with zero submitted entries may attach; storage preflight already completed | Refused closed/nonfresh worker never invokes source factory |
| Intake → display/storage | One real reducer/source, ordered settled records; view eviction cannot truncate recording | Actual-C fixture through existing scripted port → background owner → real stream; exact original receipt reopened after explicit finish |
| Storage → source | Nonblocking submission only; storage fault latches recording, not invented CAN loss/Stop | Blocked sink plus queue overflow; source still reaches Capturing/Stop and passive views remain responsive |
| Source close → finish | Source close/join and reservation release precede caller's explicit finish; Stop alone does not seal | Blocked sink cannot delay source Stop/join; failed source receipt remains failed offline; no receipt after source panic/open failure means no seal |

One targeted read-only review of ordering, failure truth and ownership; focused
red-first composition tests, then final `cargo xtask check`. Existing source and
format limits remain. No second reader, auto-Stop, storage retry, file write or
storage join under view/port locks. Recording is a whole-attempt opt-in at owner
creation; independent live Start/Stop intervals require a later schema contract.

## Batch checkpoint

PR #45 integrated bounded storage worker with 526-test gate and closed review.
Five attachment scenarios now pass beside six prior owner contracts, starting
with a missing-API red:
actual-C whole-prefix persistence despite display eviction, blocked/overflowed
storage with independent source Stop, nonfresh-recorder refusal before opening,
read failure/panic preserving faulted or incomplete offline results, and
open failure/drop without a sealable receipt. Queue
overflow uses a synchronized source action and delimiter-only original bytes;
it changes no CAN horizon and claims no physical traffic. Next focused command:
`cargo test --locked -p cansim-application --test session_v2_background_contract --offline`.
Eight existing recorder-worker contracts also pass. One targeted review of the
owner/recorder lifecycle passes without actionable findings (reviewer reran ten
contracts; final focused suite includes the additional open-failure case).
`cargo xtask check` passes: 531 Rust tests, format/warnings-denied lint and 188
Markdown files, `/tmp/cansim-v2-recorded-owner-final.log`. After that gate, the
open-failure test gained an explicit factory-entered barrier so cancellation
cannot substitute for the named scenario; the full eleven-case focused owner
suite passes again. No production change followed the full gate. Whitespace
and final documentation checks pass. Native/platform/load/firmware/HIL and
indefinite storage remain unproven. Next batch slice is CLI composition, not UI.
UI stays open. After this, assess the smallest CLI composition and the remaining
guarded/long-running format gates; no physical run is authorized by this plan.

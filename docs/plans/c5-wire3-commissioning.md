# Wire3 commissioning capture command

Base synchronized main `ae7e1f0` (PR155). Small tracer-bullet entry point using
exactly the shared background owner and serial adapter; no new transport or
product UI/AI authority. Make the next physical proof reproducible before native
provider integration. No physical execution is authorized by this software plan.

`session-v3-rx-bench --demo --archive NEW_FILE` runs actual SDK-produced fixture
bytes offline. Hardware mode requires explicit port, isolated/no-actuator flags,
new archive destination and capture duration 500..10000 ms. Fixed C5 profile
500k nominal / 2M data, fresh correlation nonce, one Discover/Start/Stop, no
application CAN TX, reset, retry, fallback or ECU control. Normal-mode controller
ACK/error signaling is explicit. READY and terminal result are structured JSON;
recording success cannot imply source success. Save failed receipts too. Resource
lifetime and export waits bounded; partial/missing archive never reported complete.

Red-first tests: argument modes cannot mix, bounds/duplicate options rejected,
existing destination refused before opener, demo actual SDK bytes clean Stop and
exact archive reopen, source fault archive remains faulted. One bounded review
of physical opt-in and failure propagation; targeted example/application tests,
format/docs/lint and final core gate. Hardware confirmation, source-bound image
manifests and actual flash/test remain a separate HIL gate. Native/MCP provider
and desktop Run integration remain next after this commissioning proof.

Offline `--inspect FILE` uses the strict existing reader and projects at most 256
admitted frames with complete payload, record index and original clocks; omissions
explicit. JSON schema 1 and nonzero failures support CLI/AI commissioning. This
is not new MCP authority. See the [guide](../user-guide/c5-wire3-commissioning.md).

## Verification checkpoint

Five focused tests pass, covering explicit modes/bounds, pre-open destination
refusal, exact demo/failed receipt reopen, missing Ready/Stop, later read failure,
destination race and failed storage. Strict example lint passes. An actual CLI
process emits ready/source_closed/terminal and strict inspect reopens its two
FD64 payloads unchanged. Bounded reviewer inspection passed with no P1/P2
findings; it did not rerun tests or hardware. Logs are local under
`/tmp/c5-commissioning-*`. The full core gate passed its formatting/lint/test stages, then found one
incorrect relative documentation link. Corrected that link and reran the docs
gate successfully; executable code did not change. Pinned gateway/ECU builds
again match their previously verified hashes. No physical action has run.

# LOCAL-001 executable timeout tracer

Base d95a94d; branch codex/local-ticket-timeout. Deep-lane finite virtual
behavior, UI and MCP slice. Implements the owned ticket's fixed scenario, not
an arbitrary ticket compiler, Jira connection, HIL or a new scripting engine.

Use the existing VirtualCanSession clock/scheduler and real journal. At 100 ms
intervals a source emits status on the named virtual bus. A receiver-layer gate
records suppression separately from bus observations. Deadline arrival cases
inject a valid frame or the nearest identity/form/length mismatch at 500 ms.
Input-phase source work precedes Publish-phase freshness checks. A small core
freshness reducer uses monotonic virtual time and checked deadline arithmetic;
the ticket's application composition owns filtering, decoding and assertions.

Each bounded run returns scenario/model versions, bundled definition digest,
original frame references/bytes, receiver delivery decisions and evaluations.
The faulty fixture has a 400 ms timeout; corrected is 300 ms. A separate oracle
uses the ticket's required deadline, never the model's configured timeout.
An explicit evidence-gap case omits receiver observations in a named interval
and yields Inconclusive, even though the synthetic source is known. Complete
virtual evidence is not a claim about electrical CAN or a physical fault.

UI/native and MCP invoke the same finite application function and JSON
projection. MCP requires virtual-control permission. The isolated run does not
mutate the attached workspace; report identity labels that scope. Unknown model,
case or fields refuse; reports contain exact decimal clock/sequence strings.
The local ticket is saved as an owned Markdown artifact; arbitrary scenario file
loading, durable result files, batch execution and Jira remain follow-up work.

Acceptance: red-first reducer and real-session composition tests; 300/400 ms
failure/pass, exact deadline, wrong bus/identifier/form/length, preserved last
value and evidence gap; deterministic repeats and invalid time/overflow; actual
MCP bridge permission and projection parity; native DTO/frontend fixture plus
component duplicate-call/error tests. One bounded independent risk review; core,
affected native/frontend and docs gates. Native visual walkthrough remains
separate. AI/API impact: covered for this fixed isolated tracer, not a general
scenario editor or the active workspace.

Batch: integrate this tracer, then proceed to native ASC read/write with owned
and independent fixtures. Other eligible follow-ups are in the ticket workflow;
stop for genuine external requirements, not routine implementation ordering.

## Evidence and review

| Acceptance / boundary | Evidence and near miss | Still unproven |
| --- | --- | --- |
| Virtual bus → receiver → deadline oracle | Application `local_ticket` tests exercise real delivery, 300/400 ms disagreement, exact-deadline replacement and four wrong identities/forms | Arbitrary ticket models, physical timing |
| Freshness clock | Core `freshness` tests refuse backwards time, zero timeout and deadline overflow without partial mutation | Scheduler/platform latency |
| Shared report → native/UI/MCP | Native producer fixture, real bridge and modern protocol tests; frontend duplicate-run/error/gap rendering cases | Native visual walkthrough |
| Source identity and evidence gaps | Nonempty source-profile digest, omitted range/counts and inconclusive verdict; complete repeats equal | Executable hash, durable report storage |

One bounded adversarial review found missing implementation identity and hidden
fault/gap intervals in the UI. Both were repaired and the same reviewer closed
the findings. Source-profile SHA256 is explicitly narrower than an executable
hash. The complete core gate also found an obsolete tool-count expectation;
the updated test now executes the new tool through the modern protocol.

Final verification: `cargo xtask check` passes (core formatting, strict lint,
all non-desktop workspace tests and 367 Markdown files). Native suite: 132 tests
passed; affected identity fixture test rerun after the review repair, with strict
native Clippy passing. Reference Node24.21.0: frontend build and complete
`test:frontend` aggregate pass. Browserless checks do not prove native rendering.
Logs are local `/tmp/local-ticket-*`; PR records the exact tested code commit.

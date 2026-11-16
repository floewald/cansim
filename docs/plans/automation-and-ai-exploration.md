# Automation, panels, and AI exploration

## Status

Discussion document only. CAPL is frequently used in the intended work context,
but Cansim will not aim to execute CAPL. This document separates the jobs CAPL
often performs so we can replace each with an appropriate, safer mechanism.

## The four responsibilities

```text
Declarative workspace artifacts
  ├─ panels
  ├─ simple virtual ECU/scenario behavior
  └─ test scenarios
            ↓
Application automation facade + capability policy + audit
       ↑              ↑              ↑
 Python SDK       MCP adapter    future chat/CLI
```

No client gets direct transport access. The application layer remains
responsible for simulation timing, recording, physical arming, limits, and
audit events.

## Proposed division of responsibility

| Need | Best initial form | Advantages | Limits / risks |
| --- | --- | --- | --- |
| Dashboards and controls | Declarative panel schema | Git-diffable, validated, previewable, approachable, and AI-generatable. | Needs a deliberate widget/binding vocabulary. |
| Periodic traffic, simple reactions, faults | Declarative ECU/scenario rules | Deterministic virtual time; understandable without programming. | Cannot express every unusual algorithm. |
| Complex simulations, tests, analysis | Python SDK or managed external worker | Familiar language and ecosystem; engine stays resilient if a script crashes. | Python is not a sandbox; naive time/concurrency can break determinism. |
| Tool/AI control | Versioned local typed API, with MCP as an adapter | Works with multiple clients/models; testable without an LLM. | Requires careful capability, versioning, and privacy design. |

## Panels should not be Python programs

A panel should declare known widgets—signal display, gauge, plot, table,
indicator, button, message editor—and bind them to qualified network signals or
application commands. A button requests an action; it does not run arbitrary UI
code. The application policy then decides whether the command is allowed,
virtual-only, rate-limited, armed, and audited.

This enables a useful AI workflow:

```text
request → generated panel/scenario proposal → schema validation
        → virtual dry-run → preview/diff → explicit user apply
```

Markdown function guides are useful for humans and AI context, but the source
of truth must be a versioned machine-readable schema and typed command
definitions. Documentation should be generated from or checked against those
definitions so it cannot drift.

## Python direction

Python should be an external, versioned client SDK or managed worker—not an
embedded interpreter inside the Rust engine. It calls the same application API
as other clients. This improves isolation and lets scripts be developed/tested
with normal Python tooling.

For deterministic virtual behavior, the engine owns clocks and scheduling.
Python later receives explicit virtual-time operations rather than relying on
wall-clock `sleep`, uncontrolled threads, or arbitrary callbacks. Python is
trusted workspace code only after explicit approval; it is not a security
sandbox and is never responsible for wire-time-critical physical scheduling.

## AI-ready now; embedded chat later

The recommended first AI interface is a local structured API plus a small
MCP adapter. Start with read-only, virtual-session tools and resources; then
allow reviewed artifact proposals and audited virtual write actions.

An in-app chat dock is **not** an early feature. It would prematurely require
model-provider, account/key, billing, privacy, context-packing, transcript,
prompt-injection, and support decisions. Existing external clients can prove
whether AI workflows are valuable while Cansim remains provider-neutral.

If a chat dock is later justified, it is simply another client of the same API
and policy layer. It receives no special transport or hardware permission.

## Safety and privacy questions to decide in F5

1. Must all automation and AI use remain local/offline?
2. If a company-approved model is allowed, what data may leave the workstation?
3. Are imported ARXML/K-Matrix-derived files, DBC comments, traces, and scripts
   treated as confidential by default? (Recommended: yes.)
4. Which actions are read-only, virtual-write, physical-preparation, and
   physical-transmit?
5. Which physical actions always need per-action human confirmation?

All imported artifacts are data, never instructions. They must not cause a
model or script to take action merely because text within them says so.


## Accepted pilot readiness preparation — 2026-11-16

The discussion above is historical direction. This bounded implementation uses
the existing MCP/CLI, not a new SDK or model provider. Base `13690f7` (PR184),
branch `codex/pilot-readiness-check`. Deliver a Python-standard-library readiness
checker beside the existing engineering rehearsal. It accepts an explicit local
binary directory, runs from an outside-checkout temporary cwd, checks MCP
initialize/tools/capabilities/embedded guide, verifies read-only discovery and
virtual-control refusal, and emits a versioned JSON receipt with executable
hashes and observed server version. CLI help establishes executable launch,
not a fabricated version or same-source provenance.

Default is no simulation. An explicit `--virtual` opts into the existing local
virtual rehearsal and the embedded mixed FD example, checking original values
rather than merely successful exit. Never connect to desktop, enumerate/open
hardware, copy environment credentials/settings/recordings or register clients.
Emit a manual MCP configuration with the actual absolute companion path and no
credential/control flag. Report that moving the kit requires regenerating this
path. The checker requires Python 3.9+; the MCP executable itself does not.

This is installation preparation, not an installer or binary provenance proof.
No signing/notarization, Windows build, clean-machine/AI-client certification or
complete desktop distribution is claimed. A reproducible app kit and signed
release require a separate supported-platform/distribution decision; do not
invent credential or packaging policy here.

TDD: missing binaries, malformed/mismatched replies, default permission refusal,
false virtual result and timeout handling through bounded subprocess tests.
Run actual built CLI/MCP plus copied checker/rehearsal/examples in a new path
with spaces, outside the checkout. Run default and explicit virtual checks;
compare executable hashes. One focused review of false-success/permission and
secret/config handling. Relevant final gate: Python tests, actual subprocess
smoke, docs/diff; unchanged Rust/native/frontend gates stay the PR183 evidence.
AI/API impact: JSON readiness receipt and manual read-only stdio config work
without provider-specific skills. Embedded tools remain the source of semantics.


Review found a P2 in the initial helper: timing out the immediate process did
not bound reader-thread joins when descendants kept output pipes open. The
repair uses one owned POSIX process group and a deadline over both child exit
and pipe draining, with group cleanup. Windows is explicitly refused until an
equivalent tested process-tree mechanism exists; the current macOS pilot does
not justify an untested portability claim. Regression must cover an exited
parent with inherited descendant pipes, not only a sleeping direct child.

Acceptance completed: eight focused Python tests pass with resource warnings as
errors, including the inherited-pipe regression; focused review confirmed the
P2 closed. Release CLI/MCP and copied examples passed default and explicit
virtual checks from a relocated path with spaces, outside the checkout. The
receipt observed MCP package 0.1.0 and protocol 2025-11-25; executable hashes
were unchanged across checks. Evidence is under
`target/cansim/pilot-readiness/` (local generated output, not committed).
No hardware, desktop attachment, credentials or client registration was used.
Linux is implemented but this receipt is macOS-only; Windows is refused.

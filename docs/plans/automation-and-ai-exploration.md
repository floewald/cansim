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

# Product vision and scope

## Vision

Build a professional desktop workbench that engineers can choose in place of
CANoe for the workflows Cansim supports. The first supported workflow should
be usable on a colleague’s bench from setup through diagnosis and saved evidence.
A clear trace, trustworthy recording and replay, flexible simulation and
approachable automation serve both daily engineering work and learning.

The product is simulator-first. A fully virtual CAN network is a first-class
environment for exploration, tests, demos, and AI-assisted automation. The
ESP32 bench then verifies the same behavior on a physical bus.

## AI-operable by design

AI-driven operation is a core product pillar, alongside the human workbench.
The target is that an authorized client can configure workspaces and panels,
operate simulations/measurements, inspect original evidence, analyze recordings,
run tests and produce results through structured application services. It must
not depend on screen scraping or a provider-specific chat implementation.
Human UI and automation use the same semantics, owned sessions and evidence;
MCP is a client adapter, not a second engine or a separate business-logic layer.

This is a product target, not a claim of complete current API coverage. The
MCP adapter supports a separate finite virtual session or explicit shared
desktop attachment, including managed virtual recording jobs and original-fact
inspection. Broader authoring/measurement/test workflows remain pending.
Every new feature applies the
[AI/API impact check](../engineering/harness.md#aiapi-impact-check), including
its supported contract, tests and maintained documentation. Automation never
creates permission: sensitive data and physical actions retain explicit scope,
human approval where required, ownership, audit and fault guards.

Workspace settings select the physical capture approval policy; saved
configuration never restores live hardware authority. A target workflow is
[ticket reproduction](../plans/ticket-reproduction-workflow.md): turn an issue,
supported ARXML definitions and explicit test behavior into a repeatable scenario
and original-evidence report, usable through the UI or an authorized AI client.
The general workflow remains planned; owned local regression cases and bounded
comparisons are implemented. Virtual execution comes first, with physical
stimulus governed separately from receive-only capture.

Tickets may be Cansim-owned local examples. Jira has an optional offline
import/draft foundation; live authentication/publication remains future work.
Neither is a prerequisite for local tests. The ticket supplies behavior and
failure conditions for a validated scenario. Prioritize deterministic failure/pass regressions and
autonomously testable interchange before milestones requiring company access.
Native bidirectional CANoe-compatible artifact support is a product target,
delivered as tested format profiles with explicit losses. Full project migration
remains discovery work; exporting a recording does not export executable models.

## Initial product wedge

- Connect to a virtual CAN bus and show a live trace.
- Support Classic CAN and CAN FD in the virtual workbench.
- Send single and cyclic frames.
- Record and replay traffic with faithful timestamps.
- Import a DBC and decode messages and signals.
- Run simple simulated ECUs with a deterministic virtual clock.
- Expose the engine through a local structured automation API.

## Direction, not an early promise

Expand the workbench workflow by workflow across CAN, CAN FD, diagnostics,
testing, signal panels and real interfaces. Use the same interaction patterns
as coverage grows. Each release describes the workflows and interfaces it
supports.
Network setup should leave room for other communication protocols and mixed
setups; the present virtual topology remains CAN-specific, and this direction
does not imply support for another protocol or a general topology editor.

## Explicit non-goals for the first releases

- Faithful execution of CAPL.
- Opening or reproducing arbitrary CANoe `.cfg` projects.
- Production-vehicle or safety-critical operation.
- A hardware bench required for normal development or test runs.
- Broad protocol support before classic CAN behavior is trustworthy.

## Success measures

- A new user can learn CAN through the virtual example network without wiring.
- A known trace produces the same decoded output every run.
- A supported engineering workflow can be performed by a human or authorized
  AI client through the same application semantics, with documented exceptions.
- The ESP32 bench validates a documented end-to-end scenario.
- A user can move common interchange artifacts between Cansim and Vector where
  format support is explicitly promised.

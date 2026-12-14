# Cansim documentation

## Status vocabulary

For the current checkpoint and next action, use the
[current-work handoff](plans/current-work.md). Product status belongs in the
[capability map](product/capability-and-decision-map.md), not another copy here.

To keep planning useful without presenting plans as software, documents use
these meanings:

- **Implemented** means behavior exists in the repository and has its stated
  verification.
- **Approved target** means we agreed on the direction, but implementation may
  still be blocked by prerequisite decisions.
- **Candidate / proposed** means it is an option or a detailed plan that has
  not become a final contract.

## Choose a route

Read the entry for the task, then only the contracts its boundary affects.
Selected instruction files must be read completely. This is routing, not
permission to omit a relevant safety or architecture contract. Routine UI/docs
work does not need every architecture/history document; changes to ownership,
protocol semantics or authority do.

| If you want to… | Start here |
| --- | --- |
| Inspect CAN FD definitions in ARXML | [Wide FD matrix](plans/wide-fd-matrix.md), [desktop explorer](user-guide/motor-workspace.md#explore-the-servo-matrix) and [read-only MCP inspection](user-guide/virtual-ai-automation.md). |
| Extend the C5 CAN FD receive wire | [Wire 3.0 contract](architecture/gateway-packet-v3.md) and [codec slice](plans/c5-fd-wire-v3.md): offline C/Rust composition; the [finite receive owner](architecture/gateway-receive-owner-v3.md) and [portable receive runtime](architecture/gateway-receive-runtime-v3.md) adds source/recording seams, no product or hardware activation. |
| Run finite C5 capture without blocking clients | [Shared background operations](architecture/gateway-background-receive-v3.md) and [slice plan](plans/c5-background-receive.md): cooperative source lifecycle and independent archive jobs; shared native/MCP composition through the capture workspace. |
| Capture/reopen a finite C5 commissioning receipt | [Commissioning command](user-guide/c5-wire3-commissioning.md): offline demo and strict historical JSON; physical execution requires separate current HIL preflight. |
| Prepare finite C5 ECU telemetry | [Fixture guide](../hil/firmware/c5-fd-reference/telemetry/README.md) and [finite fixture plan](plans/c5-finite-ecu-telemetry.md): explicit twenty-frame authorization, offline-tested firmware and host runner; physical deployment separate. |
| Understand what Cansim will do | [Product vision](product/vision-and-scope.md), then the [capability map](product/capability-and-decision-map.md). |
| Run the engineering bench or prepare FD and LIN HIL | [Engineering bench walkthrough](user-guide/engineering-bench-preparation.md), virtual-only commands, expected trace and physical gates. |
| Run or show the current demo | [Engineering workbench](user-guide/workbench-reset.md), then the [portable Door project](user-guide/portable-door-project.md). The [legacy demo reference](user-guide/demo-getting-started.md) uses a separate shell. |
| Use packaged AI workflows | [Executable workflow guide](user-guide/packaged-ai-workflows.md): MCP discovery, embedded examples, connection scope and stop conditions without a source checkout. |
| Test the virtual servo demo and its UI | [Servo demo user test](user-guide/servo-demo-user-test.md): step-by-step matrix, run, trace, save/reopen and feedback checklist. |
| Complete one beginner engineering workflow | [First engineering exercise](user-guide/first-engineering-exercise.md): Python panel→Start/target/Advance→chart/raw reference→Stop/Save→original facts, with shared-desktop AI equivalents; no hardware. |
| Start/stop the ESP measurement and find its charts | [Measurement workspace](user-guide/measurement-workspace.md): configured Start review, live panes, development evidence defaults and independent completion outcomes. |
| Define and run the first saved virtual motor workspace | [Python-defined workspace](user-guide/motor-workspace.md): explicit generation, native validation, finite CLI execution and a manually stepped Bench panel; physical servo remains separate. |
| Open the portable Door CAN project | [Portable Door project](user-guide/portable-door-project.md): validated relative sources, virtual execution and raw-linked signal evidence. |
| Create your first config and panel in Python | [Panel quickstart](user-guide/python-panel-quickstart.md): complete no-import config/layout example, generate, validate and run virtually without hardware. |
| Use the legacy pane/detachment controls | [Workbench layout](user-guide/workbench-layout.md): presentation-only docking, exact source identity and close/re-dock semantics; no hardware authority. |
| Use the engineering workbench | [Engineering workbench](user-guide/workbench-reset.md): default Bench/Tickets/Run entry, Controls/Signals/Nodes, real virtual data and light/dark themes. |
| Validate a capture workspace proposal | [Inert capture definition](user-guide/capture-workspace-definition.md): strict JSON, three saved policies, shared read-only MCP/CLI; no live grant or port open. |
| Operate a finite C5 capture with UI or AI | [C5 capture workspace](user-guide/c5-capture-workspace.md): saved settings, separate operator approval, common native/MCP owner and bounded evidence/export; physical acceptance pending. |
| Plan workspace AI permission and ticket reproduction | [Workspace automation policy](architecture/workspace-automation-policy.md) and [ticket workflow](plans/ticket-reproduction-workflow.md): approved target; settings are policy, not a live hardware grant. |
| Open or save an offline ASC/BLF trace | [Offline trace files](user-guide/offline-trace-files.md): small native profiles, original source references and explicit frames-only loss acceptance. |
| Inspect Jira response data and prepare a result | [Offline Jira ticket](user-guide/jira-ticket.md): owned example, native/MCP import and inert comment drafts; no live connection or publication. |
| Run an owned failure/regression example | [LOCAL-001 timeout ticket](user-guide/local-ticket.md): finite virtual fail/pass/inconclusive reports and bounded profile comparisons through Tickets, command line or MCP; no Jira or hardware required. |
| Let an AI client inspect or operate a virtual workspace | [Local MCP automation](user-guide/virtual-ai-automation.md): explicit shared-desktop or separate standalone mode, read-only default, revocable virtual-control access and bounded raw-linked results; finite C5 capture is a separate operator-granted profile. |
| Present the physical CAN learning demo | [Presenter checklist](user-guide/live-can-demo.md): code tour, expected telemetry, gateway probes, bounded live acquisition and labelled historical fallback. Fresh operator confirmation required. |
| Change future recording destination/size limits | [Recording storage settings](user-guide/recording-storage.md). Bound at guarded-v2 Connect; no change to active writers or command audit. |
| Record/reopen the finite RX-v2 software demo | [RX-v2 recording commands](user-guide/session-v2-recording.md). Post-close archive or incremental synthetic stream, not hardware integration. |
| Record beyond the finite RX journal limit | [Growing RX software demo](user-guide/growing-rx-recording.md): real application intake/worker/store, paced synthetic peer, explicit byte policy and bounded reopen; not native/HIL acceptance. |
| Measure recording load without hardware | [Recording load probe](user-guide/recording-load-probe.md): disk-independent RX bursts/delayed writer plus bounded configured Classic/FD snapshot measurements; distinguish source, storage and host timing. |
| Design a workbench workflow or visual direction | [Workbench design practice](engineering/workbench-design.md): task-first concepts, light/dark review, state clarity, and AI/API boundaries. The [offline concept](design/workbench-concept.html) is a synthetic proposal. |
| Contribute or review a change | [Developer getting started](development/getting-started.md), then the [local quality gate](development/local-quality-gate.md). |
| Choose the right engineering or HIL workflow | [Workflows and rules](engineering/workflows-and-rules.md), then the detailed [engineering harness](engineering/harness.md). |
| Start a branch, finish a slice or merge it | [Git workflow](engineering/git-workflow.md): scope, evidence, merge approval, GitHub integration and local sync. Product versioning remains deferred. |
| Investigate a failure without guessing its cause | [Diagnostic analysis workflow](engineering/diagnostic-analysis.md), with the [gateway startup example](plans/gateway-startup-diagnostics.md). |
| Read native connection timing and app identity | [Native connection diagnostics](development/native-connection-diagnostics.md): optional companion, separate clocks and explicit limits; inspection opens no hardware. |
| Export a private diagnostic bundle | [Local support report](user-guide/local-support-report.md): closed native attempt, sanitized defaults and explicit sensitive attachments; no upload or hardware action. |
| Configure a CAN network/channel | [Hardware bindings](user-guide/can-hardware-setup.md): provider/endpoint/channel intent with explicit local Save/Load; Classic and fixed C5 FD configuration; C5 has a separate finite capture workspace, no implicit connection or authority. |
| Understand an accepted architectural boundary | [Architecture overview](architecture/overview.md), [simulation contract](architecture/simulation-contract.md), and the [ADR index](adr/README.md). |
| Understand the first end-to-end slice | [Contract stack and tracer bullets](plans/contract-stack-and-tracer-bullets.md), then the [motor fixture](fixtures/motor-v1.md). |
| Learn how bits, payloads, ESP code and architecture fit together | [From bits to Cansim](learning/from-bits-to-cansim.md): UART/CAN timing, pins, one motor payload, code-reading exercises and concrete replacement boundaries. |
| Learn the domain concepts | [Current demo explained](learning/current-demo-map.md), [CAN fundamentals](learning/can-fundamentals.md), [frames to signal analysis](learning/trace-and-signal-analysis.md), [simulation and HIL](learning/simulation-and-hil.md), [UART/PulseView capture walkthrough](learning/uart-capture-walkthrough.md), and [LIN fundamentals](learning/lin-fundamentals.md). |
| Work with the isolated ESP32 bench | [HIL guide](../hil/README.md). Hardware is opt-in and not needed for normal development. |

## Recurring agent workflows

These repository skills are short routing instructions, not parallel harnesses:

| Task | Skill | Authoritative detail |
| --- | --- | --- |
| Diagnose an unexpected result | [cansim-diagnose](../.agents/skills/cansim-diagnose/SKILL.md) | [Diagnostic analysis](engineering/diagnostic-analysis.md); affected contract and original evidence. |
| Prepare or perform an authorized hardware verification | [cansim-hil-verify](../.agents/skills/cansim-hil-verify/SKILL.md) | [Safety](safety/physical-bus-and-automation.md), [HIL entry point](../hil/README.md), selected procedure. |
| Explore or assess a substantial workbench design | [cansim-workbench-design](../.agents/skills/cansim-workbench-design/SKILL.md) | [Workbench design practice](engineering/workbench-design.md); same delivery and safety boundaries. |
| Implement and hand off one bounded slice | [cansim-deliver-slice](../.agents/skills/cansim-deliver-slice/SKILL.md) | [Harness](engineering/harness.md), selected plan and boundary contracts. |
| Continue an agreed batch across sequential PRs | [cansim-continue-delivery](../.agents/skills/cansim-continue-delivery/SKILL.md) | [Batch integration](engineering/git-workflow.md#authorized-multi-slice-batches); same per-slice harness and authority. |

The skill frontmatter supports discovery; ordinary Markdown headings do not
automatically load related documents. Source files need clear local comments
and contract links, not skill-style headers. Keep each rule in its owning
document and route to it. Validate routing changes with the
[skill checks](engineering/skill-routing-checks.md).

## How the planning documents fit together

| Document | Role |
| --- | --- |
| [Capability and decision map](product/capability-and-decision-map.md) | Product-level value, current status, and major trade-offs. |
| [Backlog](backlog.md) | Ordered work queue and dependencies. |
| [Current-work handoff](plans/current-work.md) | One short resumption pointer: branch, checkpoint, next action and unresolved limits. Not hardware permission. |
| [Milestone roadmap](plans/mvp-milestone-roadmap.md) | User-visible completion criteria; priority stays in the backlog. |
| [Feature decisions](plans/open-fundamental-decisions.md) | Choices and external prerequisites for future features; completed foundation choices stay resolved. |
| [Historical foundation walkthrough](plans/decision-walkthrough.md) | Earlier design questions; use the feature dashboard for current gates. |
| [Architecture overview](architecture/overview.md) | Accepted current boundaries and dependency direction. |
| [Plans](plans/README.md) | Reviewable plans for a particular risky or non-trivial slice. |

Archived checkpoint narratives are retained in the
[backlog history](backlog-history-2026-11-15.md) and
[handoff history](plans/current-work-history-2026-11-15.md). They preserve evidence
and legacy item IDs, not active priority or hardware permission.

## Documentation as a product artifact

Markdown in this repository is the source of truth. A behavior change must
update the relevant architecture, developer, and user-facing documentation in
the same slice. Generated PDFs may be created under `docs/generated/`; that
directory is intentionally ignored by Git so that source Markdown remains
reviewable.

- [Native bounded ASC import/export](user-guide/asc-interchange.md) — offline frames, source identity and explicit export losses.

- [Native bounded BLF import/export](user-guide/blf-interchange.md) — binary codec and AI access, with a separate native file/save view.

Capture workspace runtime: [authority and evidence owner](architecture/capture-workspace-owner.md).

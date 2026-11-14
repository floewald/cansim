# Cansim user guide

Start with the [engineering workbench](workbench-reset.md), the default native
Bench → Tickets (optional) → Run interface. Virtual operation needs no ESP,
servo or Jira account. The [capability map](../product/capability-and-decision-map.md)
separates implemented profiles from remaining work; the
[glossary](../learning/glossary.md) explains the shared engineering vocabulary.

## Choose a workflow

| Goal | Guide |
| --- | --- |
| Start, edit a bench/panel and inspect a run | [Engineering workbench](workbench-reset.md) |
| Open an example portable project with named signals | [Door project](portable-door-project.md) and [engineering walkthrough](engineering-bench-preparation.md) |
| Write separate Python config and panel definitions | [Panel quickstart](python-panel-quickstart.md) |
| Run a known failing/corrected test | [Local ticket checks](local-ticket.md) in Tickets |
| Inspect a saved Jira response and draft a result | [Offline Jira](jira-ticket.md) in Tickets; no live connection/publication |
| Connect an AI client | [Packaged workflows](packaged-ai-workflows.md), then [shared/standalone MCP details](virtual-ai-automation.md) |
| Learn raw Classic/FD traffic without the desktop | [Virtual motor CLI tracer](virtual-motor-tracer.md) |
| Inspect/export external ASC/BLF files | [Offline trace files](offline-trace-files.md), currently in the legacy tool shell |
| Prepare finite C5 capture | [C5 capture workspace](c5-capture-workspace.md), currently in the legacy tool shell; separate HIL acceptance/authority |

The default workbench exposes motor recording and saved recording review.
Configured additional-node runs currently do not record, and their MCP execution
is isolated from the live configured Run view. A chart is not proof of saved
capture completeness. The relevant guides describe each profile separately.

## Legacy guides

The [older demo reference](demo-getting-started.md) explains how to launch the
explicit `tauri.legacy.conf.json` shell. Older Operate/Analysis navigation,
[first exercise](first-engineering-exercise.md), [pane layout](workbench-layout.md)
and [servo review checklist](servo-demo-user-test.md) remain labelled references;
they are not the default workbench's click path. Do not transfer live authority
or assume a second native app attaches to the first app's run.

## Hardware boundary

Physical work requires the current selected target, capabilities, ownership and
explicit authority under the [HIL procedures](../../hil/README.md). Historical
servo/CAN evidence is not permission for a new attempt. Cansim is not a
production-vehicle or safety-critical tool; ordinary development stays virtual.

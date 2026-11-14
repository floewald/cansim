# Ticket reproduction through a workspace scenario

Status: requested product direction, 2026-11-14; not yet an executable general
ticket runner. The user wants an engineer or AI to turn an issue into a repeatable
experiment once the relevant ARXML is available. Begin with owned toy data and
the supported importer profile; a company file is not required to start design
or virtual tests. Broader AUTOSAR coverage requires explicit importer support.

## One workflow for a human or an AI

1. Select the workspace and attach a ticket reference plus the observed symptom.
   Keep imported ARXML separate from Cansim-owned configuration and scenarios.
   Resolve exact network/message/signal identities and retain the definition
   revision/digest. Unsupported or ambiguous definitions stop validation.
2. Write an executable scenario with initial conditions, participating ECU/model
   versions, stimulus sequence, values, units, timing, duration and any controlled
   fault. Include the expected observation, tolerance/deadline and a precise
   failure predicate. Ticket prose alone is not an executable specification.
3. Validate and run virtually first through the same application services used
   by the UI and MCP. A model must implement the relevant behavior. ARXML defines
   communication data; it does not supply arbitrary ECU behavior or guarantee
   that a real hardware fault can be simulated.
4. Where supported and useful, execute the scenario on an explicitly selected
   HIL setup under its workspace policy and a current live grant. A receive-only
   grant cannot replay stimulus frames, command an ECU, flash or reset hardware.
   Physical application traffic needs a separately supported active-run profile.
5. Produce a local evidence report: ticket/scenario/definition/build identities,
   parameters and seed where relevant, run mode, selected target, original trace
   ranges, decoded assertions, recording health, clocks, actual completion and
   verdict. Keep expected failure, reproduced symptom, symptom not observed,
   setup failure and inconclusive/missing evidence distinct. A clean bounded run
   does not prove an intermittent defect fixed.
6. Save the validated scenario as a regression test. Rerun it on a changed build
   and compare equivalent evidence. Publishing reports or modifying an external
   ticket is a separate explicit action, not part of capture authorization.

## Delivery order and first acceptance

1. Finish the C5 receive workspace/UI/MCP integration and its
   [workspace automation policy](../architecture/workspace-automation-policy.md).
2. Build one owned virtual ARXML-backed ticket example using the existing
   virtual scenario/behavior engine, not a new scripting runtime. Pick a concrete controlled
   missing/late response behavior, explicit deadline and a matching model.
3. Prove a failing case, nearest passing case and inconclusive case with missing
   evidence through the same structured UI/API operation. Link assertions to
   original frames; signal charts alone are not evidence of frame absence.
4. Add bounded batch runs and saved comparison reports only after the single
   scenario result is trustworthy. Duration/count/storage/stop criteria stay
   explicit; no uncontrolled retry-until-success loop.
5. Select a real ticket/approved definition and supported physical stimulus
   profile for the first HIL reproduction. No external ticket connector or
   physical transmission is authorized by this roadmap.

This extends [ECU evidence and replay](ecu-record-and-replay-direction.md):
historical playback, scenario reproduction and deterministic software execution
remain distinct. Automation may make an experiment repeatable; it cannot prove
an unknown root cause merely by running it many times.

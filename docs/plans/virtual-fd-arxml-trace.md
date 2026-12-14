# Virtual CAN FD ARXML-to-trace tracer

The [later importer extension](wide-fd-matrix.md) adds other
FD wire lengths. The executable tracer below still uses its 16-byte fixture.

Branch `codex/virtual-fd-arxml-trace` from synchronized main `7294778`
(PR136). The user authorized a software batch toward a colleague's CAN FD and
LIN setup; the immediate physical servo demo and usable UI remain priorities.

## Outcome

Extend the current strict one-channel ARXML profile to explicitly identified
16-byte CAN FD data frames, in addition to existing Classic data frames. Require
both in-document `CAN-FRAME-RX-BEHAVIOR` and `CAN-FRAME-TX-BEHAVIOR` on an FD
triggering to state `CAN-FD`; reject missing, conflicting or unsupported forms
rather than infer form from size. Retain Classic tag-absent behavior. For this
tracer, accept only exactly 16 bytes for FD, with bounded unsigned little-endian
signals; frame/PDU bounds cover bit positions 0–127. Preserve message identity,
form, raw facts, exact conversion semantics, labels and existing DBC behavior.
Other FD lengths, generic AUTOSAR, declared validity, real colleague matrices
and physical CAN FD are not claimed.

Create a separate Cansim-owned synthetic FD fixture and matching ARXML, with a
nonzero 16-bit value beyond byte eight; run a real bounded virtual CAN FD frame
through `VirtualCanSession` and the actual definition decoder. Return full
original bytes, session sequence/time, network/source identity, identifier and
FD flags, source digest and raw-linked decoded values. Show that same shared
application result in the desktop and virtual-control MCP without modifying an
active workspace. Present the example as isolated and unrecorded, not generic
behavior or real ECU data. Matrix exploration must expose the expected form.
Do not silently change the existing fixed project probe or either motor profile.

Reference: [AUTOSAR System Template](https://www.autosar.org/fileadmin/standards/R22-11/CP/AUTOSAR_TPS_SystemTemplate.pdf).
Pinned `cantools==45.1.2` independently loaded a synthetic variant with both
FD behavior tags, 16 bytes and an unsigned 16-bit signal at bit 80; raw 677
with scale 0.1 decoded as 67.7%. That checks this example, not XSD conformance
or general industrial compatibility.

## Verification and AI/API impact

Deep lane, TDD and one independent review. Test Classic/FD same-ID mismatches,
extended identifiers, 16-byte versus other legal/illegal lengths, missing or
conflicting tags, signal bounds/overlap and bit 80, exact conversion, and
unchanged Classic/DBC behavior. Test actual virtual frame → parser → decoder,
original frame identity/flags, wrong source/network near miss, deterministic
execution and unchanged active owner. UI uses native producer-backed tests;
real bridge/MCP test checks identical shared report, virtual-control denial,
revocation and bounded response. Run core/native/frontend gates using the Python
virtual environment. AI/API impact is covered for this owned virtual tracer;
no arbitrary FD editing, file access, recording or physical permission is added.

## Implementation checkpoint

Definition tests were red before implementation and now cover strict FD tags,
form/identifier/length mismatches, bit-80 and final-bit bounds, PDU-relative
offsets, overlapping and unsupported mappings, plus existing Classic/DBC
behavior. The exact checked-in fixture was cross-checked with pinned cantools:
`ProbeFrame` ID `0x321`, 16-byte FD, `ProbeValue` bit 80 raw 677 → 67.7 probe
units. This oracle does not validate the whole AUTOSAR schema.

The application produces the observation through the real isolated virtual
bus and rejects a mismatched endpoint or source before interpretation. Matrix
inspection, native producer fixtures and the MCP bridge expose the expected
form and matching result; tests cover virtual-control denial/revocation and an
unchanged active workspace. Native/frontend focused checks pass; the first
fixture-generation check expected an earlier fixture and passed after regeneration.
Independent review passed parser, identity, provenance, bounds, permissions,
UI/API equivalence and documentation. A broader application/automation suite
was stopped before completion to avoid competing with the final core gate; it
is not counted as a pass. The final software gates remain to be recorded. Native visual,
industrial-matrix and physical evidence remain open.

Final core, native and frontend gates passed at clean code commit `fbb9e61`
with the Python virtual environment on PATH. Local receipts:
`target/cansim/validation/1793395113213102000-16661-0/receipt.tsv`,
`target/cansim/validation/1793395114188398000-16782-0/receipt.tsv`, and
`target/cansim/validation/1793395138031514000-16903-0/receipt.tsv`. The Mac was
locked during a native visual attempt; no visual acceptance is claimed.

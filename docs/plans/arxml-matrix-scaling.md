# Bounded ARXML scaling and units

Status note: the later [virtual FD tracer](virtual-fd-arxml-trace.md) extends
this historical Classic-only scope with one explicitly declared 16-byte form.

Branch `codex/arxml-matrix-scaling` from synchronized main `d6bd43a`.
The user authorized a software batch toward the colleague's workflow: richer
matrix information, a configurable virtual rest bus, virtual CAN FD and an
eventual combined CAN/LIN example. The servo demonstration and intuitive UI
remain the immediate benchmark. Work one reviewed slice at a time; no serial,
hardware or gateway-experiment work is authorized.

## Outcome

Extend the strict one-channel Classic CAN ARXML profile with one bounded
`LINEAR` `COMPU-METHOD`: an in-document `SYSTEM-SIGNAL` physical-properties
reference, one unbounded scale with exactly two decimal integer numerator
coefficients (offset and factor) and one positive denominator. Coefficients
are signed integers in -1,000,000..1,000,000; denominator is 1..1,000,000.
Resolve an optional in-document `UNIT-REF` to a bounded plain `DISPLAY-NAME`;
do not invent a unit or accept unsupported unit semantics. Reject scale limits,
multiple scales, decimal/scientific coefficients, zero/negative divisors,
wrong references, unused semantic objects and unknown content rather than
silently treating them as supported. Existing named-value tables remain valid.
This does not yet import declared valid ranges, general AUTOSAR, FD or LIN.

Expose exact coefficients and unit in the read-only matrix explorer and API.
Use the shared decoder to compute `(offset + factor * raw) / denominator`
for matching virtual trace samples without changing raw facts. Return a reduced
exact numerator and positive denominator as decimal strings; a presentation
string uses an exact finite decimal if possible and a reduced fraction
otherwise, never silent floating-point rounding. Unit is attached only to
the converted interpretation. Preserve source digest, raw sequence and label
semantics. No range, live physical measurement or safe target is inferred.

Extend the owned servo matrix: 0..1000 model ticks correspond to 0..100% of
its *simulated* modeled stroke. Its status at 10 ticks consequently shows 1%;
out-of-model-range encoded values may produce >100% and are not asserted
valid or invalid by the matrix. No physical angle or shaft-position claim.
Verify a separate owned synthetic example with negative offset and divisor
against pinned cantools; that oracle is not schema/industrial compatibility.
Official structure references: [AUTOSAR Software Component Template](https://www.autosar.org/fileadmin/standards/R24-11/CP/AUTOSAR_CP_TPS_SoftwareComponentTemplate.pdf)
and [Modeling Showcases](https://www.autosar.org/fileadmin/standards/R24-11/CP/AUTOSAR_CP_TR_ModelingShowCases.pdf).

## Acceptance and evidence

| Claim | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Definitions and exact arithmetic are faithful | Red-first parser + decoder, negative offset, fraction 1/3, 0/maximum, units and cantools comparison; malformed refs/coefficients/limits refuse. | Whole AUTOSAR schema or colleague matrix. |
| Human and AI see one interpretation | Application → native producer fixture, frontend and real MCP bridge composition; raw value, exact result, unit, selected source and unchanged run. | Physical measurement, generic conversions and ranges. |
| Bounds and existing behavior hold | Maximum accepted definitions and escaped retained trace fit actual transport limits; old no-conversion, named tables, wrong form/length and stale selections remain correct. | Arbitrary long-running/high-rate trace. |

AI/API impact: **covered** by extending existing read-only matrix and trace
operations, with exact numeric strings, source identity and no new privileges.
Deep lane: focused TDD, one independent review of parser/precision/bounds and
UI/API parity, then core/native/frontend gates using the Python virtual
environment. Native visual and real-user acceptance remain separate.

## Implementation checkpoint

Definition tests exercised exact negative offsets, non-terminating fractions,
long finite decimals, zero and coefficient bounds, missing units and rejected
unsupported content. The pinned cantools oracle independently checked a
synthetic negative-offset conversion; it does not validate the entire schema.
Application, desktop and automation focused tests exercise the shared result,
source identity, frame links, named values and absent conversions.

The private desktop bridge negotiates compact replies with a separate passive
probe, keeping the old strict handshake and public MCP result unchanged. A
legacy response exceeding its existing limit returns an explicit uncertainty
error rather than silently closing. Tests model both client/server version
directions, check public text/structured equality and run an accepted 16-signal,
64-row case through the real bridge and MCP facade. Its compact reply was
168,192 bytes; an intentionally overconservative synthetic bound was 238,763
bytes against the unchanged 262,144-byte reply limit. Indexed units are scoped
to the returned projection. These are bounded software checks, not high-rate
or industrial compatibility claims.

Independent review passed after catching the old-client handshake and oversized
legacy reply issues; both were repaired and reviewed again. The frontend build
and tests passed in an initial run, but concurrent edits invalidated its receipt,
so the final gates must run against a frozen tree. Native visual review and
user acceptance remain pending. No hardware was accessed.

Final core, native and frontend gates passed on clean code commit `4087a97`
with the reference Python virtual environment on PATH. Their local receipts are
`target/cansim/validation/1793393514434082000-1178-0/receipt.tsv`,
`target/cansim/validation/1793393514434078000-1177-0/receipt.tsv`, and
`target/cansim/validation/1793393514434078000-1179-0/receipt.tsv`, respectively.
The latter replaces the earlier invalidated frontend receipt. Native visual
review, general AUTOSAR compatibility and hardware evidence remain unproven.

# Trace corpus and retention policy

## Purpose

Traces are test evidence and analysis inputs. They are not automatically safe
to commit, representative of a physical bus, or suitable for training an AI.
This policy keeps a small useful corpus while preserving provenance and privacy.

## Classes

| Class | Storage | Intended use | Required metadata |
| --- | --- | --- | --- |
| Cansim-owned virtual golden trace | Versioned fixture when small and readable. | Deterministic regression, decoder and UI-projection tests. | Fixture/scenario revision, virtual clock, definition revision, expected facts/signals. |
| Generated virtual recording | Ignored build/output directory unless promoted deliberately. | Manual demo, recorder/load measurement. | Generation command, workload revision, recorder status, finalization state. |
| Physical bench evidence | Local by default; commit only a tiny sanitised sample with explicit approval. | H0/H1 wiring and adapter acceptance evidence. | Hardware/firmware revision, pins, bitrate, topology/termination, timestamp source, capture direction, result and non-claims. |
| Workplace/customer trace | Never commit by default. | Local investigation only under applicable policy. | Ownership/permission, anonymisation state, retention and sharing constraints. |

## Rules

- A trace must state whether it is virtual, adapter-captured, an adapter local
  transmit echo, or an unknown/external source. Do not infer completeness.
- Preserve raw evidence first. Decoded values are derived and retain definition
  identity/revision plus source sequence or range.
- Small golden fixtures include expected outcome assertions; large traces need a
  named reason and stay out of ordinary Git history.
- Store credentials, vehicle identifiers, personal data and confidential
  workplace information nowhere in this repository.
- A future ML experiment uses only an explicitly approved corpus and records
  data selection, anonymisation, model/version/configuration and evaluation.

## Tonight's H0 record

Use the existing [H0 run-record template](../../hil/fixtures/h0-run-record-template.md).
Save both UART logs locally with the board role, date, firmware revision and
termination measurement. A successful H0 log proves the isolated electrical
bench only; it is not yet a Cansim capture trace.

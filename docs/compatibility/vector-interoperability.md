# Vector interoperability

The goal is useful interchange with a Vector-based workflow, not immediate
binary compatibility with all CANoe project internals.

| Artifact | Initial direction | Notes |
| --- | --- | --- |
| DBC | Import first | Core message/signal decoding contract. |
| ASC | Import/export early | Human-readable traces and easy golden fixtures. |
| ARXML | Bounded native import; separate portable tracer | [Vector/ARXML tracer](../user-guide/vector-arxml-demo.md) uses a broader reader with conservative encoding refusal; actual work-laptop file compatibility is pending. |
| BLF / MF4 | Read/write later | Valuable log interchange; needs dedicated correctness work. |
| LDF | Later | Add only when a concrete LIN need exists. |
| ODX/PDX | Later | Comes with UDS/diagnostic support. |
| CANoe `.cfg` | Unsupported initially | May be inspected/imported selectively only after examples exist. |
| CAPL `.can` | Not an execution target | Prefer declarative components and approachable scripting. |

Vector itself identifies DBC, LDF, FIBEX, and ARXML as network-database formats,
and BLF/ASC/MF4 as important logging interchange formats. Cansim will publish
its exact supported subset and round-trip guarantees per release rather than
claiming broad compatibility.

Imported external artifacts remain immutable inputs. Cansim-owned workspace and
simulation configuration will have a documented, version-controlled format.

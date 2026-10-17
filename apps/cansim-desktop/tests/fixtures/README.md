# Native guarded-v2 DTO contract

`guarded-v2-native.json` is the serialized desktop snapshot from
`guarded_v2_real_transport_owner_and_audit_lifecycle_without_tx`. The real
guarded serial adapter consumes existing C-produced discovery/Ready/CAN vectors,
then the existing application owner produces the native DTO used by React.
The random test-owned destination and process-local selection token are normalized. The Rust test compares
the full serialization; the frontend test consumes the same file.

The two-byte `0x101` observation is a protocol fixture, not motor status or
hardware evidence. External serial I/O is scripted; no ESP/native window is
opened. Test-created audits are temporary and not production recordings. This
fixture is not a recording format, live authority or a device certificate.

`guarded-v2-commands.json` is the same native cycle's actual Arm/target progress
serialization. Its supplied monotonic host timestamps are normalized to `"0"`;
device times, request/controller identities, phases and outcome are unchanged.
Rust compares the producer output and React renders this same file. Neither
fixture grants permission or claims a physical/controller measurement.

`guarded-v2-chart.json` is the final sample/original Ready origin serialized by
`guarded_v2_chart_uses_real_admission_and_retains_ready_origin_after_eviction`.
Two hundred exact Rust-produced motor-status packets use a C-produced scope
template, then pass through real admission/application projection/native DTO.
The Rust test compares the fixture without normalization; the frontend test
renders it through the actual shared SVG chart. This proves the software seam
and rolling-page origin, not hardware, measured position or throughput.

`guarded-v2-diagnostics.json` comes from the actual native diagnostic receipt
before and after three scripted original I/O operations. Only the private
temporary destination is normalized. Rust compares the serialized reports;
the actual monitor consumes this same fixture. Counts describe diagnostic
calls/bytes, not frames, complete capture, persisted command audit or authority.
Silent-peer native composition separately checks the real guarded adapter and
session failure using fake external I/O; neither fixture is hardware proof.

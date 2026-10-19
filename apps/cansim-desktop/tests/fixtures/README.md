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

`guarded-v2-saved-pages.json` comes from `saved_page_contract`, exercised by
`guarded_v2_optional_trace_is_precreated_and_finished_only_after_join`.
The actual C/native recording supplies a scope template. A real Rust packet
producer adds synthetic valid motor status and one extended same-ID near miss;
the real recording writer, application page reader and native DTO then produce
an empty file, a small file and the final 130-record-file page. Host clocks deliberately exceed the
JavaScript exact-integer horizon and are never normalized or rounded. The
terminal source is faulted even though the file is Finalized. Rust compares the
full serialization; the actual React inspector/chart consumes it. This is
software integration evidence, not an original hardware trace or bus-loss claim.
For deliberate fixture regeneration, run that test with
`CANSIM_PRINT_SAVED_FIXTURE=1` and review the printed JSON before updating it.

`can-hardware-setup.json` is the complete native setup DTO produced by
`configuration_fixture_is_real_native_output_and_failed_changes_are_atomic`.
It uses a fake endpoint, an installed backend profile (not verified device
capability) and explicitly unavailable Vector/custom entries. Actual editor and
connection-selector components consume it. `can-configured-connect.json` is
asserted against the actual monitor command and deserialized by the native
configured-binding/actual-C owner composition. No caller endpoint/profile
override is allowed. These fixtures prove software boundaries, not driver or
physical compatibility. Deliberate DTO regeneration can print the real native
output with `CANSIM_PRINT_SETUP_FIXTURE=1`; tests never rewrite fixtures.

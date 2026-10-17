# Native guarded-v2 DTO contract

`guarded-v2-native.json` is the serialized desktop snapshot from
`guarded_v2_real_transport_owner_and_audit_lifecycle_without_tx`. The real
guarded serial adapter consumes existing C-produced discovery/Ready/CAN vectors,
then the existing application owner produces the native DTO used by React.
Only the random test-owned destination is normalized. The Rust test compares
the full serialization; the frontend test consumes the same file.

The two-byte `0x101` observation is a protocol fixture, not motor status or
hardware evidence. External serial I/O is scripted; no ESP/native window is
opened. Test-created audits are temporary and not production recordings. This
fixture is not a recording format, live authority or a device certificate.

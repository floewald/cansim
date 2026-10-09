# H1 physical-adapter event contracts

## Outcome

Define the host-side, typed facts that a future ESP32 gateway packet adapter
will emit. Gateway-originated facts preserve the selected
adapter/channel/boot/configuration scope, gateway event sequence, explicitly
provenanced device timestamp, host receipt timestamp, and raw CAN frame where
applicable. Host-originated faults remain separate, retaining only a local host
clock and optional last-known scope so they cannot fabricate gateway evidence.

## Non-goals

No serial packets, COBS/CRC implementation, USB-port discovery, controller
driver, firmware, CAN transmit, recording integration, or hardware operation.
This slice supplies values and validation only; it does not claim that an
event stream is ordered, complete, or delivered by an ESP32.

## Contract

- Capabilities name the scoped gateway configuration and declare Classic-CAN,
  CAN-FD, and positive nominal bitrate support. CAN-FD support implies
  Classic-CAN support.
- Every gateway-originated fact uses `PhysicalEventMetadata`: the physical
  scope, per-boot stream sequence, gateway monotonic microseconds plus either
  device-software-receive or device-hardware-capture provenance, and the
  host's local-monotonic receipt timestamp. Device and host times remain
  separate.
- A corrupt packet before handshake, host-side backpressure, and a TX outcome
  made unknown by disconnect use `HostEventMetadata`, with no fabricated
  gateway sequence or device timestamp. They may name an optional last-known
  scope only after one has been established.
- `PhysicalCanFrameObserved` accepts only adapter capture points, never the
  virtual-bus monitor point.
- Transmit admission and terminal controller result are separate typed facts.
  A controller-reported success is not evidence of remote ECU processing or
  actuator movement.
- Controller state, explicit data loss, protocol faults, and gateway health
  remain facts instead of being hidden in a generic error string. Loss is
  `Exact(positive)` or `Unknown`; exact values count unavailable event-stream
  facts at the reporting layer, never CAN frames merely because a stream gap
  exists. A host-detected gateway stream gap is host-originated loss evidence,
  not a gateway fact reconstructed from missing metadata.

## Evidence matrix

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| A physical frame fact cannot masquerade as a virtual monitor observation. | `physical_event_contract::physical_observation_rejects_virtual_capture_point` | `VirtualBusMonitor` is rejected. | Packet decode and live stream ordering. |
| Capabilities cannot describe an impossible CAN-FD-without-Classic adapter or zero bitrate. | `physical_event_contract::capabilities_reject_invalid_can_combinations` | FD without Classic and bitrate zero are rejected. | Gateway firmware capability report. |
| TX, loss, controller, protocol, and health meanings retain typed metadata. | `physical_event_contract::typed_gateway_events_preserve_scope_time_and_correlation` | Controller reported success is distinct from observation. | Controller behavior, serial delivery, and recording. |
| Host faults do not invent gateway evidence. | `physical_event_contract::host_originated_faults_do_not_fabricate_gateway_metadata` | Corrupt packet before handshake has no known scope/sequence/device time. | Packet decoding and reconnect state machine. |
| Loss and timestamps state their uncertainty/provenance. | `physical_event_contract::data_loss_keeps_unknown_quantities_honest_and_never_counts_can_frames`; `physical_event_contract::device_timestamp_provenance_distinguishes_software_and_hardware_capture` | Exact zero loss is rejected; software receive differs from hardware capture. | Controller-specific capture latency and packet ordering. |

# H1 physical-adapter event contracts

## Outcome

Define the host-side, typed facts that a future ESP32 gateway packet adapter
will emit. The facts preserve the selected adapter/channel/boot/configuration
scope, gateway event sequence, device timestamp, host receipt timestamp, and
raw CAN frame where applicable.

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
  scope, per-boot stream sequence, gateway monotonic microseconds, and the
  host's receipt timestamp. Device and host times remain separate.
- `PhysicalCanFrameObserved` accepts only adapter capture points, never the
  virtual-bus monitor point.
- Transmit admission and terminal controller result are separate typed facts.
  A controller-reported success is not evidence of remote ECU processing or
  actuator movement.
- Controller state, explicit data loss, protocol faults, and gateway health
  remain facts instead of being hidden in a generic error string.

## Evidence matrix

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| A physical frame fact cannot masquerade as a virtual monitor observation. | `physical_event_contract::physical_observation_rejects_virtual_capture_point` | `VirtualBusMonitor` is rejected. | Packet decode and live stream ordering. |
| Capabilities cannot describe an impossible CAN-FD-without-Classic adapter or zero bitrate. | `physical_event_contract::capabilities_reject_invalid_can_combinations` | FD without Classic and bitrate zero are rejected. | Gateway firmware capability report. |
| TX, loss, controller, protocol, and health meanings retain typed metadata. | `physical_event_contract::typed_gateway_events_preserve_scope_time_and_correlation` | Controller reported success is distinct from observation. | Controller behavior, serial delivery, and recording. |

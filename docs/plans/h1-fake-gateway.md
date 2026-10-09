# H1.1b deterministic fake gateway

## Outcome

`cansim-physical` has a pure in-memory gateway and host boundary that uses the
real v1 COBS/CRC envelope to exercise host-side physical-event behavior without
a serial port, operating-system device, ESP32, CAN controller, or CAN bus.

The fake emits the fixed H1 Classic-CAN capability report and a deliberately
small event stream. The host receives arbitrary byte fragments at a
caller-supplied monotonic time and maps only validated packets to typed
`PhysicalGatewayEvent` values.

## Deliberately narrow fake grammar

The fake's event payload grammar is an **internal contract-test fixture**, not
the ESP32 firmware protocol. It carries a gateway boot/configuration identity,
per-boot sequence, device timestamp and provenance, then one of:

- Classic-CAN physical observation at a bus-capture or local-TX-echo point;
- TX accepted or terminal controller result for a supplied `CanTxId`;
- gateway health or controller state; or
- explicitly reported gateway receive-overflow loss.

Adapter and channel identity are selected by the host constructor, not trusted
from packet bytes. The fake only builds standard-ID Classic-CAN data frames.
It has no API to receive a transmit request or to send a CAN frame.

## Lifecycle rules exercised

- A valid capability report establishes the selected scope and enables later
  gateway events from that exact boot/configuration.
- Fragmented and concatenated COBS packets remain ordered. Host receipt time
  comes solely from the caller and device timestamp provenance remains intact.
- A forward sequence gap produces host-originated `HostDataLoss`; its exact
  quantity counts missing gateway stream positions, not CAN frames. A gap too
  large for `u32` becomes `Unknown`.
- A duplicate/backward sequence, corrupt envelope, malformed fake payload, or
  wrong-direction packet becomes `HostProtocolFault` and produces no gateway
  fact or transmit effect.
- Disconnect clears incomplete/oversize decoder state and emits one
  host-originated disconnect lifecycle fact for an established connection,
  even if no TX was pending. Repeated disconnect calls are idempotent. A later
  reconnect starts at its first packet byte.
- Disconnect, reboot, and configuration transition turn pending accepted TX
  results into host-originated unknown outcomes and invalidate an attached
  `BenchLeaseV1` with the named reason.
- A gateway sequence may reset only when the boot identity changes. A
  same-boot configuration transition first proves that its sequence advances;
  a reset/backward sequence or lower configuration epoch is a host protocol
  fault with no lifecycle side effect.
- Gateway-reported `BusOff` controller state or `Faulted` health invalidates
  an attached lease with `ControllerFault`. Later `Running`/`Ready` facts do
  not restore it, and the host does not fabricate a terminal TX outcome.

## Evidence matrix

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Byte chunking preserves valid gateway fact order and provenance. | `fake_gateway_contract::fake_gateway_accepts_fragmented_and_concatenated_codec_packets_in_order` | Capability packet split before its delimiter yields no early fact. | USB/serial driver behavior and ESP32 timestamps. |
| A stream gap is visible rather than fabricated away. | `fake_gateway_contract::stream_gap_becomes_host_loss_before_the_later_gateway_fact` | Two missing sequence positions produce host loss `Exact(2)` before the later health fact. | Gateway buffer overflow behavior. |
| Connectivity boundaries make pending TX terminally unknown and close authority. | `fake_gateway_contract::disconnect_marks_accepted_tx_unknown_and_invalidates_the_attached_lease` and `new_boot_marks_pending_tx_unknown_then_establishes_the_new_scope` | Accepted TX followed by disconnect/reboot yields host-originated unknown, never invented gateway metadata. | Atomic firmware queue clearing or controller completion. |
| A disconnect starts a fresh byte-stream boundary. | `fake_gateway_contract::disconnect_resets_partial_and_oversize_decoder_state_before_a_valid_reconnect` | Partial and oversize-discard state before disconnect cannot consume reconnect bytes. | USB reconnect timing and drivers. |
| Configuration changes retain stream identity within one boot. | `fake_gateway_contract::same_boot_configuration_reset_is_a_host_fault_without_lifecycle_side_effects`, `same_boot_forward_configuration_transition_closes_pending_tx_then_establishes_scope`, and `lower_same_boot_configuration_epoch_is_rejected_before_lifecycle_side_effects` | Same boot with sequence reset or lower epoch cannot invalidate the lease or hide a pending TX result. | Firmware configuration-update atomicity. |
| Faulted gateway/controller evidence closes, but does not restore, authority. | `fake_gateway_contract::bus_off_or_faulted_health_closes_authority_without_inventing_tx_outcomes` | Later `Running`/`Ready` cannot re-arm a `ControllerFault` lease. | Controller fault detection and queue clearing. |
| Corruption and malformed payload do not fabricate CAN activity. | `fake_gateway_contract::corrupt_or_semantically_malformed_packets_create_host_faults_not_can_effects` | Valid COBS envelope with invalid fake event body is rejected. | Real firmware parser and physical bus behavior. |

## Non-claims

This is not serial I/O, a general plugin architecture, firmware packet-payload
specification, controller queue, physical TX, motor-plant integration,
application recording/UI, or HIL evidence. H1.1c must define and test portable
firmware behavior against the shared envelope vectors; H1.2 must own the
application session and recording boundary.

## Deferred P3 follow-up

- Decide whether duplicate gateway `TxAccepted` correlations are protocol
  faults or need an explicit retry/attempt identity; do not silently collapse
  them in a set.
- Add boundary tests for the largest exact loss quantity and the first loss
  quantity that must become `Unknown` rather than truncate.

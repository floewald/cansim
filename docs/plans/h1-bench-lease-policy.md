# H1 `BenchLeaseV1` policy foundation

## Outcome

`cansim-physical` provides a pure, host-tested admission model for one
gateway-issued physical transmit grant. It binds a grant to adapter, channel,
gateway boot, configuration epoch, expiry, one exact CAN identity and command
semantics, and a rolling rate limit.

This is a policy contract, not a serial adapter or a transmit implementation.
It has no USB dependency, no operating-system port access, no CAN controller,
and no ESP32 behavior.

## Admission rule

Immediately before its controller queue receives a request, a future gateway
must validate its opaque `BenchGrantId` plus scope against the active grant.
The first model permits only a valid `motor-target-v1` command: standard
Classic-CAN data identifier `0x100`, DLC 3, a target in `0..=1000`, defined
enable semantics, and no reserved bits. A mismatch, including malformed
payload bytes, does not consume rate capacity. Expiry occurs at the declared
timestamp boundary.

Explicit disarm permanently deactivates this in-memory lease. Reboot,
configuration change, disconnect, and controller fault have named invalidation
reasons for the future gateway to apply. The concrete gateway must additionally
clear or reject already queued controller work when it invalidates a grant;
this pure model deliberately has no queue to clear.

## Evidence matrix

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| A narrow grant admits only its declared CAN command semantics. | `bench_lease_contract::matching_grant_admits_only_the_declared_target_command_identity` and `invalid_semantic_payload_is_rejected_without_consuming_rate_capacity` | Same ID/DLC with target `1001` is rejected. | Motor ECU receipt or controller result. |
| A stale/expired authority cannot authorize future admission. | Expiry, disarm, stale-grant, boot/configuration tests. | Old grant after re-arm/reboot is rejected. | Firmware queue clearing and device-side atomicity. |
| Policy timing is deterministic. | Rate-limit and non-monotonic-time tests. | Clock moves backward or rate window is full. | Hardware clock accuracy and USB latency. |

The next H1 physical slice maps this contract to typed gateway packets and
firmware-host tests. It must not treat a host policy decision as proof that a
physical CAN frame was queued, sent, acknowledged, or acted upon.

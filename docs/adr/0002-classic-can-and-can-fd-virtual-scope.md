# ADR 0002: Classic CAN and CAN FD virtual scope

## Context

Cansim begins with two likely Classic-CAN-only ESP32/TWAI nodes, but its
long-term purpose includes useful workbench behavior beyond that bench. Waiting
to model CAN FD until physical FD hardware is available would risk making frame,
recording, trace, and capability assumptions too narrow.

## Decision

The initial Cansim virtual workbench supports both Classic CAN and CAN FD. The
canonical frame/event vocabulary, simulator, trace, recording, replay, and
adapter capabilities are CAN-FD-aware from the beginning.

The ESP32 hardware bench validates Classic CAN only. Physical CAN FD is not
claimed as supported or validated until an FD-capable adapter and a dedicated
hardware test scenario are available. A Classic-only adapter must reject FD
operations explicitly rather than silently down-convert or misrepresent them.

## Consequences

- Virtual fixtures and tests cover both Classic CAN and CAN FD.
- Hardware capability status must distinguish virtual support, adapter support,
  and physically validated support.
- The first physical CAN FD adapter/HIL scenario is a backlog item, not a
  hidden assumption.
- The next ADR still has to define detailed event fields and time semantics.

## Revisit trigger

Revisit if a real CAN FD artifact/interface needs a capability not represented
by the canonical model, or if a selected physical adapter has material
constraints that require a different safety or timestamp policy.

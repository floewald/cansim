# Physical bus and automation safety

Virtual networks are the default target for simulations, scripts, UI demos, and
AI-driven experiments. A physical adapter must be explicitly selected and armed
before Cansim sends a frame.

## Physical-bus guardrails

- Show the selected adapter, bus, and bitrate before arming.
- Require a deliberate arming action for transmit-capable sessions.
- Keep receive-only and virtual modes easy to identify.
- Record operator-triggered and automated outbound traffic in an audit log.
- Add allowlists, rate limits, and extra confirmations as hardware support
  matures.

## Automation direction

Panels should be declarative layouts bound to signals; users should not need to
write code to make a dashboard. Simulation and test automation may use an
approachable language such as Python, but it must go through the same engine
contracts and audit boundary.

The engine will expose a local structured automation interface (MCP-style or an
equivalent versioned API), rather than asking models to operate the GUI through
screen clicks. Automation capabilities must distinguish safe virtual actions
from hardware transmission.

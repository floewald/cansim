# Physical bus and automation safety

Virtual networks are the default target for simulations, scripts, UI demos, and
AI-driven experiments. A physical adapter must be explicitly selected and
transmission deliberately authorized before Cansim sends application traffic.
The current bench protocol calls this arming; its guards remain unchanged.

## Physical-bus guardrails

- Show the selected adapter, bus, and bitrate before arming.
- Require a deliberate arming action for transmit-capable sessions.
- Keep receive-only and virtual modes easy to identify.
- Record operator-triggered and automated outbound traffic in an audit log.
- Add allowlists, rate limits, and extra confirmations as hardware support
  matures.

The approved [measurement-run direction](../architecture/measurement-run-policy.md)
allows an explicit **Start measurement** in a selected **Active simulation**
mode to be the future arming action, with visible scope/outbound behavior and
policy preflight. A separate Arm button is not mandatory for every product
workflow. This is not implemented by renaming Connect or capture Start/Ready:
neither grants TX, and existing one-use/expiry/fault rules stay in force. Virtual
and Monitor only runs acquire no physical application-transmit permission.

Optional trace recording and required command audit are separate. An optional
trace writer failure must not silently stop a simulation or revoke otherwise
valid permission. A selected mandatory-audit profile instead inhibits new
control on audit failure and preserves protocol-valid Disarm plus diagnostics;
it cannot cancel controller-admitted work or prove actuator stop. Full trace
Stop cannot detach required audit. Future cyclic-output fault disposition needs
a profile-specific decision, not a blanket assumption.

## Debugger and actuator guardrails

- A debugger halt, lost communication or host-side Disarm is not proof that
  actuator outputs stopped. Peripherals/drivers can retain active outputs,
  causing unintended motion, sustained stall current, overheating or damage.
- Bring up debugging with actuator power disconnected first. Powered tests
  require a verified independent power-off/safe-output procedure; do not rely
  on a timeout executed by the halted ECU. See the
  [servo debugger warning](../../hil/docs/servo-actuator-preflight.md#debugging-with-an-actuator-attached).
- Keep debugger-induced pauses and watchdog/security configuration changes
  explicit in test evidence. A debugger run cannot replace normal watchdog or
  real-time acceptance; never automatically change target security eFuses.

## Automation direction

Panels should be declarative layouts bound to signals; users should not need to
write code to make a dashboard. Simulation and test automation may use an
approachable language such as Python, but it must go through the same engine
contracts and audit boundary.

The engine will expose a local structured automation interface (MCP-style or an
equivalent versioned API), rather than asking models to operate the GUI through
screen clicks. Automation capabilities must distinguish safe virtual actions
from hardware transmission.

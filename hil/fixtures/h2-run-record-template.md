# H2 guarded motor bench run record

Copy this template for an opt-in isolated run. Keep private machine details and
raw captures out of Git unless intentionally anonymized. An empty field is
unknown, not a pass. Never infer ECU action from controller completion alone.

## Setup

- Date/operator:
- Cansim revision (`git rev-parse HEAD`):
- Gateway image revision / verified build manifest:
- ECU image revision / verified build manifest:
- Gateway port (observed, not a stable identity):
- ECU port:
- Selected adapter/channel:
- Classic CAN 500 kbit/s, GPIO21 TX / GPIO22 RX confirmed:
- CANH↔CANH, CANL↔CANL, board-to-board GND confirmed:
- Unpowered CANH-to-CANL resistance (~60 Ω):
- Actuator: none / explicitly configured servo (separate preflight attached):
- Other serial readers closed:

## Ordered evidence

Record the UI audit/raw row links or exact copied facts, not merely “button worked”.

| Step | Evidence to retain | Actual observation |
| --- | --- | --- |
| Connect | Exact H2 capability report, boot/configuration, selected channel/profile, stream sequence | |
| Arm | Request correlation, grant/expiry, grant-issued audit fact | |
| Apply one target | Target value, request correlation, gateway TX ID / accepted fact | |
| Controller result | Same TX ID / correlation, terminal outcome and timestamp | |
| ECU status | Raw `0x101`, target echo, actual fixture position, stream sequence/device time; progression if present | |
| ECU heartbeat | Raw `0x102`, counter / sequence / device time | |
| Disarm | Correlated gateway-confirmed disarm, not just a UI click | |
| Disconnect | Final authority/session state; any loss, fault, or uncertainty | |

## Verdict and limits

- Capability / controller loop / later ECU observation / confirmed disarm: each pass/fail/unknown:
- Loss, malformed packets, timeouts or retained-history limits:
- Artifact path(s), if any (the current H2 panel is bounded in-memory evidence,
  not a durable live recording):
- What this run does **not** prove:
- Next action / deterministic regression for an unexpected result:

For a servo, record pulse command and visual shaft movement separately. The
three-wire servo provides no measured-position feedback. Gateway Disarm does
not remove servo power, undo an accepted target, or guarantee a physical stop.

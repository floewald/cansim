# Simulation and HIL primer

Different test names describe where the system under test is running. They are
useful labels, but teams apply them with slightly different strictness.

| Term | What is real? | Cansim example |
| --- | --- | --- |
| Software-in-the-loop (SIL) | Software models run in a normal computer process. | Multiple virtual ECUs, virtual Classic-CAN/CAN-FD buses, and a deterministic virtual clock. |
| Model-in-the-loop (MIL) | Mathematical/control models are connected before production software. | A future motor, battery, or vehicle-behavior model driving simulated CAN signals. |
| Rest-bus simulation | Some network participants are simulated to stand in for absent ECUs. | A real ECU receives the surrounding network traffic from Cansim's simulated ECUs. |
| Hardware-in-the-loop (HIL) | Real hardware participates while the surrounding system/stimuli are simulated. | An ESP32 ECU/gateway is on the physical CAN bus while Cansim supplies or observes the rest of the scenario. |

## What the initial setup is

The fully virtual multi-ECU environment is **SIL**. It is valuable precisely
because it can run deterministically, instantly, and without special hardware.
It can thoroughly test Cansim's own scheduling, filtering, recording, replay,
CAN FD representation, and UI behavior.

Connecting the desktop gateway and one or two physical ESP32s creates a small
**HIL-style physical integration bench**. It adds real electrical CAN behavior,
controller behavior, serial framing, and reconnect errors that SIL cannot
prove. It does not validate CAN FD if the ESP32 controllers/transceivers only
support Classic CAN.

## Important boundary

SIL can prove that Cansim's CAN FD model behaves according to its documented
rules. It cannot prove real physical CAN FD timing, controller behavior,
transceiver limits, acknowledgements, or bus errors. Those stay explicitly
unvalidated until a CAN-FD-capable physical test rig is available.

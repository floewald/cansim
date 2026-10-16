# Cansim glossary

These terms name roles, not particular boards or operating systems. Keeping
them separate avoids a common confusion: a laptop USB device, a CAN interface,
a CAN bus, and an ECU are different things.

## Current two-ESP32 bench

| Term we use | Current instance | Meaning |
| --- | --- | --- |
| **Cansim workstation** | Laptop running the desktop application | The operator's computer. It owns the UI, project, recording, and policy; it is not itself a CAN node. |
| **Cansim gateway adapter** | ESP32 at `/dev/cu.usbserial-0001` | A custom interface between the workstation's USB serial protocol and one physical CAN channel. It is analogous to the role a Vector interface plays for CANoe, but it is not a vehicle ECU. |
| **Physical CAN channel** | The one two-wire bench | One configured CAN network: here Classic CAN at 500 kbit/s. An adapter can later expose more than one channel. |
| **Motor ECU** | ESP32 at `/dev/cu.usbserial-6` | The fixed `motor-target-v1` device that receives CAN commands and publishes status/heartbeat frames. It is the current device under test. |
| **Device under test (DUT)** | Motor ECU for this demo | The system whose behaviour we want to observe or test. A DUT can be a real ECU, a small bench board, or a larger assembled system. |
| **Actuator** | Optional servo attached to the motor ECU | A physical output controlled by an ECU. It is not automatically a CAN node and it does not supply position feedback unless a sensor is added. |

`host` alone is ambiguous: USB documentation calls the laptop the host, while
test discussions may call the Cansim side the host. Prefer **Cansim
workstation** and **gateway adapter** in plans, UI, and run records.

## Network and simulation

| Term | Meaning |
| --- | --- |
| **Bus** | The logical network over which one protocol operates. A physical CAN channel is the electrical realization of a CAN bus. |
| **Node** | A participant attached to a bus. It may be a physical ECU, a simulated ECU, or a passive monitor. |
| **Physical node** | A real device attached through wiring, such as the motor ECU. |
| **Simulated node** | A deterministic software ECU model driven by Cansim's virtual clock. |
| **Restbus simulation** | The collection of simulated nodes/messages used to provide the surrounding network behaviour needed by a DUT. It does not require a real vehicle. |
| **Project read model** | An application-owned, read-only description of the selected setup and session state for UI/automation inspection. Reading it does not configure a bus, run a scenario, or grant transmit authority. The initial fixed model is not a saved user project. |
| **Scenario** | A chosen run setup: initial values, scheduled inputs, virtual nodes, and optional explicit faults. |
| **Fixture** | A small, known scenario used as repeatable test/demo input. `motor-target-v1` is a fixture, not a claim about a production motor protocol. |
| **Plant model** | The model of physical behaviour behind an ECU, for example bounded motor position moving toward a target. |
| **HIL (hardware-in-the-loop)** | A test where real hardware participates with simulated or workstation-controlled surroundings. Two real ESP32 nodes alone prove a physical bench loop; it becomes a stronger HIL claim when the documented Cansim scenario and evidence are exercised end-to-end. |

The current **virtual `motor-v1`** fixture uses Classic-CAN commands and CAN-FD
status, with a command-only DBC. The **ESP `motor-target-v1`** fixture uses a
different, Classic-only target/status/heartbeat codec. Similar names or CAN IDs
do not make their payloads interchangeable. The virtual logical bus also does
not claim the physical bench's 500-kbit/s wire timing.

## CAN and evidence

| Term | Meaning |
| --- | --- |
| **CAN frame** | One protocol unit on CAN: identifier, form, DLC, and optional payload. In Cansim it is an immutable raw value. |
| **Message** | The named meaning assigned to a particular frame identity by a definition, for example `MotorStatusClassic`. A raw frame can exist without a known message definition. |
| **Signal** | One value encoded inside a message payload, such as target position. Signals require a definition/codec to decode. |
| **Definition** | A schema that gives frames/messages/signals names and encoding rules. DBC is the first supported example; ARXML is later and remains an imported artifact. |
| **Event / fact** | A typed journal entry: frame observation, controller state, transmit outcome, loss, capability report, or audit record. It is broader than a CAN frame. |
| **Trace** | The ordered visible view of raw frame observations and related typed facts. |
| **Recording** | A persisted, bounded capture artifact plus its health/finalization information. A recording is evidence; it is not automatically a replayable simulation. |
| **Provenance** | Where evidence came from and what it means: virtual, fake test gateway, selected physical adapter/channel, device time, or host receipt time. |

## Control and user interface

| Term | Meaning |
| --- | --- |
| **Adapter capability** | A report of what a particular interface/channel can actually do, such as Classic CAN support and nominal bitrate. It does not carry project signal meaning. |
| **Profile** | A deliberately bounded, compatible configuration. The present physical profile is Classic CAN, 500 kbit/s, on one isolated channel. |
| **Arm** | An explicit, temporary permission for a narrowly defined physical action. Connecting a port or receiving frames does not arm anything. |
| **Measurement** | An operator-started run that observes the selected setup and may run configured simulation. Start/Stop measurement is familiar tool vocabulary; it is separate from saving a trace. The normal Cansim run controls remain a target, not implemented by this glossary. |
| **Monitor only / Active simulation** | Cansim mode labels: observe physical channels without application TX, or deliberately run approved physical traffic/actions. These are descriptive labels, not CANoe's exact mode names. Virtual mode uses no physical permission. |
| **Enable control / Disable control** | Plain-language labels for a stricter interactive bench policy where a separate permission step is appropriate. Current wire/debug terminology remains Arm/Disarm; disabling permission is not a motor-stop command. |
| **Command audit** | Evidence of outbound intent, permission/dispatch and outcomes, distinct from a full traffic recording. Required durable audit is a selected run policy; stopping an optional trace cannot detach it. |
| **Command lifecycle** | The evidence chain for a requested physical action: arm, request, controller acceptance/rejection, terminal result, later observed ECU response, and disarm. |
| **Panel** | A saved visual control/visualization bound to named signals or safe application actions. A panel is not a simulation engine and should not bypass command policy. |
| **Workbench** | The project-level UI bringing together network setup, simulation, trace, graphics, panels, recordings, and later hardware sessions. |

## Preferred wording in this project

Say **“connect the gateway adapter on port `/dev/cu.usbserial-0001`”** rather
than “connect the host ESP.” Say **“flash/monitor the motor ECU on
`/dev/cu.usbserial-6`”** rather than “flash the second board.” This remains
correct when we replace either ESP32 with a Vector interface, SocketCAN device,
or another ECU.

# SM-S2309S servo actuator preflight

This optional H2b demonstration turns the existing `motor-target-v1` target
into a visible actuator movement. It is not part of CAN transport and does not
claim physical position feedback.

## Confirmed component facts

The available device is a SpringRC `SM-S2309S` analog positional micro servo.
Its supplied [vendor reference](vendor/springrc-sm-s2309s-datasheet.pdf) gives:

| Property | Value used by this plan |
| --- | --- |
| Supply | 4.8–6.0 V |
| Control | pulse width, 900–2100 µs |
| Neutral command | 1500 µs |
| Nominal travel | ±60° around neutral |
| Refresh reference | 20 ms / 50 Hz |
| Stall current | up to 0.8 A at 4.8 V; 1.0 A at 6 V |

The three wires are supply positive, ground, and signal. **Do not rely on a
generic colour convention.** Read the label on the actual socket/lead before
connecting it; many hobby servos use red for supply, brown/black for ground,
and white/orange/yellow for signal, but that is not a safety proof.

## Intended bounded mapping

The portable core now maps the existing fixture target without changing
CAN bytes or the virtual plant:

```text
motor-target-v1 target 0       -> 900 µs  -> nominal low endpoint
motor-target-v1 target 500     -> 1500 µs -> neutral
motor-target-v1 target 1000    -> 2100 µs -> nominal high endpoint
```

The pure mapping clamps to that stated range and specifies a 50 Hz
period. The optional PWM adapter is prepared in the
[servo implementation checklist](../../docs/plans/h2b-servo-demo.md) and remains
disabled in ordinary builds. `MotorStatusClassic.actual_position`
will still mean the deterministic fixture's reported/inferred value; it is not
servo-potentiometer feedback. A separate sensor and evidence contract are
needed before claiming measured shaft position.

## Required physical preflight — do not skip

Three ordinary 1.5-V AA cells provide **4.5 V nominal**, below this servo's
specified 4.8-V minimum; three 1.2-V rechargeable NiMH cells provide 3.6 V.
Fresh-cell voltage alone does not prove sufficient voltage under motor load.
A regulated external **5 V supply with about 2 A available** gives useful
margin over the documented stall current for this one-servo bench. An Arduino
board is not a voltage-boosting bridge and its GPIO pins must not supply the
servo. The ESP32 already provides the planned control signal.

1. Use a regulated external 5 V supply rated for at least the expected servo
   load with margin; do **not** power the servo from an ESP32 3.3-V pin, its USB
   regulator, or the CAN-transceiver supply.
2. With all supplies off, identify and label the servo's ground, supply, and
   signal wires from its actual connector documentation/markings.
3. Choose a free motor-ECU GPIO that is not GPIO21/GPIO22 (the CAN mapping),
   not a boot/flash-critical pin, and supports the ESP32 PWM peripheral. Record
   that exact GPIO in the local board configuration before building.
4. Tie **external-supply ground to motor-ECU ground** once. The PWM signal has
   no valid reference otherwise. Keep CANH/CANL untouched.
5. Start with the servo mechanically unobstructed and the command at neutral
   (1500 µs / target 500). Keep hands and loose wires clear of the horn.
6. First prove one safe neutral pulse with the servo supply present, then test
   a reduced software range before using the full 900–2100 µs span.
7. Power down immediately if the servo chatters continuously, the ESP32 resets,
   the external supply droops, or anything heats unexpectedly. Record the
   observation rather than retrying automatically.

## Debugging with an actuator attached

**Warning: a halted CPU is not a safe actuator stop.** PWM peripherals can
continue producing the last configured output while software is stopped at a
breakpoint. A servo may keep holding/driving against a load or mechanical stop;
other motor drivers may also retain an active output. This can cause unintended
motion, stall current, overheating and damage. Losing CAN status or disarming
the gateway does not establish that the actuator output ceased.

For initial debugger bring-up, disconnect actuator power and use the virtual
plant or passive signal observation. An actuator-powered debugging experiment
needs its own verified output/power-off procedure and a readily accessible
independent means of removing actuator power; software timeouts on the halted
ECU cannot provide that protection. Current limiting is an additional measure,
not proof that a motor cannot overheat. Record deliberate halt/resume/reset
intervals as altered test conditions, and repeat normal timing/watchdog checks
without the debugger.

## Software sequence and evidence

1. Unit-test the pure target-to-pulse mapping, including endpoints and clamps.
2. Add a disabled-by-default motor-ECU PWM adapter behind an explicit local
   GPIO/power configuration.
3. Keep the H2 CAN arm/grant/one-command/disarm contract unchanged. Servo PWM
   follows only the accepted motor-ECU command; it does not make the gateway
   transmit more permissive.
4. During the HIL run record the requested CAN target, controller terminal
   result, later observed motor status, commanded pulse width, selected GPIO,
   and supply/preflight result as separate evidence.

Still unproven: the servo's actual angle, mechanical load response, electrical
noise coupling, and any relation between the virtual motor's position curve and
the physical shaft. Those require an explicit later sensor/measurement slice.

## Optional ECU output configuration

Only after the physical preflight succeeds, add these settings to the ignored
`hil/firmware/h1-common/h1_board_config.local.h`, together with the existing
verified **motor-ECU** role and CAN pin settings:

```c
#define H1_SERVO_ENABLED 1
#define H1_SERVO_GPIO 25 /* Example only: verify the actual free signal pin. */
#define H1_SERVO_EXTERNAL_POWER_VERIFIED 1
#define H1_SERVO_PINOUT_VERIFIED 1
```

These verification flags record completed checks; they cannot substitute for a
working measured supply and known connector pinout. The current bench supply
is still unresolved, so its local configuration must remain servo-disabled.
Supported candidate GPIOs are 18, 19, 23, 25, 26, 27, 32 and 33; a pin shared
with the configured CAN TX/RX mapping is refused. Safe or gateway builds cannot
enable this output.

The [native powered-profile preparation](../../docs/user-guide/motor-workspace.md#optional-powered-servo-profile--software-prepared-hil-pending)
accepts those separately verified facts, including the exact deployed ECU
image SHA256, as explicit operator declarations. It does not measure the
supply, inspect the wiring, verify deployment or perform a flash. Its default
remains disconnected-servo. Do not substitute checked boxes or synthetic
test values for this physical preflight; powered HIL acceptance is still open.

Boot configures no servo pulses. Send target **500 first**, through the normal
H2 Arm → Apply → evidence → Disarm workflow. For this initial actuator image,
subsequent servo targets are **400–600** (1380–1620 µs). Use a fresh grant for
each target. The fixture's full 0–1000 CAN range still exists; a valid CAN
target outside the actuator range can move the simulated plant while the
servo keeps its previous pulse. Watch the ECU's local actuator log as well as
the gateway trace.

An accepted disabled fixture command stops pulses and requires neutral again.
The current H2 transmitter does not expose that stop command. Gateway Disarm
does not stop PWM or disconnect servo power. Bus-off or a PWM-driver failure
attempts an idle-low stop and latches actuator output off until ECU reset;
Faults are logged, but a best-effort stop must not be read as physical-motion
proof or a guarantee that pulses ceased after a driver failure.

After verified configuration, build the motor image using
`hil/firmware/tools/h1ctl physical-build --role motor-ecu`. Flash only the
motor-ECU port through the existing manifest-bound physical-flash workflow.
Never substitute a synthetic compile-test configuration for this preflight.

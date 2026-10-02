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
period. There is no PWM/GPIO output integration yet; it will remain disabled
by default. `MotorStatusClassic.actual_position`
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

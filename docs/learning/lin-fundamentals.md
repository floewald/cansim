# LIN fundamentals primer

LIN (Local Interconnect Network) is a different automotive bus protocol from
CAN. It is commonly used for lower-cost, lower-bandwidth clusters such as local
actuators, sensors, switches, or comfort functions.

## The important difference from CAN

| CAN | LIN |
| --- | --- |
| Several nodes may try to transmit; identifier arbitration decides priority. | One master controls the communication schedule. |
| A frame is broadcast by the transmitting node. | The master sends a header; the designated node sends the response. |
| Event timing is often message-cycle and arbitration driven. | The master uses schedule-table slots, making normal traffic predictable. |
| DBC commonly describes messages/signals. | LDF commonly describes the cluster, frames, nodes, and schedules. |

LIN is normally a single-wire, master/slave network. A master begins each frame
with a break, synchronization field, and protected identifier; the defined
slave then responds. The LDF describes which node responds and the schedule
that determines when headers are sent. [Vector's LIN header overview](https://certification.vector.com/mod/page/view.php?id=320)
[Vector's LIN scheduling overview](https://certification.vector.com/mod/page/view.php?id=319)

## Why it changes Cansim's architecture

Cansim can share useful cross-protocol concepts—session, timestamp provenance,
recorder, trace query, selected physical interface, and safety/audit policy.
But CAN and LIN need separate protocol models and simulators. In particular, a
LIN simulation needs a master/schedule-table concept; it cannot be implemented
by reusing CAN arbitration logic. This is the architectural rule recorded in
[ADR 0003](../adr/0003-protocol-family-boundary.md).

## The Vector hardware terms you heard

A Vector **CANcaseXL** is an interface family. A **piggyback** is an
interchangeable physical transceiver module plugged into such an interface. A
CANpiggy connects a channel for a CAN variant; a LINpiggy connects it for LIN.
The piggy does not merely change a software setting—it supplies the appropriate
physical-layer connection. [Vector piggyback overview](https://www.vector.com/en/product/bus-transceivers/)

## What to ask the colleague

1. Is the interface actually a CANcaseXL, and which CANpiggy/LINpiggy models
   are installed?
2. Is LIN only monitored, or do they simulate the LIN master/slaves, run
   diagnostics, or test schedules?
3. Do they use LDF files, and are those created from a communication matrix?
4. Which LIN version, bitrate, cluster count, and schedule tables matter?
5. Is LIN needed beside CAN/CAN FD in one time-synchronized test session?

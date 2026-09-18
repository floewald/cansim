# Discovery findings

This file records non-confidential evidence gathered during discussion. It is
not a place for company databases, traces, credentials, or proprietary details.

| Finding | Confidence | Consequence | Still needed |
| --- | --- | --- | --- |
| CAN FD is used at work. | Confirmed | The chosen Classic-CAN + CAN-FD virtual scope is relevant, not speculative. | Representative non-confidential CAN FD behavior/artifact if possible. |
| A K-Matrix is central to the work flow and relates to/produces ARXML and other network data. | Confirmed at a high level | Interoperability must begin with real artifact/workflow discovery, not only DBC. | Exact source format, ownership, generation path, and an approved anonymized sample or schema. |
| CAPL is frequently used. | Confirmed | Cansim needs a credible alternative for panels, simulations, tests, and message manipulation. | Classify concrete CAPL responsibilities and identify what must remain custom. |
| A colleague uses Vector hardware with CAN/LIN piggies. | Probable | LIN remains a first-class discovery candidate and physical interfaces must advertise capabilities. | Exact interface/piggy models and actual LIN usage. |
| Two ESP32-class boards and two SN65HVD230 transceiver modules are available. | Confirmed from supplied purchase descriptions; exact board markings still pending | Enables a two-node Classic-CAN HIL bench. It does not provide physical CAN FD. | Photograph/read the module markings and verify module termination/pin labels before wiring. |

## Safe next request for colleagues

Ask for a short conceptual walkthrough or an approved anonymized example—not a
copy of a production database. The useful questions are:

1. What is the K-Matrix's format and what does it generate or feed?
2. Which parts of CANoe configuration are generated from it versus authored?
3. What does CAPL do in a typical project: rest-bus behavior, testing,
   diagnostics, panels, gateway logic, or analysis?
4. Which artifacts may safely be anonymized or represented by a toy equivalent?
5. Are Python and local/approved AI tools permitted, and may any artifact leave
   the workstation?

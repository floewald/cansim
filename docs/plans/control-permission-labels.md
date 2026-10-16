# Clearer control-permission labels

Base synchronized `6a8f7da`; branch `codex/control-permission-labels`.
Presentation-only fast lane following the user's requested rename.

Historical checkpoint: the user subsequently selected the established
Arm/Disarm vocabulary. The [follow-up](restore-arm-disarm-labels.md) restores
those labels while retaining plain-language permission help and all guards.

## Acceptance

- [x] Current guarded H2 buttons read Enable control / Disable control; visible
  states/warnings use the same wording and explain one-target/expiry behavior.
- [x] Explain that disabling permission does not stop a motor, disconnect,
  stop receiving or undo a command. No auto-enable or new measurement mode.
- [x] Existing callback names, wire enums, technical audit facts and all
  capability/fault/expiry/one-use/Disconnect guards remain unchanged.
- [x] Real component/fake invocation regressions verify the new labels call the
  same commands and preserve locked-out behavior; build/aggregate checks pass.
- [x] Getting-started instructions match the labels and distinguish old H2
  firmware from current RX-v2. No hardware or native-window proof claimed.

Use focused `test:h2` red-first for labels. Final frontend gate uses the
verified Node/npm runtime, `npm ci`, build and `test:frontend`; Markdown and
diff checks, not another unchanged Rust workspace gate. This label-only slice
does not redesign the UI, choose cyclic authority or alter runtime policy.

Batch continuation: integrate/synchronize, then pending-command/required-audit
contract and software work under the
[guarded observer's return point](session-v2-guarded-observer.md#exact-return-point-after-integration).

Evidence: label test failed on missing Enable control before the UI change.
Updated real-component regression passes including unchanged `arm_live_h2_gateway`
and `disarm_live_h2_gateway` callbacks, fault locks, pending states and no
automatic enable on render. Node 24.21.0 / explicitly selected npm 11.19.0:
clean `npm ci`, build and aggregate frontend regressions PASS. Logs
`/tmp/cansim-control-labels-*-reference.log`. The saved Node tree contained npm
11.11.0, so developer instructions now require checking both versions instead
of assuming they match. No global tools, dependency versions or lockfile changed.
Install-script warnings were reported; build/regressions passed without adding
script-policy overrides. Native rendering, platform/HIL and full UI design
remain unproved. Final Markdown/diff inspection follows; Rust is unchanged.

# Restore familiar Arm / Disarm labels

Base synchronized `74ba47b` (PR #56); branch `codex/restore-arm-disarm-labels`.
Presentation-only fast lane following the user's vocabulary decision.

- Restore Arm/Disarm buttons and armed/disarmed/pending states; retain the
  control-permission heading and plain-language one-use/expiry explanation.
- Preserve backend callbacks, wire/audit terms and all capability/fault/grant
  guards. Rendering must never send Arm. Disarm is not a motor stop.
- Real-component/fake-call regression fails on the missing Arm label first;
  focused H2, reference frontend install/build/aggregate and docs/diff checks
  must pass. No native-window or HIL acceptance claimed; Rust is unchanged.

Next: approved compact audit companion records and finite writer/reader, then
the exact asynchronous ACK/revalidation barrier before guarded dispatch.

Evidence: focused H2 red then green; reference Node 24.21.0 / npm 11.19.0
clean install, build and aggregate frontend regressions PASS. Logs
`/tmp/cansim-arm-labels-{install,build,tests}.log`. Markdown validates 200 files;
diff checks pass. No runtime Rust changes or native/hardware actions.

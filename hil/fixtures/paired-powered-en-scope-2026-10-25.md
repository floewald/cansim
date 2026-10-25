# One gateway opening with powered EN scope — 2026-10-25

## Scope and identity

User reports the DSO138 powered and connected to EN, supplies an armed-screen
photo (Running/DC/1V/div/0.5ms/div/Single/falling/2.49V), then freshly confirms
the remaining HIL unchanged: gateway0001/ECU6, isolated500k/shared GND/termination,
servo disconnected/unpowered, eight probes and PulseView closed. Source is
tracked-clean `4c8b172`; user PulseView preset remains untracked/preserved.
Installed gateway basis remains normal-main0ef2118/app63f8d9c8 and unchanged
operator confirmation, not new readback. No ESP firmware or wiring change by us.

Fresh checks find both endpoints present/unowned and no acquisition/helper.
Pinned sigrokc91957a7/helper20b18fc2/saved analyser5c46da40 match. Execute once:

```text
python3 hil/host/paired_analyser_check.py --approved-single-rx-check --output target/cansim/paired-scope-en-20261025-4c8b172-once
```

One opening, no reset/flash/Arm/motor/ECU action, no second attempt. The helper's
three bounded Discover retransmissions are within this opening; no Start/Stop
after failed discovery. No scope/probe operation is automated.

## Observed result and important starting-state limit

The owner again reaches the discovery deadline at1.659helper-host seconds,
zero frames, Stop unconfirmed, retained fault and no omissions. Its30s hold/
close completes, helper returns1. Capture returns0; wrapper correctly fails,
saves `failure.json` and does not claim paired acceptance. Ports are free
afterward; no owner is killed or recovery attempted.

Offline-only saved analysis and file-only UART decode retain:

- Full50M samples/2MHz/25s,2442completed nonzero transfers, no source concerns.
- Three requests:48accepted host bytes equal all48decoded RX0 bytes, with no
  warnings/stderr. TX0 has zero edges/decoded bytes; host reads zero bytes.
- **CTX has zero edges from capture start**, and CRX is already dense from the
  first samples (4,379,388edges). This is not a fresh healthy-to-failed
  transition or a new loss of ACK caused by this opening. The starting state
  is compatible with the unresolved previous failed run.
- GPIO0 has no edges; EN has one transition cluster starting at1.9918775sample
  seconds, first continuous digital-low142.5us and full edge envelope170.5us.
  First RX0 edge is2.071449s. No current UART reset/watchdog text is observed.
- GPIO25/26 remain inactive; the normal image supplies no progress witnesses.
- Host diagnostics finish untruncated:35events/48bytes. No full-pair verifier
  override or acceptance pass is forced past the helper fault.

Operator reports HOLD after the sole opening and sends its frozen scope photo.
It shows an EN drop with gradual recovery. The visible minimum is estimated
at roughly1.2V relative to the displayed zero marker/1V divisions; this is an
uncalibrated photo estimate, not a certified minimum, sub-bandwidth pulse bound
or ESP reset-threshold verdict. No exact scope/analyser clock alignment is
claimed. The image is retained locally as `scope-en-hold.jpg` with the raw run.

Powering the scope did not restore the existing failed connection state. This
does **not** establish whether scope loading contributed to the original event,
prove the supply stable, confirm a watchdog reset or identify who pulled EN.
Do not infer those from repeated failure starting from an unqualified state.

## Next discriminator and software-installation check

Before another fault-inception experiment, require a documented known-healthy
baseline (actual app progress/ACK evidence), not just present USB endpoints.
Any reset or diagnostic-image deployment to obtain that baseline needs its own
explicit scope. Preserve the current failed evidence rather than reopening.

The narrowed FTA is: external EN/control-line disturbance,3V3 supply dip,
internal CPU/UART/interrupt stall, or a retained prior fault. DTR/RTS plus
analogue EN/3V3 separates electrical branches; reused task-witness/console
instrumentation can distinguish internal progress/reset boundaries. Existing
historical register dumps and TWDT-hook limits are already retained on the
parked investigation branch; no new catch-all ISR wrapper or duplicate broad
review is implemented here. Generic timeout/feeding changes would mask evidence.

Read-only host checks still show macOS26.6.2/25G83, SIP enabled and no exposed
XHC capture interface. Current official Wireshark download is stable4.6.9,
macOS Universal image. Installing the viewer alone does not supply a missing
USB backend. ChmodBPF grants capture-device access where available, not USB
controller instrumentation or SIP bypass. No installation/security/driver/logging
change is made. See [official install guidance](https://www.wireshark.org/docs/wsug_html_chunked/ChBuildInstallOSXInstall.html)
and [USB-capture limitations](https://wiki.wireshark.org/CaptureSetup/USB).

## Evidence

Original logs/receipts/waveform/manifest/failure receipt and derived analysis/
UART annotations remain local under
`target/cansim/paired-scope-en-20261025-4c8b172-once/`. Offline inspection reuses
the earlier saved `inspect_failed_pair.py` with only its input root substituted;
earlier originals remain unchanged. No raw trace/photo is committed.

Waveform SHA256:
`8c18703bd58e1ef377f89873d876e756d3f13cb8c4cd53bc022834e1cf352eea`.

# Tauri desktop tracer probe

## Outcome

Test the provisional Tauri/React shell with the existing deterministic
`motor-v1` application operation. The probe must render virtual topology,
bounded raw-CAN observation pages, decoded motor state, a raw-linked chart, a
row inspector, and a fixed-preset selector in a native window.

## Scope and acceptance checks

1. The Tauri backend depends inward on `cansim-application`; neither the core
   nor fixture imports Tauri, React, browser APIs, or UI timing.
2. Selecting either fixed preset creates only an application-owned completed
   virtual session. The desktop adapter requests immutable observation pages
   through its bounded query; it owns only the continuation cursor.
3. The UI visibly states that it is virtual-only and exposes no physical
   adapter, recording, file, network, or arbitrary-send capability.
4. The frontend builds locally and the Rust desktop package compiles on the
   current macOS development host.

## Non-goals

- Representative high-rate performance validation, recorder behavior, push
  subscriptions, replay, persistent workspace state, or general panels.
- Selecting the permanent desktop stack, adding Node tooling to the ordinary
  Rust quality gate, or claiming Windows/Linux runtime verification.
- ESP32 communication or any physical transmission.

## Evidence and revisit point

The probe establishes API and packaging friction at the motor fixture's low
rate only. T4 remains open until a representative workload proves bounded
trace delivery/rendering without changing the canonical journal or simulation.
At that point, retain Tauri/React only if its measured behavior and operating
system support remain suitable.

## Evidence matrix

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| The application owns deterministic simulation while the desktop layer requests read-only pages. | `completed_demo_session_pages_the_same_raw_trace_without_mutating_it` pages a completed session and verifies its report is unchanged. | Small pages must continue through every raw observation without changing the session. | A live/polling session, subscription delivery, recording, or replay. |
| The desktop adapter maps bounded raw evidence and fixture interpretation. | `forward_stop_reverse_maps_pages_from_the_virtual_observation_query` checks Classic CAN/CAN FD rows, source sequence, payloads, and continuation. | `paging_without_a_selected_virtual_session_is_rejected` rejects a page request before any virtual session exists. | Rendering, mouse interaction, accessibility, or high-rate behavior in a native window. |
| No physical bus can be selected or sent through this probe. | The Tauri command surface has only fixed-preset selection and page continuation; its capability file grants only `core:default`. | `token_parser_rejects_a_non_virtual_preset` rejects an attempt to name a physical preset. | A formal hardware-safety contract; that remains F5/H1 onward. |
| The selected frontend/native packaging path builds on this host. | `npm run build`, `cargo test -p cansim-desktop`, and unbundled `npm run tauri build -- --no-bundle` complete on macOS. | Type mismatches or unavailable Rust/UI bindings fail the local build. | A real unlocked-window smoke check, Windows/Linux runtime proof, and representative-load performance. |

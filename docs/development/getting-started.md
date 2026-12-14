# Developer getting started

## Current state

This repository has a pinned Rust Cargo workspace,
the transport-independent `cansim-core` domain crate, a separate `motor-v1`
fixture, a thin application report/CLI layer, and a portable `cargo xtask`
quality gate. The Tauri/React desktop includes a manually stepped virtual servo
workspace with a panel, chart, raw trace and saved-recording reader, alongside
earlier bounded historical tracer views. There are
also separately guarded physical serial adapters and ESP-IDF firmware with
opt-in bench commands. An optional GitHub Actions mirror is prepared but
**disabled** to reserve free minutes for another repository. Hardware checks
are not part of the normal deterministic gate.

Install Rustup if needed. Cargo reads `rust-toolchain.toml` and will select (or
on a fresh machine, download) Rust `1.96.1` with `rustfmt` and `clippy`.

Run the complete current local gate from the workspace root:

```text
cargo xtask check
```

Run the user-facing virtual tracer independently of the development gate:

```text
cargo run --quiet --locked -p cansim-cli -- demo motor-v1 --trace
```

It proves no physical hardware behavior. F6a's Rust-core harness is settled by
[ADR 0006](../adr/0006-rust-core-bootstrap-and-local-quality-gate.md).

## Windows x64 development and virtual smoke test

Use Git for Windows and a short local checkout path such as `C:\src\cansim`.
Install the Visual Studio **Desktop development with C++** workload and Windows
SDK, WebView2 Runtime, and Rustup with the `x86_64-pc-windows-msvc` host.
See [Tauri's Windows prerequisites](https://v2.tauri.app/start/prerequisites/#windows).
Use the [reference Node and npm versions](#frontend-runtime-and-validation).
The tests also call Python 3 as `python` on Windows and `python3` elsewhere.
Opening the Door example does not run Python.

Run these commands from the repository root in PowerShell. Stop if a command
fails. Use `npm.cmd` to invoke npm directly without changing script policy.

```powershell
python --version
node --version
npm.cmd --version
rustup show active-toolchain
cargo xtask check
npm.cmd --prefix apps/cansim-desktop ci
npm.cmd --prefix apps/cansim-desktop run build
npm.cmd --prefix apps/cansim-desktop run test:frontend
cargo test --locked -p cansim-desktop
cargo clippy --locked -p cansim-desktop --all-targets -- -D warnings
cargo build --locked --release --features tauri/custom-protocol -p cansim-cli -p cansim-automation -p cansim-desktop
```

With the default Cargo output directory, copy the editable examples beside
the release executable. Use a fresh destination to avoid overwriting edits.

```powershell
$kit = Join-Path $PWD 'target\release'
if (Test-Path "$kit\Examples") { throw 'Keep existing edits. Choose a fresh kit directory.' }
Copy-Item -Recurse .\examples "$kit\Examples"
& "$kit\cansim-cli.exe" demo motor-v1
& "$kit\cansim-cli.exe" run configured-measurement --input "$kit\Examples\door-project" --operations "$kit\Examples\door-project\lock.operations.json"
& "$kit\cansim-desktop.exe"
```

Expect 11 virtual frame observations and a separate Door result with
`LockState` raw value `2`. Confirm that the desktop opens Bench, previews the
[Door project](../user-guide/portable-door-project.md) and can run it virtually.
Move the kit to a path with spaces and repeat. Keep the three executables,
their required runtime DLLs and `Examples` together. An installed WebView2
Runtime is still needed. Development builds without a sibling `Examples`
directory use the checkout. Release builds on Windows use the kit.

Git attributes preserve the bytes used by project hashes and source
fingerprints. If an older checkout has CRLF conversions, test in a fresh clone
before modifying anything. Keep local work and the original manifest intact.
See the [Windows workbench plan](../plans/windows-workbench.md) for evidence
and pending native checks.

## Read-only device candidates

From the repository root:

```sh
cargo run --quiet --locked -p cansim-cli -- devices serial
```

This reports serial endpoints and optional OS-reported USB vendor/product IDs,
serial number, manufacturer and product. It does not open ports, probe firmware,
assign gateway/ECU roles, configure CAN or grant transmit authority.
System/Bluetooth endpoints may appear; macOS `cu` and `tty` aliases can refer to
the same physical connection. Candidate count is not physical-device count.
Missing or duplicate USB serial numbers are not permanent reconnect keys.
Enumeration failure is distinct from a successful empty list.

The application-owned discovery port also permits non-USB providers. A Vector
provider is not implemented; its exact hardware, SDK and supported OS must be
chosen first. The serial dependency's default features stay disabled to avoid
its optional Linux probing path. Native macOS metadata listing has been checked
without HIL; native Windows/Linux execution and real-board metadata remain open.
See the [discovery checkpoint](../plans/read-only-device-discovery.md).

In the desktop, open **Hardware → Refresh devices** for the same discovery
service. No enumeration starts merely by opening that view. Selecting a radio
button only inspects reported candidate details; it does not populate an
Operate port, connect or arm. Refresh discards the previous selection/list,
including on failure. Only serial enumeration is installed today; Vector and
other backends can later supply the same application interface.

Focused software-only regressions:

```sh
npm --prefix apps/cansim-desktop run test:hardware
cargo test --locked -p cansim-desktop desktop_inventory
```

These cover DTO/error mapping and component behaviour with fake responses;
they are not native-window or physical-board proof. See the
[Hardware list plan](../plans/hardware-device-list.md).

## Experimental desktop tracer

### Virtual project read model (W1)

`MotorDemoSession::project_snapshot()` returns the fixed virtual bus, actor
nodes, embedded command-only DBC catalog and selected completed preset. It
is a passive application API, not a new CLI command or saved workspace file.
See the [workbench plan](../plans/workbench-foundation.md) for its scope.

Run its focused contract tests with:

```text
cargo test -p cansim-application --test virtual_workbench_project_contract
```

### Frontend runtime and validation

Reference environment: **Node 24.21.0 / npm 11.19.0**, verified with a clean
lockfile install, build and all browserless regressions on macOS. Select the
version in `apps/cansim-desktop/.node-version` using your preferred Node manager,
and select the reference npm separately if needed; do not assume the npm bundled
with an existing Node installation matches it. `packageManager` records npm's
exact reference, while `engines` warns outside Node 24 / npm 11 at the
specified minimums. No global install, automatic switch or mandatory hook is
introduced. Check `node --version` and `npm --version` before validation.

The committed `package-lock.json` is authoritative. Use `npm ci` for development
and CI installs; it does not update dependencies. Version/lockfile updates are
separate reviewed changes and must rerun build and the full frontend gate.

From the repository root:

```text
npm --prefix apps/cansim-desktop ci
npm --prefix apps/cansim-desktop run build
npm --prefix apps/cansim-desktop run test:frontend
```

`test:frontend` runs all focused browserless regressions, including tests named
H1/H2/Hardware that use fake calls, not real devices. Existing focused scripts
remain available for fast development loops. Its tooling test checks that no
focused script is omitted/duplicated and that a failed first step stops the
aggregate with a nonzero exit. Keep physical/native actions out of `test:*`.

This gate proves TypeScript compilation/bundling and regression behavior, not
native windows, Windows/Linux runtime, performance/load, firmware or physical
CAN. Native Rust adapter tests stay a separate explicit check. See the
[local quality gate](local-quality-gate.md#optional-ci-mirror-disabled).

### Desktop commands

The desktop probe is deliberately outside the ordinary Rust-core quality gate:
it adds Node and native-window tooling, neither of which should slow down every
core change. It is a low-rate usability/toolchain experiment, not evidence for
recording throughput or a final framework choice.

```text
cd apps/cansim-desktop
npm ci
npm run build
npm run tauri dev
```

It starts in Bench with a bundled virtual servo example; Operate contains its
panel, chart and raw trace, while Analysis reads saved virtual recordings.
The [software-only demo guide](../user-guide/demo-getting-started.md) provides
the presenter's complete route. The desktop also offers historical fixtures,
development-recording and fake-bench views, plus separate physical tools.
The physical views require explicit port selection;
H2 can send only one fixed motor target per grant. See the
[demo guide](../user-guide/demo-getting-started.md) for hardware steps and
non-claims. Before changing its backend mapping, run
`cargo test -p cansim-desktop`; the initial macOS compile check is
`cargo check -p cansim-desktop`. See the
[desktop-tracer plan](../plans/tauri-desktop-tracer-probe.md) for its limits.

**Bench** offers the [virtual motor workspace](../user-guide/motor-workspace.md):
explicitly load a saved definition or bundled example there, then use Operate
to Start, choose targets and manually Advance the virtual clock. This has no
hardware authority. Analysis also offers historical fixture and development
recording views in its source selector. Hardware offers explicit read-only
discovery and separately saved CAN bindings, not a device editor. The narrow
left activity bar switches workspaces; **Settings** at its bottom opens a
separate full-width view, with Appearance offering System, Dark and Light.
Settings starts closed; **Back to workspace** or a workspace button returns
to the document. **View** in the header toggles signal charts and raw traces
(frames and events); both start visible. Hiding a pane does not stop recording
or a session, and does not hide H2 authority, command audit or its separate
diagnostic concerns. Live node monitoring is not implemented yet. Navigation
does not disconnect visited ESP tools; use their explicit lifecycle controls
in Operate. Before reloading development UI, Disarm and Disconnect physical
sessions: these navigation tests do not cover development reloads. See the
[shell checkpoint](../plans/workbench-window-shell.md) for its original scope
and the [workbench layout guide](../user-guide/workbench-layout.md) for current
virtual pane and detached-graphics behavior.

### Background ESP recording backend

The [native H1 binding](../plans/native-h1-recording-binding.md) supplies
receive-only background recording commands; frontend controls are the next
slice. The fake recording UI still uses manual Advance. Test the new backend
without hardware:

```sh
cargo test --locked -p cansim-esp32-serial recording_source
cargo test --locked -p cansim-desktop --offline h1_recordings
cargo test --locked -p cansim-desktop --offline gateway_lease
```

Native commands are `start_h1_recording` (explicit port/adapter/channel),
`list_h1_recordings`, `get_h1_recording_health`, `stop_h1_recording`,
`finalize_h1_recording`, `forget_h1_recording` and `reopen_h1_recording`.
Attempt actions use only owned canonical decimal tokens. Settings bind at Start;
health reads cannot drive intake. Reopen returns the first 16 raw facts with
`hasMore`, not a live chart or full pagination API. A failed attempt still needs
Stop to release gateway ownership, and cannot be finalized. `gatewayLeaseHeld`
is distinct from `workerJoinPending`; no-worker failures can still owe Stop.
Forget/Reopen refuse until that native lease is released. H1 view, H2 control
and recording share one app-instance gateway lease, not an OS-wide lock. These
tests do not open devices or establish native-window/HIL/load acceptance.

## Read in this order

1. [Product vision and scope](../product/vision-and-scope.md).
2. [Architecture overview](../architecture/overview.md) and
   [simulation contract](../architecture/simulation-contract.md).
3. [Engineering harness](../engineering/harness.md) and the
   [local quality gate](local-quality-gate.md).
4. The relevant ADR and implementation plan—for the first slice, the
   [contract stack](../plans/contract-stack-and-tracer-bullets.md) and
   [motor tracer plan](../plans/motor-virtual-ecu-tracer-bullet.md).

## How we make a change

1. State the narrow outcome, non-goals, risks, and observable acceptance
   checks.
2. Keep the dependency direction intact: UI and automation clients use
   application services; application uses domain contracts; adapters depend
   inward on those contracts.
3. For non-trivial behavior, write the lowest-layer failing test first. Virtual
   time and virtual CAN are the normal proof environment.
4. Implement one small vertical slice, then run the local gate appropriate to
   the repository stage.
5. Update the user guide if the user-visible behavior changed, and update an
   ADR or plan if the architectural decision changed.

Hardware remains a separately selected, explicitly armed HIL lane. It is not a
substitute for deterministic virtual tests and must never be required for the
normal local gate.

## Current command surface

| Command | What it checks |
| --- | --- |
| `cargo xtask fmt` | Rust formatting without rewriting files. |
| `cargo xtask lint` | Clippy with warnings denied. |
| `cargo xtask test` | All deterministic Rust and Rustdoc tests. |
| `cargo xtask test-core` | The Cansim domain crate's tests. |
| `cargo xtask docs` | Markdown final-newline/trailing-whitespace and simple local-relative-link checks. |
| `cargo xtask check` | Format, lint, test, and docs in that order. |
| `cargo run --quiet --locked -p cansim-cli -- demo motor-v1` | One-second all-virtual motor tracer summary. Add `--trace` for raw frame rows. |
| `npm run build` in `apps/cansim-desktop` | Type-check and build the experimental React view. |
| `npm run test:frontend` in `apps/cansim-desktop` | All browserless regression scripts, fail-fast; no native window or hardware. |
| `npm run test:h2` in `apps/cansim-desktop` | Fake desktop calls exercise H2 observation-fault/control presentation without hardware. |
| `npm run test:shell` in `apps/cansim-desktop` | Navigation, appearance, source selection and physical-tool lifetime structure with no hardware calls. |
| `npm run tauri dev` in `apps/cansim-desktop` | Open the desktop workbench; physical connections remain explicit and opt-in. |

Coverage tooling and representative-load UI tests are intentionally deferred.
The optional CI mirror is prepared but disabled; enabling it requires an
explicit budget decision. Physical commands are documented in the
[demo guide](../user-guide/demo-getting-started.md) and remain opt-in. The
isolated desktop probe's Node/native checks are
run only when that surface changes. See
[ADR 0006](../adr/0006-rust-core-bootstrap-and-local-quality-gate.md) for the
reason and revisit points.

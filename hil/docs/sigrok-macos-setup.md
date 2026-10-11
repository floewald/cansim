# Prepared sigrok installation on this Mac

Verified 2026-10-11 on Apple Silicon macOS. This is an external bench tool,
not a dependency of the Cansim product or its ordinary tests. The user
authorized software installation/build only; no hardware was accessed.

## Start here

From the Cansim repository root:

```sh
bash hil/host/analyser-tools check
bash hil/host/analyser-tools demo
```

The helper now finds the local prefix automatically. No PATH edit or shell
startup change is needed. `demo` opens synthetic input; it disables global
device discovery and previous-session restoration. Close it before the real
experiment. At the bench, after confirming the analyser/probe setup:

```sh
bash hil/host/analyser-tools empty
```

Then explicitly select the verified analyser driver/device in the GUI. The
[beginner walkthrough](logic-analyser-getting-started.md) covers pin labels,
2 MHz sampling, 115200 8N1 decoding and the paired host capture. Do not infer
that software preparation establishes input voltage ratings or permission to
scan/upload runtime firmware. No analyser or ESP firmware was uploaded here.

## What was built

Install prefix: `target/cansim/sigrok-prefix/`; logs/builds:
`target/cansim/sigrok-build/`; official dependency sources:
`target/cansim/sigrok-src/`. These are ignored local files, not committed
executables. **`cargo clean` removes this installation.** Do not move it: linked
libraries contain absolute prefix/Homebrew paths. It is not a portable,
self-contained `.app` bundle, and Homebrew upgrades may require rebuilding.

| Component | Exact source revision / runtime |
| --- | --- |
| Sibling PulseView, clean and matching freshly fetched upstream master | `af02198741b4e57c9f9b796bd5e6c0f2ae9f2f2b` / 0.5.0-git-af02198 |
| libsigrok | `0bc2487778e660f4d3116729b6f4aee2b1996bb0` / 0.6.0-git |
| libsigrokdecode | `71f451443029322d57376214c330b518efd84f88` / 0.6.0-git |
| sigrok-cli | `f44dd91347e7ac797cefc23162b9fcf0b7329f1f` / 0.8.0-git |
| FX2 runtime firmware source | `0f2d3242ffb5582e5b9a018ed9ae9812d517a56e` |
| GUI/runtime dependencies | Qt 5.15.19, glibmm 2.88.1, Boost 1.90, embedded Python 3.12.13 |

Only **demo** and **fx2lafw** device drivers are enabled in this bounded build.
All installed protocol decoders are available, including UART; this does not
establish hardware support or decoding correctness for every listed protocol.
The FX2 `.fw` files are installed under the prefix's `share/sigrok-firmware/`,
which the running library reports as a search path. They are prepared files,
not proof this analyser is FX2-based or that a runtime upload will succeed.

Homebrew installed Qt5, glibmm, pkgconf, Automake, SWIG, autoconf-archive and
Doxygen plus their dependencies. Existing Boost, glib, libusb, libzip, libtool,
SDCC and Python were reused. No security override, system-wide sigrok install
or shell-profile edit was made. Qt5 follows its upstream open-source licensing;
this local tool build is not a redistribution decision for Cansim.

## Repeat the software checks

```sh
bash hil/host/tests/analyser-tools-contract.sh
bash hil/host/tests/analyser-offline-contract.sh
QT_QPA_PLATFORM=offscreen target/cansim/sigrok-prefix/bin/pulseview -D -c -V
```

The first test uses fake executables, including missing tools, explicit override
refusal, local-prefix/PATH selection and launch failures. The second generates
two UART lines with known, different byte sequences, decodes each, writes a
native `.sr` and verifies both after reopening. It uses no device driver or
physical input and also tests an explicit relative CLI path with no CLI on PATH.
The third initializes Qt/libraries and lists version/features
without scanning; **bare `pulseview -V` is not equivalent**.

Both executables are ARM64. A three-second **offscreen**, synthetic PulseView
window also stayed alive until its own process was terminated by the check.
This is startup evidence, not an inspection of the native desktop rendering,
successful real USB capture, timing quality or repair of the ESP startup fault.

## Build recipe and recoverable failures

Builds used official GitHub `sigrokproject` sources pinned above, with sibling
PulseView as the GUI source. Run Autotools `./autogen.sh` in each downloaded
source, then configure/make/install in its separate build directory. Keep
the prefix at the same absolute location; use `-j4` for the measured build.

Configure libsigrok with:

```text
--prefix=<absolute-prefix> --disable-all-drivers --enable-demo --enable-fx2lafw
--enable-cxx --disable-python --disable-ruby --disable-java
```

For libsigrokdecode, set `PYTHON3=/opt/homebrew/bin/python3.12` and include
`/opt/homebrew/opt/python@3.12/lib/pkgconfig` in `PKG_CONFIG_PATH`, so the
interpreter matches its embedding headers/library. For CLI/PulseView include
the prefix's `lib/pkgconfig` as well. Disabling libsigrok's Python **bindings**
does not disable libsigrokdecode's embedded Python protocol decoders.

Autotools configuration in the restricted environment initially left Libtool's
`max_cmd_len` empty after a denied macOS `sysctl` query. That produced broken
piecewise linking/undefined symbols. Reconfiguring with
`lt_cv_sys_max_cmd_len=65536`, cleaning only the affected ignored component
build products, then rebuilding succeeded without upstream code changes. Set
that configure cache value for these restricted build commands; do not hide
future linker errors or assume this explains an unrelated failure.

PulseView CMake configuration used:

```text
-DCMAKE_INSTALL_PREFIX=<absolute-prefix>
-DCMAKE_PREFIX_PATH=/opt/homebrew/opt/qt@5;/opt/homebrew/opt/boost
-DCMAKE_INSTALL_RPATH_USE_LINK_PATH=ON -DCMAKE_POLICY_VERSION_MINIMUM=3.5
-DENABLE_DECODE=ON -DENABLE_TS_UPDATE=OFF -DENABLE_TESTS=OFF
```

Then `cmake --build <build-directory> -j4` and `cmake --install
<build-directory>`. FX2 firmware uses Autotools/SDCC with the same prefix;
`make install` copies files locally, not into the analyser. Third-party compiler
warnings remain in the local logs; successful build/offline checks are not an
upstream full test-suite or warning-free claim.

If a launch fails, preserve its error and consult the corresponding log; do
not bypass macOS security or silently scan/reflash hardware as a remedy.

Upstream context: [Mac build guide](https://sigrok.org/wiki/Mac_OS_X),
[build requirements](https://sigrok.org/wiki/Building) and
[firmware lookup](https://sigrok.org/wiki/Firmware). The exact recipe above,
not a blindly copied older wiki dependency list, describes this verified build.

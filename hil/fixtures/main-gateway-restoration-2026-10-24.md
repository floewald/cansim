# Normal main gateway restoration — 2026-10-24

The user requests the latest `main` firmware on the gateway before returning
to product work, then freshly confirms “Hil untouched” against the stated
gateway0001/ECU6, isolated500k/shared GND/termination, servo disconnected and
PulseView-closed preflight. One gateway-only flash; ECU untouched. No additional
capture, handshake, motor command, monitor session or retry.

## Source and artifacts

`main` and `origin/main` are synchronized at
`0ef21183d4d703a6303cee6f09d11f81247bc437`. Build/flash run from that exact clean
tracked checkout using normal `session-v2-guarded`, pinned ESP-IDF
`b774170ff46c393eeb5e495ea37936038d3f4f4f` and observed gateway board configuration
SHA256 `4eb46c817bb10df19f53258c4f06031750be54f4bdf411e53d2db62980e32cfd`.
Existing normal app/ELF/manifest are copied before rebuilding; diagnostic A/B
images and all earlier raw evidence remain untouched.

| Artifact | SHA256 |
| --- | --- |
| Application,181552bytes | `63f8d9c873503d172afccfa484dfabd3644ab8be1922a6b468f4646eed04c489` |
| Application ELF | `f5540cb621d2b82373433ba38bebef457fe5133972ef69946f1e70010cc01a95` |
| Bootloader | `394a034b104f5f69f53f99920f99c7f78582159e916e1368ab220d040cbf6296` |
| Partition table | `7f00b6c042a89b15b0cac534f82ed988caf29278ff5700b0c511eb1b5bb7c820` |

Build/configuration and defined ELF symbols show no task-witness/runtime-marker
functions, console None, and no application/bootloader logging. No experimental
FIFO wrapper or tick observer is included. Normal guarded capture/control
policy remains; a flash does not grant permission to send an application CAN
command. The historical watchdog cause is still unknown.

## Execution and result

Fresh ownership check before the one-use flash controller: both endpoints free;
no owner terminated. Existing `h1ctl v2-guarded-flash` verifies the complete
source/SDK/board/three-image manifest before esptool. Explicit configuration
sets connect/open/write-block attempts1, with matching environment overrides
for connect/open. Standard before/after flasher resets only; no extra reset.

**PASS:** flasher exits0, all three image writes report hash verification and
the standard RTS hard-reset return is recorded. Both serial endpoints are
unowned afterwards. This verifies deployment, not runtime handshake, CAN intake,
long-session reliability or incident#86 closure. No new diagnostic run follows.

Retained ignored root: `target/cansim/main-gateway-restore-20261024-ok1Xjj/`:
build/flash logs, exclusive parent receipts, one-use controller/config and
complete new `image/` bundle with original manifest/ELF/config/flash inputs.
Flash-log SHA256:
`a9cbbf238ab2530c0f64da353dde8e46e75516dae1eb7eabd87649e1d5432345`.

Working tree returns to the docs-only cleanup branch after verified flashing;
runtime source remains the main baseline. User PulseView preset hash is
unchanged. No target-folder cleanup, process termination, push or merge occurs.

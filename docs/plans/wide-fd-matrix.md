# Wide CAN FD matrix inspection

Branch `codex/recover-wide-fd-matrix` started at synchronized main
`b28baecf32a6a03e7bca90e6bda32a18dc4c0d0f`. It recovers the importer,
decoder, projections and example from `codex/arxml-fd-matrix` (`e48ae61`)
and adapts the ARXML checkout rule from `codex/windows-toolkit` (`f84fa62`).
The old planning changes, packaging and physical adapters are outside scope.

## Acceptance and review

The risk is silent truncation of absolute signal offsets above 255. Check the
last bit in a shifted PDU for every supported nonempty FD length and distinguish
the final two bytes from bytes 30–31 in the [64-byte example](../../examples/arxml/wide-fd-matrix.arxml).
Reject a two-bit signal at bit 511, invalid lengths and Classic data used in
place of FD. Keep the existing message, signal, XML and response limits.
Extraction still visits at most 16 bits per signal.

The profile uses [the core frame forms](../adr/0005-v1-can-frame-forms-and-extension-seam.md).
A zero-length frame is legal in the core but cannot contain a matrix signal.
A frame must explicitly identify FD. Stop the review when form and length
checks precede decoding, offset validation precedes addition and narrowing,
and the same absolute positions survive both public projections.

## AI and API impact

- The Rust signal offset accessor and application matrix field widen from
  `u8` to `u16`. Existing JSON fields remain integers. Clients must handle
  frame offsets through 511. DBC syntax and the bundled 16-byte tracer stay
  unchanged.
- The legacy desktop explorer and [read-only MCP tool](../user-guide/virtual-ai-automation.md)
  share the application importer. The tool accepts inline source only. No
  additional filesystem, session, control or hardware permissions are needed.
- The source digest covers original bytes. ARXML files keep their line endings
  even under the Windows example checkout rules. Ticket reports fingerprint
  the decoder source and therefore receive a new implementation digest.

## Verification on 2026-12-14

- Before the port, the legal-length and 64-byte tests failed and a real Git
  checkout changed CRLF input. Afterwards all seven focused decoder tests,
  three matrix bridge tests, two native projections and the frontend explorer
  passed. The checkout test covers both automatic conversion settings.
- Scoped review traced bounds through the PDU, full frame and extractor.
  Raw 677 in bytes 62–63 decoded to 67.7 with distinct bytes at 30–31.
  A direct read-only stdio run preserved both LF and CRLF digests, exposed bit
  511 and rejected eight invalid offsets or lengths, including oversized
  integers. Session inspection before and after returned identical results.
- Independent recomputation matched the old and new ticket source digests.
  Both native fixture comparisons differed only in 15 digest values.
- The same offline MCP check opened both 12-byte messages in the repository's
  [C5 echo definition](../../hil/firmware/c5-fd-reference/echo.arxml) and
  located `TestValue` at bit 48. No device was opened.
- The desktop suite passed 160 tests and strict lint on macOS. A clean
  install with Node 24.21.0 and npm 11.19.0, the frontend build and the full
  frontend suite passed. A temporary Git index exported 463 source and fixture
  files byte-for-byte with automatic CRLF conversion both on and off.
- `cargo xtask check` passed 1,110 core tests and checked 399 Markdown files.

No native Windows machine was available. This work does not establish
physical capture, company matrix compatibility or a new route in the default
desktop shell.

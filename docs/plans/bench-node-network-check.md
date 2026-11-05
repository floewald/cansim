# Add a node and verify its message

Continue the Mac workbench trial on `codex/workbench-reset` at b4fdecc. The
user wants a node on the bench to participate in an engineering workflow.
Connect it to the project’s single CAN network, save/reopen it and explicitly
check a real frame exchange in an isolated virtual CAN session.

## Contract and checks

- Existing v1 projects retain their behavior. A v2 bench can contain up to
  eight additional named nodes, all on the bench CAN network. Stable node IDs
  are independent of labels. Placement includes each extra ID once. Each
  optional one-shot message has a standard CAN ID and zero to eight bytes.
  Refuse duplicates, fixture-owned IDs 0x100–0x102, malformed data and
  oversized inputs. Use the existing 32 KiB document limit.
- Wire representation: `nodes: [{id, name, message}]`, with `message` null
  for a listener or `{can_id, data}` for a publisher. Version 1 has no nodes
  field. Version 2 has nodes. Native import/save and MCP use one validator.
- Bench shows Add node, selectable ECU tiles, a CAN bus connection and
  node properties. An engineer can rename, move and remove a node. Show
  one-shot behavior and the selected network. Edits invalidate older check
  results; an active measurement freezes edits. Keep the main panel uncluttered.
- A deliberate virtual network check registers the controller, motor ECU and
  additional nodes on one real virtual CAN bus. Publish one actual Classic
  frame per configured publisher. Return original source, CAN ID, bytes,
  sequence, virtual time and per-node delivery counts. A listener contributes
  no frame. Do not fabricate motor samples or register the physical gateway
  as a logical ECU. This is independent of the servo Run, recordings and HIL.
- Read-only MCP preparation returns the canonical bench. A new virtual-control
  operation and native command share the same check service; verify denial,
  unchanged active workspace and exact source identity. No filesystem paths or
  hardware access are needed. Expose configuration-only extra nodes honestly
  in the scope of normal servo Run.

Deep lane for the shared document and dispatch. Test invalid IDs/frames and
old projects, compose a two-publisher/one-listener exchange, exercise native
save/open, component interaction, real API semantics and a native Mac
walkthrough. Review identity, scope, stale results and physical boundaries.

## Software evidence

- Native application tests cover real journal observations and per-port
  delivery on the existing virtual CAN transport, including listeners,
  source identity, reserved IDs, maximum data size and no self-delivery.
- The local parser retains v1 documents and v2 documents with zero nodes.
  It rejects null or malformed v2 nodes, duplicate identities, incorrect
  placement and out-of-range CAN data. Panel import retains the added nodes.
- The checked-in [Body CAN project](../../examples/servo-workbench/body-can.bench.json)
  saves, lists and reopens through the native catalogue. The read-only MCP
  preparation and virtual-control check use the same validated input.
  Its door frame is #3 at 1 ms and its lamp frame #7 at 2 ms. The listener
  receives both; each publisher receives the other frame. The document digest
  identifies the exact submitted text. Generic project revisions retain
  their own meaning.
- Component regressions cover add, edit, move, remove, a valid zero-byte
  frame, invalid native replies, and stale checks. Independent review found
  an Open reply could replace a draft after an externally started and stopped
  measurement. A run-epoch guard and a deferred-open regression close it.

At code commit `9b79dc2` the relevant software gates passed: core
`cargo xtask check`, 136 native desktop tests, strict native Clippy,
frontend build and regressions (including the final reset UI suite).
The separately packaged Mac app opened its bundled frontend. In the native
window the operator flow added Door ECU (0x301, 01), Lamp ECU (0x302, 02 00)
and a Diagnostic monitor on Body CAN. Save and Project → Open restored all
three nodes. Check network showed both original frames, controller/ECU/monitor
counts of two, and publisher counts of one each. The packaged automation
companion verified the example digest and delivery count over stdio.
The browser layout review covered eight added nodes in light and dark themes.
No serial, physical CAN or servo operation entered these checks.

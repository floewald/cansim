# Prepare a physical-capture workspace definition

This is a **document-only** preparation tool. It validates saved intent and
returns canonical JSON; it does not install a workspace, enable access, open a
port or start capture. The shared runtime grant owner is implemented and tested offline; native
workspace settings and public physical tools remain C5-CAPTURE-INTEGRATION.

Start with the owned [C5 example](../../examples/capture-workspace/c5-receive.json).
It has a stable workspace ID, display name, one explicit channel binding and an
automation policy. Replace the example endpoint in your proposed document when
preparing a real configuration; a valid name does not prove device identity,
firmware readiness, connection availability or permission.

Supported physical-capture policy values:

- `read_only`: the default when the automation object or policy is absent.
- `one_capture_per_approval`: proposed one-attempt lifetime after separate
  operator approval; failure must not refund an admitted attempt.
- `selected_channel_until_revoked`: proposed successive explicit captures after
  separate approval, never automatic retries or a campaign.

All three are saved **policy**, not live authority. The document cannot contain
an enabled bit, token, remaining-use counter or runtime revision. Unknown and
duplicate fields are rejected, including inside the target and automation
objects. Null or unknown policy values refuse. Maximum input is 8192 bytes;
version1 and kind `physical-capture-workspace` are required. Workspace ID is
1..64 ASCII letters/digits/hyphen/underscore; name is 1..128 bytes without control
characters or surrounding spaces. Target validation reuses the provider's rules.

The initial public composition accepts only `esp32-c5-wire3-rx`, channel0,
500000 nominal and2000000 data bit/s. Classic/missing-data-rate, wrong rates and
other providers refuse. The reusable application/JSON adapter takes an explicit
provider registry; it does not hardcode serial or C5 rate rules inward.
Imported ARXML remains separate, and virtual motor definitions are unchanged.

## Use from any MCP client

Call `cansim_capture_workspace_inspect` with `{ "document": "<JSON text>" }`.
This read-only tool returns policy, complete target and canonical `document`,
with `scope: "document_only"`, `validation: "configuration_only"`,
`installed: false`, `grants_hardware_access: false` and
`capture_activation_implemented: false`. These describe this operation, not the
health/authority of some other running session. No shared owner revision changes.
A revoked connection refuses the operation. Additional tool arguments refuse.

An AI can propose a different document and validate it through the same service;
it cannot approve its own physical access through this tool. Persist the returned
canonical document using the client's ordinary local file permissions. No server
filesystem writes or hardware tools are added here.

## Command line

From the repository root:

```sh
cargo run -p cansim-automation --example capture-workspace < examples/capture-workspace/c5-receive.json
```

The example reads at most8193 bytes and refuses oversized input before parsing;
success writes structured JSON to stdout, failure to stderr. This validates
configuration only, with the same provider/service as MCP. See the complete
[workspace policy contract](../architecture/workspace-automation-policy.md) for
live-grant binding, revocation, fault and teardown requirements and the [runtime owner](../architecture/capture-workspace-owner.md);
native UI/MCP activation remains pending. No HIL acceptance follows from these offline tests.

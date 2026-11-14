# Prepare a Jira ticket offline

In **Tickets → Jira import**, choose **Load owned example**. No account is
needed. The example is Cansim-owned synthetic input, not a real Jira ticket.
Choose **Inspect ticket** to see its summary, update token, original response
and selected acceptance data. Enter an authored result summary and choose
**Prepare result draft** to preview a comment body. Nothing is published.
Changing any input clears the old preview. Opening the panel runs nothing.

You may paste a saved **Jira Cloud REST v3 Get issue response** instead. Supply
the exact issue key and a local site label, then optionally an acceptance field
such as `customfield_10001`. This label is provenance, not a URL or authenticated
connection. Selected fields must exist, though null is retained as null. A moved
or renamed issue whose returned key differs is refused for explicit reselection.
Description must have a v3 ADF document envelope or be null. Rich text and
unsupported node details are preserved as JSON rather than silently interpreted.
Data Center is not this profile. See Atlassian's [Get issue reference](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issues/).

The form accepts at most 16384 UTF-8 bytes of response JSON and 4096 bytes of
result text. Do not paste credentials. Imported prose, links and attachments are
inert; Cansim neither follows them nor treats them as executable requirements or
permission. Original response bytes and SHA256 are retained. Selected fields are
normalized JSON, not the original byte layout; the original response remains
available. Results and drafts are in memory only, with no implicit save.

An authored result is **not a computed verdict**. To obtain a modeled verdict,
run the [LOCAL-001 example or comparison](local-ticket.md), then describe what
it actually establishes. An inconclusive or synthetic result is not evidence of
a physical fix. Importing a ticket does not bind its prose to that scenario.

## AI and command line

Call `cansim_workflow_guide` with `{}` for built-in steps and an owned example.
It is available in the executable without the repository or an AGENTS file.
See [packaged AI workflows](packaged-ai-workflows.md).

Read-only MCP clients may call `cansim_jira_ticket_prepare`; this operation only
processes supplied data and has no network, file or publication capability:

```json
{
  "site_label": "fixture",
  "issue_key": "DEMO-1",
  "acceptance_field": "customfield_10001",
  "document": "<complete saved issue-response JSON text>",
  "result_text": "LOCAL-001: inconclusive; synthetic evidence only."
}
```

Omit `result_text` or use null to inspect without preparing a draft. Omit
`acceptance_field` or use null to retain no selected acceptance field. Extra or
duplicate argument fields refuse. `document` is text, never a path/URL. The whole
encoded request must fit 65536 bytes; the response must fit 262144 bytes.
Native and MCP call the same import/draft path. There is no active-workspace
revision or session mutation, and no automatic retry or background job.

Run the owned example through the same projection:

```text
cargo run -p cansim-automation --example jira-ticket
```

The output identifies `profile: jira-cloud-v3-offline`,
`source_kind: untrusted_external_ticket`, `live_verified: false` and
`publication_available: false`. The `ticket` retains original response, digest,
identity/update token and selected fields. A non-null `draft` has state
`prepared`, caller-authored text, expected digest/update and an ADF comment-body
preview. Prepared does not mean sent, accepted or published.

## What the adapter tests establish

The native Rust adapter constructs fixed Jira v3 issue/comment paths through an
injected HTTP request/response port. Controlled owned fixtures test exact paths,
401/403 denial, 404 absence, 429 rate-limit advice, malformed or oversized input,
bounded pagination and changed-ticket refusal. They do not exercise live HTTP,
TLS, credentials or a real Jira installation. No production network transport is
installed. Comment pagination is bounded to four requests/64 comments; changing
counts, repeated IDs, missing progress or excessive input refuse the collection
rather than inventing a complete history.

The internal publication owner is tested but not exposed by native or MCP.
It requires explicit approval, re-reads the exact ticket and compares the
snapshot before one POST. The update token and original-byte digest are a
conservative freshness check, not an atomic server-side lock. A remote edit can
still happen between GET and POST. Formatting-only response changes may also
refuse the old draft. Each owner allows one attempt and cannot be copied; a
failed or uncertain attempt cannot silently retry. A newly prepared draft is
not deduplication proof for an earlier uncertain write.

A valid 201 comment identifier is an acceptance receipt. Transport failure,
5xx, redirects or malformed successful replies remain uncertain. The adapter
preserves rate-limit advice without retrying; see Atlassian's
[comment API](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issue-comments/)
and [rate-limit guidance](https://developer.atlassian.com/cloud/jira/platform/rate-limiting/).

JIRA2 remains open: choose a real site and Cloud/Data Center profile, settle
credential/callback storage with no embedded shared secret, implement bounded
live transport, then deliver authenticated import and explicit publication to
native and MCP together. Uncertain writes need operator reconciliation before
another publication. No current grant for CAN capture authorizes Jira writes.

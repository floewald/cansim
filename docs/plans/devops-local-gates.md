# Local-first DevOps hardening

Branch `codex/devops-local-gates` from synchronized `main` at `3db7d40` after
the approved GitHub merge of PR #3. Worktree was clean; no hardware actions.

## Outcome and boundaries

One aggregate frontend regression command, lockfile installs, a verified
Node/npm reference contract, and a reproducible optional PR/main CI mirror.
The user reserves free Actions minutes for another repository: store the
workflow as `.yml.disabled`, with an activation note, rather than an invalid
comment-only active workflow. No hosted run is claimed. Local harness remains
authoritative. No new hardware, native-window, coverage, release, hook,
Dependabot, repository protection or platform-runtime automation.

## Acceptance checks

- Aggregate executes every existing focused frontend regression script, keeps
  those commands, propagates failures, and detects newly omitted test scripts.
- Frontend path filtering includes additions/deletions/renames and tooling
  changes, skips unrelated core/docs changes, and fails rather than silently
  accepting an unavailable diff.
- Dormant workflow has PR/main triggers, read-only permissions, canceled
  superseded runs, immutable action SHAs, lockfile/toolchain-aware caches and
  exactly the local Rust/frontend gates. No hardware/native actions.
- Official Node 24 LTS distribution is checksum verified and used for
  `npm ci`, build and the entire frontend suite before recording exact versions.
- Final `cargo xtask check`, workflow actionlint, docs and diff checks pass.

## Evidence / non-claims

Local tests prove script coverage, failure propagation and filter behavior;
actionlint proves static workflow validity, not hosted execution. Local build
and browserless regressions do not prove native desktop windows, Windows/Linux
runtime, representative performance/load, firmware or physical hardware.

## Completed evidence — 2026-10-10

- [x] Aggregate retains all existing focused scripts and runs all 13 groups,
  including the new tooling contract. A temporary harmless recipe proves that
  a first-command failure exits 7 without executing the next command.
- [x] Filter tests cover changed/deleted paths, rename-source handling,
  unrelated paths, empty lists, initial pushes, invalid SHAs and missing diff.
- [x] Actions stays dormant as `.yml.disabled`; no active workflow was created.
  SHA references verified against the official GitHub action repositories:
  checkout v7.0.1, setup-node v7.1.0, cache v6.1.0. No hosted run.
- [x] Downloaded official Node 24.21.0 macOS ARM64 distribution to a temporary
  directory; its SHA-256 matched official SHASUMS256.txt. Bundled npm is
  11.19.0. No installed/global runtime was replaced.
- [x] On that runtime: `npm ci`, `npm run build` and `npm run test:frontend`
  passed. After the final tooling-test edit, `npm run test:tooling` passed.
  Lockfile changes are root engine metadata only; resolved dependencies and
  integrity hashes are unchanged. Reference pin and engine warnings are not
  a promise that all future Node/npm patches have been tested.
- [x] `cargo xtask check` passed against base `3db7d40` with this slice.
- [x] Official actionlint 1.7.12 binary checksum verified; explicit
  `actionlint .github/workflows/pr-ci.yml.disabled` passed. This includes
  workflow expressions/job structure, not a GitHub execution test.
- [x] Targeted read-only review of dormant execution, permissions, path skips,
  aggregate omissions/failures and local command parity: PASS, no P1/P2.
- [x] Documentation/diff validation passed; exact tested code commit is
  recorded in the PR receipt. Later evidence-only documentation does not
  require repeating unchanged code checks.

`npm ci` also reported a high-severity advisory for the existing locked
`source-map-js` 1.2.1: [GHSA-68fv-2mgg-jv7q](https://github.com/advisories/GHSA-68fv-2mgg-jv7q).
Read-only `npm audit --json` confirms it; no audit fix or dependency update was
performed. Reachable impact is unassessed and the narrow repair is backlog F6d.
npm also warns about install-script approvals for esbuild/fsevents; build and
tests passed without changing that policy. Reproducibility is not security proof.

Next safe action: publish this bounded outcome and request its separate PR
merge approval. After integration return to native recording/live ESP intake;
security-advisory repair is a separate candidate slice. Native/platform/load,
firmware and hardware acceptance remain unproved. Focused resume command:
`npm --prefix apps/cansim-desktop run test:tooling`.

# ADR-0023: One host CI baseline

- Status: Accepted, configured, and verified at the recorded hosted revision
- Date: 2026-09-12
- Scope: Stage 4 execution of existing checks and the combined sample

## Supported compiler amendment — 2026-12-10

[ADR-0059](0059-supported-rust-floor.md) declares Rust 1.98 as the conservative
supported floor. The existing stable Windows job retains its name and complete
baseline. A separate Rust 1.98.0 Windows job checks all targets/features, workspace
tests and warnings-denied rustdoc with locked dependency resolution. Both jobs
must pass independently; formatting and Clippy remain current stable policy.
This supplements the original single-job decision without changing its dated
evidence or pinning the repository's default toolchain. Actual hosted results
remain in the [CI baseline](../verification/CI_BASELINE.md).

## Development branch amendment — 2026-10-31

The user directed continued development on `main` instead of `codex/nightly`.
The workflow now triggers on pushes to `main`; pull-request/manual triggers,
permissions, actions and all command bodies remain unchanged. Verified ordinary
fast-forward source publication now targets `origin/main`. This supersedes the
branch-specific publication/trigger clauses below; their original dates and
exact-revision evidence remain historical. Tags, releases, crate publication,
deployment and the other consequential gates remain separate.

## Source publication amendment — 2026-09-12

After the initial local checkpoint, the user approved publication without
human review. [AGENTS.md](../../AGENTS.md) now permits verified ordinary
fast-forward pushes of `codex/nightly` to the existing origin, including the
accumulated work. Source/diff review remains autonomous; no human code review
is implied. This supersedes this ADR's historical push-permission hold below.
Hosted results still require exact-revision evidence. Source publication does
not complete the separate v0.1 release or scope-expansion gates.

The first hosted push run subsequently passed all 20 steps at
`abb1293790136128d5f27d8c48c1e3d98a355540`, including 115 workspace tests.
The [CI baseline](../verification/CI_BASELINE.md) records its URL, runner image,
toolchain, and scope. The original local-only observations below are historical.

## Context

ADR-0022 completes the controlled host sample. Its 115-test local baseline
does not fulfill the separate requirement to pass checks in CI. The repository
has a GitHub origin and its live default branch is `codex/nightly`. No push is
authorized. A locally reviewed workflow is a useful stopping point before
external activation, without claiming a hosted result.

## Decision

Use one [GitHub Actions workflow](../../.github/workflows/ci.yml) on the named
`windows-2025` hosted image, with PowerShell and stable Rust. This matches the
OS/toolchain family of the existing local evidence. Install rustfmt and Clippy
explicitly with rustup, select stable through `RUSTUP_TOOLCHAIN`, and log the
checkout SHA and actual compiler, Cargo, rustfmt, and Clippy versions.

Run formatting, all-target/all-feature checking and linting, workspace tests,
the two focused shared-source host targets, warnings-denied rustdoc, and the
sample binary. Add `--locked` to commands that resolve the dependency graph so
unexpected lockfile changes fail. Keep the existing local command baseline
valid. The focused targets intentionally duplicate tests within the workspace
suite so the mission boundary has explicit named job steps.

Run on pushes to `codex/nightly`, ordinary pull requests with default activity
types, and manual dispatch. Keep checkout's default event revision: a PR tests
GitHub's merge result, not an overridden contributor head. Record that exact
SHA when assessing results. There are no path filters that silently skip docs
or configuration changes. Manual dispatch requires the workflow on the default
branch; PR conflicts, fork approvals, and repository settings can prevent runs.

Set `contents: read`, pin checkout v7.0.1 to upstream commit
`3d3c42e5aac5ba805825da76410c181273ba90b1`, and disable persisted checkout
credentials. Use no secrets, self-hosted runners, caches, artifact uploads,
publication, dispatch to privileged workflows, or write permission. Pinning
fixes this action revision; it does not audit or eliminate upstream trust.

Each `run` step contains one native command. GitHub's built-in `pwsh` wrapper
propagates command failure; later checks cannot hide a failed earlier command.
A 20-minute job timeout bounds a hung check at the CI layer. It is unrelated
to application deadline or hang containment. No failure is allowed to pass
through `continue-on-error`.

Retain `git diff --check` for working-tree changes, and check committed tip
whitespace with `git show --format= --check --diff-merges=first-parent HEAD`.
Fetch depth two provides the first parent. On a PR this inspects the merge
result against its first parent; on a push it covers the final commit, not
every intermediate commit in a multiple-commit push. It handles root commits.
Do not interpret a clean working-tree diff as committed-content evidence.

## Alternatives considered

- **Linux or a multi-OS matrix:** useful later host portability evidence, but
  adds an environment before the existing Windows baseline is hosted. Start
  with one job; no cross-platform support claim is made.
- **Pinned compiler and fully frozen environment:** could support a separately
  justified reproducibility policy. The current policy uses stable and logs
  evidence versions. Keep that policy; a named runner image still changes.
- **Preinstalled toolchain only:** simpler, but leaves component/channel
  selection implicit. Use the runner's rustup to request stable explicitly.
- **Additional setup/cache actions or shared orchestration scripts:** no
  demonstrated need in this small dependency-free workspace. Direct commands
  make baseline coverage and failure propagation reviewable.
- **Privileged PR trigger or head override:** unnecessary for verification.
  Keep ordinary `pull_request` and the tested merge result.
- **Wait for publication permission before preparing CI:** delays a reversible
  reviewable configuration. Complete local work while retaining the push gate.

## Evidence and provenance

The [CI verification record](../verification/CI_BASELINE.md) separates local
checks from hosted acceptance. The [source register](../research/SOURCES.md)
records GitHub workflow/event/runner documentation, checkout provenance,
rustup/Cargo behavior, Git diff behavior, and the temporary actionlint validator.
No upstream NASA source or runtime implementation is reused.

## Risks and revisit conditions

Stable Rust and the hosted image float; logs identify what actually ran, not a
reproducible compiler/image pin or an MSRV. A changed toolchain needs the
existing whole-tree source-policy re-audit. Static validation and local command
replay cannot prove hosted checkout, bootstrap, permissions, or runner behavior.

Keep the CI release gate open until a successful exact-revision hosted run is
recorded. Human source/document review, conditional ADR probes, dependency and
scope review, and v0.1 architecture review remain separate. Revisit for an
observed hosted failure, a default-branch change, a concrete additional host,
required check policy, dependency growth, or evidence that version drift is
obstructing review. No push authorization or release decision is changed.

## Default-branch revisit — 2026-10-10

A fresh repository query reports `main` as the default branch. Refreshed
`origin/main` and the live branch both point to
`81ca906e97c28db53ca601d34c1b2d1b2e7926fb`. Its workflow matches the local
blob `02e06e700d95349792636bc94dc4221049766e32`, including `workflow_dispatch`.
The Context above records the initial 2026-09-12 observation. Codex review
retains the codex/nightly push filter and ordinary PR trigger; no workflow or
repository setting change is needed. This verifies the manual-dispatch file
presence prerequisite only; no manual dispatch was executed. Each later source
push still needs its own exact-revision hosted evidence.

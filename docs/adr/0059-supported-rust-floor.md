# ADR-0059: Explicit supported Rust floor

- Status: Accepted; actual verification recorded separately
- Date: 2026-12-10
- Scope: RFF-LIB-REQ-032 revision 1; experimental Windows host support

## Context

Cargo declares edition 2024 but no rust-version. The entry guide explicitly
declines a minimum supported Rust version. A downstream developer cannot tell
whether a retained compiler is supported before building. Local full checks
have used Rust 1.98.0, while current hosted stable is recorded separately.
An edition's introduction does not establish this package's compiler needs.

## Decision

Declare rust-version = "1.98". Choose the existing verified compiler as the
conservative supported floor; do not claim to have discovered the earliest
compiler capable of compiling this source. Recommend current stable.

Keep the existing stable Windows job, including its name and complete command
baseline. Add an independent 1.98.0 Windows job with the same event checkout,
read-only permissions, pinned checkout and finite timeout. Record its exact
checkout/compiler/Cargo; run locked all-target/all-feature check, workspace
tests and warnings-denied rustdoc. Formatting and Clippy remain the current
stable development policy. Both jobs must pass; neither cancels the other.

The floor is not a repository toolchain pin or an API freeze. Future increases
need a concrete compiler/dependency/maintenance reason, an explicit support
change in the manifest and entry guide, a matching CI change and new evidence
on the replacement floor and stable. No rolling N-minus policy, fixed support
duration or backport branch is promised for this unpublished package.

## Alternatives considered

- Latest-stable-only: simple, but leaves downstream setup dependent on a moving
  compiler and discards usable existing floor evidence.
- Probe from edition 2024's first compiler: no consumer needs that older floor;
  syntax/API compatibility needs actual experiments, not an edition inference.
- Full two-compiler matrix: viable, but requiring two formatters and Clippy
  versions adds style/lint coupling unrelated to supported functionality.
- Pin the repository default compiler: suppresses ongoing stable coverage and
  changes developer tool selection unnecessarily. No toolchain file is added.

## Evidence and consequences

SRC-CARGO-RUST-SUPPORT records official Cargo support/diagnostic guidance,
rustup selection and GitHub jobs guidance. Adopt explicit support metadata and
automated floor tests; tailor compiler selection to existing evidence.
No upstream code, library API, dependency or runtime behavior is introduced.
The [focused review](../verification/RUST_SUPPORT_REVIEW.md) records actual
local, independent-consumer and hosted results plus review provenance.
This supplements [ADR-0023](0023-host-ci-baseline.md)'s original single-job
policy; its historical observations remain unchanged.

## Risks and revisit conditions

Cargo's rust-version diagnostic can be bypassed and does not prove compilation.
Only the floor and observed stable are exercised; intermediate releases and
other hosts are not individually verified. Stable and hosted images still
float. Old compiler checks supply no vendor bug-fix/security support guarantee.
The Python quality tool retains separate pins and stays outside hosted CI.
Revisit for a compiler regression, justified dependency/toolchain need or
consumer support request. No release, stability or qualification is implied.

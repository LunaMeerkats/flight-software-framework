# Command-driven configuration handoff review

Date: 2026-12-01. Reviewers: root Codex and independent Codex agents.
Scope: RFF-LIB-REQ-026 revision 1 and ADR-0051.

## Input and selection

Clean main 5bbb2c40271582d256f1101cf7ccd0d1f75efd9f matches refreshed
tracking and live origin/main. Locked local format/check/Clippy, 355 workspace
tests, warnings-denied rustdoc and whitespace pass before implementation.
Exact [input run 46378152685](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46378152685),
job 141710514892, passes all 20 steps at that logged checkout, 355 workspace
tests and separate 14 adapter/five sample tests. Its 222 combined-sample stdout
lines match the previous run. Connector and raw step tuples agree.

ADR-0051 compares mutable callback activation, host-only input, an additional
subscriber stage and a generic request queue. Existing repository ownership,
configuration and lifecycle contracts suffice for the selected public-only
handoff; no external behavioral uncertainty requires new external research.
The source register records the adoption and no upstream source code is reused.

## Implementation boundary

The example owns one non-Copy application request and one exact typed host
result. Controller dispatch gates on either occupied slot. Host activation
checks result capacity and Running requester state before taking the request;
the shared application borrow ends before exclusive replacement. Semantic
rejection is an activation result rather than terminal callback failure.
Stop/failure retain pending application effects; lifecycle deferral takes nothing.
Historical consumers, library APIs, dependencies, lint policy and CI remain
unchanged. All required local and independent checks pass on the final source.

## Local commands and results

All commands below complete successfully on the final source:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --example configuration_commands
cargo run --locked --example configuration_commands
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
git diff --check
```

RUSTDOCFLAGS is `-D warnings` for rustdoc. Ten focused tests, 365 workspace
tests and the deterministic 16-line example run pass. The author also runs
`cargo clippy --locked --example configuration_commands --tests -- -D warnings`
successfully. Local tools remain Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and
Clippy 0.1.98. No threshold, waiver, source-quality policy or workflow changes.
Draft formatting, comment widths and a stray token are corrected before the
passing checks; no input or final baseline failure is present.

The ten histories cover delayed activation and copied/current observations,
both dispatch gates preserving queued FIFO, result saturation with a separately
staged request after direct dispatch, schema/range rejection preserving Running,
rollback and fresh revisions, idle turns and repeated IDs, malformed frames
with exact selected cleanup and retained peers, stop/restart deferral, terminal
full-slot failure with retained original request and explicit disposal, owned
typed source chains after mission destruction and exact stdout. Peer checks
observe both message callbacks and ordinary work. They use public library APIs;
the private consumer is the complete independently copied source.

## Identical independent binary

The [guide recipe](../CONFIGURATION_COMMANDS.md#verify-identical-source-independently)
runs at `C:/Users/drrsm/AppData/Local/Temp/rff-configuration-commands-de90a72ddef24ee586dfb7248c43d849`. Cargo new uses
`--bin --edition 2024 --vcs none`; cargo add selects only the framework path
with `--offline`. With that absolute directory replacing `<consumer>`, these
commands all pass:

```text
cargo check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo test --manifest-path <consumer>/Cargo.toml --locked --offline
cargo run --manifest-path <consumer>/Cargo.toml --locked --offline
cargo metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

All ten identical-source tests pass. Metadata confirms one independent
edition-2024 binary workspace member, the sole framework path dependency,
two graph packages and no framework dependencies. Exact source bytes match:
29,473 bytes / 845 lines, SHA256
`3712451d116e88ec7abb24857b36e4785eae2899e4adc18fdf64adeb4142eb2e`.
Both native stdout streams match all 16 lines / 544 bytes, SHA256
`ea850addc73d0b50bab16cfd9fd83a1a8018efe38ae05b4a9a2c4bc461c75457`.

## Source and review boundary

Root and independent Codex source/test/design review find no substantive issue.
Guard ordering preserves both local slots: result capacity and Running state
are checked before any request take. The take ends the shared borrow before
exclusive replacement. The callback full-slot guard retains the original request.
Error source references point into the owned returned error after owner disposal.
The source has no new suppression and all functions pass the 60-line Clippy gate.
Complete root and independent Codex review accepts the 14-file source/document
increment and its actual local/independent evidence without remaining findings.
The whole-tree audit covers 66 Rust files / 33,831 physical / 1,682 comment-only
lines, zero width findings and three unchanged fulfilled expectations. All 148
Markdown files have 942 resolved relative paths, 103 fragments and 324 unique
exact test references. All 12 changed documents pass rendered content/structure
and manual content review. This caught three unquoted generic types that lost
text as HTML; inline code corrects them. No browser pixel QA is claimed.
The narrow final review-attestation, resource-bound and writer-limit prose
receives another document/diff review before commit.

Raw command logs, native stdout, metadata, hashes and temporary review aids are
under ignored target/review-2026-12-01. These aids do not adopt a repository
checker or CI gate. Local checks permit the first CI-enabling source push;
exact hosted acceptance is separate and recorded after publication.

## Publication and hosted acceptance

Implementation `904115831292fac02c77b96e1a10baf0aa58d14d` matches accepted
staged tree `3c3e3ad6b04260d55b8c3cfbc0065cec3c98f5a1` and reaches origin/main
by ordinary fast-forward. Exact
[push run 46531515613](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46531515613),
job 142246368210, passes all 20 steps at the logged checkout: 365 workspace
tests, separate 14 adapter/five sample tests, warnings-denied rustdoc and both
whitespace checks. All 222 combined-sample stdout lines match input. Connector
step tuples agree with raw metadata/logs; independent Codex accepts the exact
hosted evidence without findings.

Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100,
runner 2.338.2 and image 20261123.321.1 match input. Local execution remains
separately on Rust/Cargo 1.98.0. This evidence-only completion receives its
own document/diff review and exact hosted inspection, recorded in automation
memory. The user's new complexity-tooling/refactoring request follows as
separate measured work; this configuration increment adds no further behavior.

## Evidence limits

The caller-provided correlation byte can repeat. This finite local policy does
not establish session identity, authentication, duplicate suppression, remote
acknowledgement, physical delivery, durability, recovery, adoption or API
stability. Requests are application effects, not framework-owned queued copies.
A Failed requester remains deferred until explicit host disposal of its request.
Callbacks, validators and writers must return; finite slots do not bound time.

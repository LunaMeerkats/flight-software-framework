# Command-driven configuration handoff review

## One-command file input — 2026-12-14

Scope: RFF-LIB-REQ-026 revision 2 / [ADR-0062](../adr/0062-configuration-command-file.md).
Reviewers: root Codex and independent Codex agents. Historical revision-1
evidence below retains its original scope.

### Selection and input baseline

Clean main dbbdee0d269d78a1dd4f45c623544c397e83dd55 matches refreshed
origin/main. Its exact [run 48978171861](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/48978171861)
passes stable job 150644401644/all 20 steps and floor job 150644401917/all 11
steps. Both complete 428 workspace tests; stable also completes separate 14
adapter/five sample tests. Full connector logs confirm three exact standalone
checkout records per job, successful warnings-denied rustdoc and no error lines.
Both runners are 2.338.2/image 20261207.335.1. Stable Rust/Cargo 1.100.1,
rustfmt 1.11.0 and Clippy 0.1.100 remain separate from floor/local Rust 1.98.0.

The input locked local baseline passes 428 tests, warnings-denied Clippy and
rustdoc, eighteen tool tests and pinned quality before source edits. The fixed
command example accepts no real input; the direct file loader bypasses command
ownership/results. Compare direct replacement, prefix-only reading, unbounded
loading and a generic service. Select one local four-byte scratch reader and
one driver through the existing public API. Requirement revision and ADR precede
implementation. Official Read/Write documentation and existing contracts are
recorded in [the source register](../research/SOURCES.md#src-rff-configuration-command-file--actual-staged-configuration-input).

### Local implementation and checks

Only examples/configuration_commands.rs changes handwritten Rust. All original
functions except main, including ten tests and the fixed demonstration, remain
unchanged. The driver performs separate read, enqueue, dispatch, activation,
result presentation, peer observation, stop and flush calls. Semantic rejection
is a normal typed result. Input errors precede admission; writer errors retain
earlier activation and consume the result without guaranteeing teardown.

These exact commands complete successfully on final source:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
cargo test --locked --example configuration_commands
cargo clippy --locked --example configuration_commands -- -D warnings
cargo run --locked --example configuration_commands
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --output target/review-2026-12-14/quality-before --check
python tools/code_quality.py --history-ref dbbdee0d269d78a1dd4f45c623544c397e83dd55 --output target/review-2026-12-14/quality-after --check
git diff --check
```

RUSTDOCFLAGS is `-D warnings`. Input/final workspace counts are 428/439;
all 21 focused tests and eighteen tool tests pass. Eleven new histories cover
short reads/EOF, all framing lengths, bounded overflow, original read sources,
Interrupted/WouldBlock after complete prefixes, impossible counts, semantic
rejection, exact driver output and write/flush ordering. Traceability names the
actual tests. No library API, dependency, tool, workflow, lint or waiver changes.

### Identical independent binary and actual files

The [guide recipe](../CONFIGURATION_COMMANDS.md#verify-identical-source-independently)
runs with named Rust 1.98.0 at
`C:/Users/drrsm/AppData/Local/Temp/rff-configuration-command-file-cuwl46jy/consumer`.
Cargo new uses `--bin --edition 2024 --vcs none`; cargo add selects the sole
framework path dependency with `--offline`. With that absolute directory
replacing `<consumer>`, all commands pass:

```text
cargo +1.98.0 check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo +1.98.0 clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo +1.98.0 test --manifest-path <consumer>/Cargo.toml --locked --offline
cargo +1.98.0 run --manifest-path <consumer>/Cargo.toml --locked --offline
cargo +1.98.0 metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

All 21 identical-source tests pass. Metadata confirms one independent
edition-2024 binary workspace member, two graph packages, the sole framework
path dependency, no framework dependencies and floor 1.98. Exact source is
50,105 bytes/1,422 lines, SHA256
`a80c243464828d51d3ef5676807e14f4d2e364b287c6e5e2935870f856239a11`.
Both default stdout streams match the previous 16 lines/544 bytes, SHA256
`ea850addc73d0b50bab16cfd9fd83a1a8018efe38ae05b4a9a2c4bc461c75457`.

Ten paired native-binary cases have equal exits, stdout and stderr: accepted
`[7,1,75]`, schema rejection `[8,2,75]`, range rejection `[9,1,101]`, empty,
one/two-byte truncation, four-byte overflow, two concatenated commands, missing
file and extra arguments. The three complete commands exit zero, present the
expected local result/snapshot and stop both applications. Seven input/argument
failures exit one with zero stdout. Raw exact command arrays, files, native
stdout/stderr, metadata and hashes are in ignored target/review-2026-12-14.

### Source form, review and completion

Pinned reports use the same tool versions, four tool hashes, input history
anchor and window: 73 Rust files, 1,698/1,721 named functions, 279 closures,
maximum cognitive estimate 15 and no expression candidates or gate violations.
Only configuration_commands changes a source hash; all 72 other source hashes,
function and hotspot rows are identical. Original named-function measurements
remain unchanged except main. The new reader has 29 NLOC, 174 tokens, CCN 6,
cognitive estimate 10 and nesting 3; its guard order and positive-progress
invariant support at most four conforming reads. The driver has 26 NLOC,
209 tokens, CCN 13 and cognitive estimate 2. Its CCN advisory includes linear
fallible operations, not thirteen independent policy branches. Three cohesive
histories add token advisories of 386/363/355; their chronological assertions and
data table remain clearer together. Final advisory totals are 213 token,
24 CCN, nine NLOC, four parameter and nine nesting signals. They supplement
source review and the existing warnings-denied Clippy line policy.

Root and independent Codex review the complete Rust diff, reader bounds,
source/error ownership, normal stop/flush, earlier effects on error and all
original tests; no actionable issue is found. Source widths, relative links,
rendered documents and final document/diff acceptance complete before publication.
Exact published revision and hosted job outcomes will be recorded in automation
memory and the end-of-run report. Local checks permit the initial source push;
they do not establish hosted acceptance. The source hash above identifies this
consumer independently of later evidence prose. Temporary review aids do not
establish an adopted checker or pixel-level visual QA.

This policy adds no authentication, duplicate suppression, persistent result,
multi-command transport, atomic file snapshot or error recovery. Output may
accept a prefix before failure; result taking precedes presentation. Direct
read errors have no retry; formatted writes retain standard-library behavior.
Normal completion stops and flushes, while other errors provide no guaranteed
teardown. Logical bounds and passing host tests prove no deadline, physical
delivery, durable activation, adoption, API stability or qualification.

## Original command handoff — 2026-12-01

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

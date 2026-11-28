# Bounded host configuration input review

Date: **2026-11-29**
Reviewer: **Codex**, under ADR-0024/0025. An independent Codex agent reviews
the complete source/document/diff and exact evidence separately.

## Objective and input evidence

RFF-LIB-REQ-024 revision 1 / ADR-0049 close the literal-only configuration
recipe gap using existing public APIs. The selected consumer reads one finite
source, validates it before activation and separately observes later work.
No library API, dependency, lint or workflow change is introduced.

Clean input main e656c7896817ef31c41a74a787995ba212ebbc53 matches refreshed
and live origin/main. Input local locked format/check/Clippy/test/rustdoc and
git diff --check pass, with 339 workspace tests. Local tools remain
Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and Clippy 0.1.98.
Exact [input run 46005732663](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46005732663),
job 140528282803, passes all 20 steps, 339 workspace tests and separate
14 adapter/five sample tests. Raw logs identify the exact checkout; all 222
combined-sample lines are retained for comparison. Connector job steps agree.
Hosted tools are Rust/Cargo 1.100.0, rustfmt 1.11.0-stable, Clippy 0.1.100,
runner 2.338.2 and Windows image 20261123.321.1.

## Local verification

Every command below completes successfully:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --example configuration_input
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
cargo run --locked --example configuration_input
git diff --check
```

RUSTDOCFLAGS is `-D warnings`. All 347 workspace tests pass, including eight
new example histories. The author also runs cargo fmt --all and
`cargo clippy --locked --example configuration_input --tests -- -D warnings`.
The first I/O fixture incorrectly boxed `Box<ReaderFailure>`; an explicit
`Box<dyn Error + Send + Sync>` coercion fixes the fixture before the final
passing runs. No production behavior or lint policy is weakened.

Tests verify nonempty-buffer short reads and EOF before replacement; separate
later work visibility; empty/truncated/version/range/extra rejection; original
non-Copy I/O source identity after zero/one/two prefix bytes; Interrupted and
WouldBlock without retry; an endless reader rejected after its third byte;
and overreported counts up to usize::MAX before arithmetic/indexing. Each
rejection history checks active revision/content, retained rollback,
consume-once history and fresh revision allocation. Validation source chains,
error precedence and inclusive percent endpoints also pass. The exact
seven-line default transcript records acceptance, rejection, rollback and stop.

## Independent consumer and actual files

Executed the [guide recipe](../CONFIGURATION_INPUT.md#verify-identical-source-independently)
at `C:/Users/drrsm/AppData/Local/Temp/rff-configuration-input-3387d4609c814c79b808833a9458fb29`.
After cargo new/add, these commands pass with that absolute directory
substituted for `<consumer>`:

```text
cargo check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo test --manifest-path <consumer>/Cargo.toml --locked --offline
cargo run --manifest-path <consumer>/Cargo.toml --locked --offline
cargo metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

All eight independent tests pass. Metadata confirms one independent edition-2024
binary workspace member, the sole framework path dependency, two graph packages
and no framework dependencies. Source bytes match exactly: 19,213 bytes /
574 lines, SHA256
`0f0faf25f102016d460d0be68537d0657f3118656deec88545de3c28b7c4f9eb`.
Both default stdout streams match all seven lines.

Four actual binary files are tested with root
`cargo run --locked --example configuration_input -- <file>` and independent
`cargo run --manifest-path <consumer>/Cargo.toml --locked --offline -- <file>`.
Input [1,75] succeeds with revision 2 / percent 75 and Stopped; [1,101], [1]
and [1,75,0,99] return nonzero for range, truncation and overflow. Each pair
has identical stdout. Expected file rejection is a passing check, not a
successful load. File mode propagates errors and only explicitly stops after
successful load/work/output; it adds no cleanup-on-error policy.

## Source and review boundary

Root source review finds the three-byte candidate invariant, guarded counts,
original owned errors and separate callback activation coherent. The implementation
audit covers 64 Rust files / 32,191 physical lines / 1,643 comment-only lines,
zero width findings and three unchanged fulfilled expectations. Across 142
Markdown files, all 900 relative paths, 102 fragments and 307 unique exact test
references resolve. All 12 changed documents pass rendered content/structure
inspection; manual review checks the guide, ADR, requirement and evidence.
This does not claim browser pixel QA. Root and independent Codex accept the
complete 14-file source/document/diff review and actual local/independent/file
evidence without findings. No previous consumer source, library code, lockfile,
lint policy or workflow changes.

Raw commands, hashes, metadata, file results and temporary review aids are under
ignored target/review-2026-11-29. These aids do not adopt a new repository
checker or CI gate. Local checks permit the initial CI-enabling push; hosted
acceptance requires the exact published revision's completed result.

## Publication and hosted toolchain re-audit

Implementation `b76e50a4e39113d756ac229968e7d8cbf4f91be6` matches accepted
staged tree `71c7f185ba3e14da1089e7b51a6fdb4b1c34366b` and reaches origin/main
by ordinary fast-forward. Independent Codex also accepts the committed
review-attestation/next-task wording without findings. Exact
[push run 46148646179](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46148646179),
job 140990126697, passes all 20 steps at the logged checkout. Raw metadata and
logs confirm 347 workspace tests, separate 14 adapter/five sample tests,
warnings-denied rustdoc and both whitespace checks. All 222 combined-sample
stdout lines match input. Connector job steps agree. The CLI locates push
runs because the connector's commit lookup filters to pull-request runs.

Hosted Rust/Cargo advance from 1.100.0 to 1.100.1. The compiler is
`20ddd0171 2026-11-25`; Cargo is `3acc79c0c 2026-11-05`; rustfmt 1.11.0-stable
and Clippy 0.1.100 use `20ddd01716 2026-11-25`. Runner 2.338.2 and image
`20261123.321.1` match input. Local execution remains separately on 1.98.0.

Root re-inspects rustfmt.toml, clippy.toml, workspace lints and CI/rustdoc
configuration and repeats whole-tree source-form review. Stable width 100,
comment-only width 80, denied 60-line trigger and unsafe prohibition remain
appropriate. All three existing item expectations are unchanged and fulfilled
under the new hosted warnings-denied Clippy pass. No source/configuration,
waiver or workflow adjustment is needed. Independent review checks the exact
hosted evidence and upgrade re-audit. This evidence-only completion receives
its own diff/rendered-document review and exact hosted inspection; final
results remain in automation memory. Stop after this increment.

## Evidence limits

One finite-source host recipe does not establish multi-record framing,
nonblocking operation, an atomic filesystem snapshot, authenticity, durable
activation, recovery, general adoption, stable API or operational suitability.
Readers, validators, callbacks and writers must return. Reopening/resetting
input after a failed read is a host responsibility. Fixed input storage is
separate from reader/error allocation and the table's retained snapshots.

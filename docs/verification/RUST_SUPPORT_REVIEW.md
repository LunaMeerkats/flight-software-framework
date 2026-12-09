# Supported Rust floor review

Date: 2026-12-10 Australia/Sydney. Reviewers: root Codex and a separate Codex
source/evidence reviewer, with actual acceptance recorded below.

## Objective and decision

RFF-LIB-REQ-032 revision 1 / [ADR-0059](../adr/0059-supported-rust-floor.md)
closes the missing downstream compiler prerequisite. Input main
`d6999d1a0891664c5bf844a55b276513befd7e88` is clean and matches refreshed
origin/main. Its exact stable run 48160752754 / job 147812281596 passes all
20 steps; connector logs contain the same checkout and Rust/Cargo 1.100.1.

Cargo now declares Rust 1.98. It is a deliberately conservative supported floor,
not a discovered earliest viable compiler. Official Cargo/rustup/GitHub sources
in SRC-CARGO-RUST-SUPPORT inform support metadata, tool selection and jobs.
Existing consumers establish no need for new cancellation, restart-event or
runner APIs. Compare latest-stable-only, probing older compilers, a full
matrix and a default toolchain pin; select a separate functional floor job.
The stable job's name, commands, trigger, checkout and permissions are unchanged.

## Local verification

All commands below completed successfully on Windows. Initial default stable
and the explicitly installed named 1.98.0 contain rustc 1.98.0
`88d9e12ae178fab0fb5cc050a94da85685d449ea`, Cargo 1.98.0, rustfmt 1.9.0-stable
and Clippy 0.1.98. No existing toolchain/default is upgraded or overridden.

Input baseline:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --output target/code-quality --check
git diff --check
```

Rustdoc uses `RUSTDOCFLAGS=-D warnings`. Cargo passes 418 tests, including nine
rustdoc tests; Python passes eighteen tests. After changing the manifest,
install the named floor and execute the same six Cargo/whitespace commands
with `RUSTUP_TOOLCHAIN=1.98.0` and warnings-denied rustdoc. All pass, again with
418 tests. The following focused commands and metadata check also pass:

```text
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy --no-self-update
cargo test --locked --example quickstart
cargo run --locked --example quickstart
cargo +1.98.0 metadata --locked --format-version 1 --no-deps
actionlint -color .github/workflows/ci.yml
```

Metadata reports edition 2024, rust_version 1.98, one package and no dependencies.
The reviewed actionlint binary is version 1.7.12, SHA256
`54ca21be3de4c7cfa26914aa8b61bd76bf573ef3caac5f80d110558cdf241718`.
One native command per PowerShell step preserves the existing built-in failure
propagation wrapper; the new job has no needs dependency, continue-on-error,
secrets, publication, new action or shared mutable workspace with stable.
Explicit job environment selects installed 1.98.0; its installation failure
cannot be hidden by a later command in that step. Timeout remains twenty minutes.

## Independent public consumer

Actual package: `C:/Users/drrsm/AppData/Local/Temp/rff-rust-support-i7j1mv6r/consumer`.
It has one edition-2024 binary workspace member, its own lockfile and sole
framework path dependency; metadata has two graph packages, library rust_version
1.98 and zero library dependencies. The guide recipe and these commands pass
on named 1.98.0 (with the actual manifest path substituted for `$manifest`):

```powershell
cargo +1.98.0 new --bin --edition 2024 --vcs none $consumer
cargo +1.98.0 add --manifest-path $manifest rust-flight-framework --path $framework --offline
Copy-Item -LiteralPath "$framework/examples/quickstart.rs" -Destination "$consumer/src/main.rs"
cargo +1.98.0 check --locked --offline --all-targets --all-features --manifest-path $manifest
cargo +1.98.0 clippy --locked --offline --all-targets --all-features --manifest-path $manifest -- -D warnings
cargo +1.98.0 test --locked --offline --all-features --manifest-path $manifest
cargo +1.98.0 run --locked --offline --manifest-path $manifest
cargo +1.98.0 metadata --locked --offline --format-version 1 --manifest-path $manifest
```

The source copy is byte-identical: 12,098 bytes, SHA256
`df308ccbfadf4458624df8ce88528b5abbfd7d7d8c252a2152d411480d74825a`.
All four repository and four independent tests pass. Actual executable stdout
matches all seven guide lines, SHA256
`b7ed24538cb08493e26aaf9ad196adf0beec8702d53b29bb4ec9b0ed5d388f3d`.
The temporary harness initially passed an existing mkdtemp directory to cargo
new, which correctly rejected it; an unused child path fixes the harness.
No product/source change was needed. Raw commands/results are retained in
`target/review-2026-12-10/independent-summary.json` and adjacent logs.

## Source and document review

All 71 Rust fingerprints match the input quality report. No handwritten Rust,
Python tool, dependency lockfile, formatting/lint configuration or waiver changes.
Input pinned report covers 1,644 named functions and 278 closures, maximum
cognitive estimate 15, zero expression candidates. Inspect functions/hotspots/
metadata, retaining advisory review: 200 token, 23 CCN, nine NLOC, four parameter
and nine nesting signals. Highest hotspots remain command_session (90),
messaging_runtime (40) and host_progress (35). These are local review signals;
no unchanged suite/report is repeated for later prose-only edits.

Whole-tree review passes 71 Rust files, 37,274 physical lines and
1,884 comment-only lines with zero width findings/three unchanged expectations.
All 1,215 relative paths, 118 fragments and 373 exact test references
resolve. Fifteen changed Markdown documents render with matching text,
headings, links, code and tables; no malformed nesting/replacement characters.
This is content/structure review, not pixel-level visual QA. Root reviews the
complete diff and unchanged stable job. Independent Codex source/evidence review
finds no implementation issue; the final staged tree receives separate acceptance.

## Publication and limitations

Not yet committed/pushed. Both exact-revision jobs must be inspected after
publication; local floor checks do not establish hosted stable or floor success.

Only Windows floor and observed stable are tested. Intermediate releases are
not individually verified; old Rust vendor support, API stability, earliest
viable compiler, reproducible builds and qualification are not established.
Support-floor increases require a concrete need and coordinated metadata,
guidance, CI and verification changes. Python quality tooling remains local.

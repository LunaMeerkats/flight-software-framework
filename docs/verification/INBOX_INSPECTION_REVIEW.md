# Shared inbox head review

## Relay backpressure — 2026-12-18

Codex reviewed RFF-LIB-REQ-036 revision 2 under
[ADR-0065](../adr/0065-relay-backpressure.md). Clean main
`1588c9ffd2f009c6f84b5138f6a0f143b9378204` matched the live origin.
[Input run 49805666063](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/49805666063)
passed both Windows jobs with the same 455 test names as the local input.
The requirement, decision and plan preceded the implementation.

### Reproduction and decision

Before editing Rust, Codex appended a temporary test to an exact copy of
the input consumer. Fill the recorder with two samples or stop it, queue
one relay input and call the original `dispatch_if_ready` on the relay.
After `cargo build --locked --lib`, the probe ran in the ignored directory
`<dir>` = `target/review-2026-12-18`.

```text
rustc --edition=2024 --test -Dwarnings --extern rust_flight_framework=target/debug/librust_flight_framework.rlib --out-dir <dir> <dir>/original.rs
<dir>/original.exe --exact observe_rejected_forward --nocapture
```

Both cases returned the relay's application error with the expected
`InboxFull` or `Unavailable`. The relay was Failed and empty with zero
queued discards because the callback had already consumed the input.
The [five new tests](TRACEABILITY.md#stage-5-relay-backpressure--2026-12-18)
include this direct dispatch control. The serial host now checks the
destination stored in the relay only when the relay has input. The
existing single slot retains the complete sample. One free recorder slot
suffices regardless of its output occupancy. Failed is terminal, so the
host receives the failed ID and can account for abandonment separately.

### Local and independent checks

The [local commands](#local-commands) below apply again, replacing
`2026-12-17` in the two report paths with `2026-12-18`. HEAD for both
reports was the input above. Codex also ran `cargo fmt --all` before
the focused checks. Tool versions were unchanged. With RUSTDOCFLAGS set
to `-D warnings`, 460 workspace tests passed including all 455 input names,
11 focused tests and 12 doctests. Both [borrow probes](#borrow-checks)
again produced only E0502 at the conflicting calls. The two corrected
variants compiled. Format, check, Clippy, rustdoc and whitespace passed.

The initial sandbox Python run had one error in
`test_shallow_clone_labels_history_as_limited` when the temporary Git
clone exited 128. The unchanged suite passed all 18 tests outside the
sandbox at input and after editing. Initial focused test and Clippy runs
passed with incremental cache hard-link warnings. Setting
`CARGO_INCREMENTAL=0` for their repeat, the final Cargo baseline and the
independent package yielded warning-free checks. No lint was suppressed.

The [same independent commands](#independent-consumer) used the temporary
package `$env:TEMP/rff-inbox-inspection-fdd8ondb/consumer`. The absolute
path and metadata are recorded locally in `<dir>/consumer-summary.json`.
All commands passed on the named 1.98.0 toolchain. The 11 integration
test names matched, plus one generated smoke test. Metadata confirmed
one independent edition-2024 library member, a sole path dependency on
this checkout, two packages and no framework dependencies. Both source
copies matched at 22,116 bytes and 618 lines with SHA256
`7a20fa2604f8b655a5e20e4c5a0a6bf424c67a30681dea9d6a6d7664a4aba198`.

### Source and evidence limits

Both quality reports used the same 90-day history and four tool hashes.
All 74 other Rust sources matched after LF normalization, as did their
2,039 function and closure metrics and hotspot rows apart from byte hashes.
The six original tests and callback bodies are unchanged. The final report
covers 75 files, 1,785 functions and 280 closures, with no expression
candidates or gate failures. The maximum Lizard cognitive estimate stays
at 15. The consumer's estimate and attention score rose from five to ten.
The dispatch function now has two explicit role branches under the shared
head check, with maximum control nesting three. The separate recorder
state and capacity check scores one. Three new token prompts (454, 395,
325) keep the saturation, restart and failure histories in order. Clippy's
60-line rule passes without a waiver. All 40,400 Rust lines including
2,024 comment-only lines met the width policy. Three expectations remain.

Codex inspected rendered text, tables, links, headings and code in all
11 changed documents. Across 188 Markdown files, 1,356 relative paths,
143 fragments and 412 exact test references resolved. This is structural
and content review without a browser layout check.

Only this fixed serial route is covered. No reservation, implicit retry,
progress guarantee, transaction or processing acknowledgement is added.

### Relay implementation and hosted verification

Codex reviewed the complete source and documentation diff and accepted
tree `4e5c7316c55342e31a6e4c0008f77c6bf93ca266`. The staged patch and
`git diff --no-ext-diff --full-index --binary` from the input to
`2ed8c119ff8b7cd9a1def11611725dcd2ba6f62e` matched byte for byte with
SHA256 `08bab5d048525bd01cdc49a847ccd7db8aca405c4ed45605efcc6910a7cccde4`.
Committed whitespace passed `git show --format= --check --diff-merges=first-parent HEAD`.
An ordinary push fast-forwarded origin/main to the reviewed implementation.

[Run 50061397418](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50061397418)
passed both Windows jobs. Full logs confirmed that checkout, the same 460
workspace test names as the local run and warnings-denied rustdoc. Job
154332827862 passed 11 steps on Rust/Cargo 1.98.0. Stable job 154332828178
passed 20 steps on Rust/Cargo 1.100.1, rustfmt 1.11.0 and Clippy 0.1.100.
It also passed 14 adapter and five sample tests separately. The 222 sample
lines matched the input run. Both jobs used runner 2.338.2 and image
20261213.340.1. Python checks ran locally only.

This record changes documentation only. It also corrects the next-task
description in project state. The composition example's one full subscriber
produces `WhollyUndelivered`. The original review below remains specific
to revision 1.

## Original inspection — 2026-12-17

Codex reviewed RFF-LIB-REQ-036 revision 1 and
[ADR-0064](../adr/0064-shared-inbox-head.md) on 2026-12-17.

## Selection and input

Clean main f7bf4a6a167204b40927e054f73ec4aa7e741b0f matched refreshed
origin/main. [Input run 49548221343](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/49548221343)
passed both Windows jobs. Local input checks passed 446 workspace tests,
18 Python tests and pinned quality. The requirement and decision preceded
implementation. [Source notes](../research/SOURCES.md#src-rff-inbox-front--borrowing-the-oldest-queued-delivery)
cover the existing dispatch contract and Rust queue and borrowing semantics.

A controller with one pending result can gate its entire inbox. A recorder
with two independent outputs needs the payload of the actual head, including
input admitted by a callback. A second host ledger could drift on publication
or cleanup. The two new queries reuse the existing queue and expose only a
shared reference. No new runtime service or dependency is needed.

## Local commands

These commands passed with RUSTDOCFLAGS set to `-D warnings`. Local tools
were Rust/Cargo 1.98.0, rustfmt 1.9.0-stable, Clippy 0.1.98 and Python 3.14.5.
HEAD in both reports is the input revision above. The second report measures
the working source including the staged integration target.

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --test inbox_inspection
cargo clippy --locked --test inbox_inspection -- -D warnings
cargo test --locked --doc
cargo build --locked --lib
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --source-ref HEAD --history-ref HEAD --output target/review-2026-12-17/quality-input --check
python tools/code_quality.py --history-ref HEAD --output target/review-2026-12-17/quality-final --check
git diff --check
git diff --cached --check
```

All 455 workspace tests passed, including 12 doctests. Comparing test names
after removing rustdoc source line numbers retains all 446 input passes.
The additions are [six public tests](../../tests/inbox_inspection.rs), one
positive usage example and two compile-fail examples. The 18 Python tests
passed at input and on the change. Python checks remain local.

## Independent consumer

The [guide recipe](../INBOX_INSPECTION.md#verify-identical-source-independently)
was exercised in a temporary package using the following Cargo arguments.
Replace `<consumer>` with
`C:/Users/drrsm/AppData/Local/Temp/rff-inbox-inspection-xwwihfkv/consumer`
and `<framework>` with the framework checkout. Copy the test unchanged
after adding the dependency.

```text
cargo +1.98.0 new --lib --edition 2024 --vcs none <consumer>
cargo +1.98.0 add --manifest-path <consumer>/Cargo.toml rust-flight-framework --path <framework> --offline
cargo +1.98.0 check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo +1.98.0 clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo +1.98.0 test --manifest-path <consumer>/Cargo.toml --locked --offline
cargo +1.98.0 metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

Every command passed. Six integration tests and the separate generated smoke
test passed. Metadata confirmed one edition-2024 library workspace member,
the sole framework path dependency, two packages in the graph and zero
framework dependencies. The framework declares Rust 1.98. The copies matched
exactly at 14,170 bytes and 408 lines with SHA256
`da56f66ab93a1fc8ba5019157368a20f2b1dd0bbf2c737c69fe075282fbd27bd`.

## Borrow checks

Extract each accessor's compile-fail block as a standalone library, making
the function public to avoid a dead-code warning. In the positive bus copy,
take `.copied()` before dequeue and compare owned options. In the positive
runtime copy, extract the copied topic before dispatch and return it later.
For each `<owner>` in bus and runtime and `<variant>` in negative and positive,
run with `<dir>` set to the ignored target/review-2026-12-17 directory.

```text
rustc --edition=2024 --crate-type=lib --emit=metadata -Dwarnings --error-format=json --extern rust_flight_framework=target/debug/librust_flight_framework.rlib --out-dir <dir> <dir>/<owner>_<variant>.rs
```

Each negative probe produced only E0502 at the expected mutable call,
`bus.dequeue(id)` or `runtime.dispatch_one(id)`, with the shared borrow
used later. Both corrected versions compiled. The examples and signatures
were inspected in the generated rustdoc.

## Review and limits

Codex checked both six-line methods, the existing bounds-checked lookup,
the deque borrow and owner delegation. The query has no allocation, topic
comparison, message copy, callback, lifecycle check or mutation.
The zero-payload test observes topic equality during routing and zero calls
on inspection. Absence of allocation follows from source review. No allocator
instrumentation was used. The callback context and ordinary dispatch paths
are unchanged. The consumer shares one decoder and explicitly lets malformed
heads reach ordinary terminal callback failure. No implicit retry or skipping
is added. See the [traceability table](TRACEABILITY.md#stage-5-shared-inbox-head-inspection--2026-12-17).

The report covers 75 files, 1,779 named functions and 280 closures. The
maximum Lizard cognitive estimate remains 15. Both queries score zero and
the consumer peaks at five. No expression candidates or gate violations
appeared. Five new token advisories (332, 365, 449 twice and 455) correspond
to linear FIFO, lifecycle, relay, deferral and failure histories. Keeping
each chronology together makes the order of observations explicit. Clippy's
60-line rule passes without an exception. Other advisories remain at 24 CCN,
10 NLOC, nine nesting and four parameter prompts.

Both reports use the same 90-day history and four tool hashes. An initial
comparison included line numbers embedded in closure names. Accounting for
the exact 38-line bus and 67-line runtime insertions matches all 2,037 prior
function and closure rows apart from file hashes. Only the two messaging
files changed among existing Rust sources after LF normalization. Existing
hotspot scores remain unchanged, including 32 for the messaging runtime
and eight for the bus. The new consumer has no committed history at input.

The source audit found no width violations across 40,190 physical lines
and 2,021 comment-only lines. The three existing lint expectations are
unchanged. The 12 changed Markdown documents passed rendered content and
structure inspection. Across 187 documents, 1,334 relative paths, 130
fragments and 407 exact test references resolved. The review covered the
complete staged diff. Local logs and temporary review aids are in ignored
target/review-2026-12-17. No browser layout or pixel check was performed.

The host can see the queued payload. Identity provenance remains a caller
responsibility. An observation reserves nothing, and a blocked head can
defer later messages indefinitely. The controlled host tests establish no
general adoption, API stability, timing guarantee or operational suitability.

## Publication and hosted evidence

Codex accepted implementation tree `fc71ad2e1224dfa17d9eacbdaeebac52d27a170e`.
The reviewed staged patch and the committed patch from input to
`0f552039570a7e01765ced07fbe8dc1abd2c1d7a` matched byte for byte using
`git diff --no-ext-diff --full-index --binary` with SHA256
`daabb5afc42039ce182bff2098b722cbd1d8fab03ac3ff24b3ecdab6255ce492`.
The push fast-forwarded origin/main. Committed whitespace passed
`git show --format= --check --diff-merges=first-parent HEAD`.

The [implementation run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/49805180233)
passed both jobs. Full logs confirm the implementation checkout, identical
455 workspace test names on both compilers and all 446 input names retained
after normalizing paths and source line numbers. Stable reproduced the full
sample transcript. The [CI baseline](CI_BASELINE.md#shared-inbox-head-inspection--2026-12-17)
records job IDs, toolchains and counts. This four-document record has its
own diff, rendered document and hosted checks. It changes no tested source.

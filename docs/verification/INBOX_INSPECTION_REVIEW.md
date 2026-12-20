# Shared inbox head review

## Inbox fullness — 2026-12-21

Codex reviewed RFF-LIB-REQ-037 revision 1 under
[ADR-0068](../adr/0068-inbox-fullness.md). Clean main
`0c520d4f90f35f4eabc823ced604441de0109d86` matched the live origin.
[Run 50492112463](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50492112463)
passed both Windows jobs with the same 471 names as the local input.
The requirement, plan and decision preceded the Rust changes.

### Behavior and coverage

The recorder now performs one checked inbox lookup after the lifecycle
match. Command intake no longer saves a capacity before startup. Both
ask whether one more message would exceed the limit. The private predicate
uses queued length and the configured limit. Enqueue still rejects an
unavailable destination first. Shared inspection cannot dequeue, compare
topics, allocate or invoke callbacks along this path. Allocation and
message copying were checked by source review.

- The [tests](TRACEABILITY.md#stage-5-inbox-fullness--2026-12-21) force
  spare deque storage at a one-slot limit. Two topics share a separate
  two-slot inbox. Both owners preserve the error ID on unknown positions.
- The two existing reference histories now compare fullness to independent
  outstanding counts at construction and after each generated operation.
  The standalone model covers 55,987 traces and 324,726 operations.
  The runtime model covers 19,531 traces and 112,305 operations.
  Their alphabets, length bounds, oracles and final drains are unchanged.
- A relay fills the recorder's last slot after a host saw room. The
  subsequent offer returns InboxFull. The recorder processes 20 then 12.
  Registered, Stopped and Failed inboxes report space while rejecting
  offers. Stop clears two copies. After restart a malformed head fails
  dispatch and clears one more copy while the peer remains full.

### Local checks

Rust/Cargo 1.98.0, rustfmt 1.9.0-stable, Clippy 0.1.98 and Python 3.14.5.
Set `RUSTDOCFLAGS=-D warnings` and `CARGO_INCREMENTAL=0`. Both reports used
the input HEAD. Run the first block at input and on the change.

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
python -m unittest discover -s tools/tests -v
git diff --check
git diff --cached --check
```

The first quality command measures the input commit. The second measures
the working source. The remaining commands check the affected targets.

```text
python tools/code_quality.py --source-ref HEAD --history-ref HEAD --output target/review-2026-12-20-nightly/quality-input --check
python tools/code_quality.py --history-ref HEAD --output target/review-2026-12-20-nightly/quality-final --check
cargo test --locked --lib messaging::tests
cargo test --locked --test inbox_inspection
cargo test --locked --test message_bus_sequences --test runtime_messaging_sequences
cargo test --locked --doc
cargo build --locked --lib
cargo clippy --locked --test inbox_inspection --example composition -- -D warnings
cargo test --locked --example composition
cargo run --locked --example composition
cargo run --locked --example composition -- --burst
cargo run --locked --example composition -- --commands 9 42 7 100 53 0
```

All passed. The 475 workspace passes include 13 doctests and preserve all
471 input tests after removing rustdoc line numbers. The additions are
one private limit test, two public histories and one runnable bus example.
Both Python runs passed 18 tests. The [borrow probes](#borrow-checks)
again gave only E0502 for the overlapping calls. Both fixes compiled.
Codex inspected both generated method entries. Local aids and logs use
`target/review-2026-12-20-nightly` as the probe directory. Git printed
working-copy line-ending notices.

To check that the spare-storage test can detect the wrong bound, Codex
copied the library sources into an ignored `allocator-limit` directory
under the probe directory. The only edit there replaced `self.capacity`
with `self.messages.capacity()` inside the shared predicate. From that
directory the equivalent commands are

```text
rustc --edition=2024 --test -Dwarnings src/lib.rs -o allocator_limit.exe
./allocator_limit.exe --exact messaging::tests::spare_storage_does_not_raise_the_inbox_limit
```

Compilation passed. The isolated test failed as intended with exit 101.
It observed Ok(false) where the configured limit required Ok(true).
The tracked source stayed unchanged.

### Independent packages

The [inbox recipe](../INBOX_INSPECTION.md#verify-identical-source-independently)
and [composition recipe](../COMPOSING_APPLICATIONS.md#verify-the-independent-package)
passed with `cargo +1.98.0`. Each copied the exact source to a new
edition-2024 package outside the checkout. Locked offline check, Clippy,
test and metadata passed for both. Each had one workspace member, this
library as its sole path dependency and no further dependencies.

The inbox package at `$env:TEMP/rff-inbox-inspection-_887z6bm/consumer`
passed the same 13 integration tests and one generated smoke test.
The two files matched at 25,225 bytes and 699 lines, Git blob
`ff537d342276e3436c76173fea99bc603d0db576`, SHA256
`26f5a0abeeb620bdbed05ad43cf322a51acc6d6ed13b585ef2ea9a153aed6d3f`.
The [binary record](COMPOSITION_REVIEW.md#shared-inbox-limit--2026-12-21)
includes its path, hashes, 15 tests, three runs and 18 paired cases.

### Source review and limits

The quality reports used the same 90-day history and four tool hashes.
All 69 other sources matched after LF normalization. Their 1,857 function
and closure rows matched apart from source hashes. The final report covers
75 files, 1,810 named functions and 291 closures. All file maxima and
attention scores were unchanged. The highest Lizard cognitive estimate
was 15, with zero gate violations or expression candidates.

The three new methods each scored zero. The recorder check went from
144 to 122 tokens. Command intake went from 397 to 385 with a CCN
estimate of 27 including error propagation. Its admission and drain
sequence stays together at nesting two. The four touched test histories
above 300 tokens (302, 395, 472, 536) keep related state transitions
and assertions adjacent. Clippy passed the 60-line policy. All 40,994
Rust lines including 2,083 comment-only lines met the width policy.
Three existing expectations remain. No dependency or workflow changed.

The temporary comparison script initially assumed function names were
unique. It now distinguishes the two existing error formatting methods
by source order. An early link scan found four references to this section
while it was being written. The completed document checks passed.

These checks cover serial callers with fixed routes. Fullness can
change before publication. The query makes no reservation and cannot
predict self-publication after dequeue. Review was by Codex alone.

### Implementation and Windows verification

Codex accepted the complete diff and tree
`486142a9efe5c70d73c288dbbedf4750e02a3b66`. The staged patch matched
`git diff --no-ext-diff --full-index --binary` from the input to
`f92d23c746eafd88b6ccc7a8cf8d5a58430b2845` byte for byte with SHA256
`f72d4111cbfab5bb53d1e9c627d8c1b05a35a46b9a4c4ceaa73f2acc330ecadd`.
The reviewed Rust fingerprints matched and
`git show --format= --check --diff-merges=first-parent HEAD` passed.
Across 191 Markdown documents, 1,427 relative paths, 178 fragments and
426 exact test references resolved. All 14 changed documents passed
rendered text, heading, code block, link, table and nesting inspection.
This covered content and structure only.

An ordinary push advanced origin/main to the implementation.
[Run 50629147299](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50629147299)
passed both Windows jobs. Logs confirmed the exact checkout, all 475
local test names and warnings-denied rustdoc in each job. Job
156223748576 passed 11 steps on Rust/Cargo 1.98.0. Job 156223748832
passed 20 steps on Rust/Cargo 1.100.1, rustfmt 1.11.0 and Clippy 0.1.100.
Stable also passed 14 adapter and five sample tests separately and
matched all 222 sample lines from the input. Both jobs used runner
2.338.2 and image 20261213.340.1. The Python checks were local.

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

# Finite work release review — 2026-12-06

## Scope and input

RFF-LIB-REQ-031 revision 1 / [ADR-0057](../adr/0057-finite-work-release.md)
allow a finite host to select an existing work-reporting operation. WorkSchedule
polling consumes one due item without execution. Both ordinary execution paths
share that decision and preserve their exact owner results. The
[guide](../FINITE_WORK_RELEASE.md) distinguishes release from later invocation
and post-cleanup event time. Host-built events remain a viable alternative;
this increment avoids repeating existing reporting policy for that composition.

Input main `c828be19b446c2add1b5193690d7dcded354a09c` is clean and matches
fetched/live origin. Locked input checks pass 399 Cargo tests, warnings-denied
Clippy/rustdoc, eighteen Python tests, the pinned report and whitespace.
Exact [input hosted run 47343705775](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/47343705775),
job 145077798592, passes all twenty steps, separate fourteen adapter/five sample
tests and the 222-line sample. Connector job steps/full logs and raw inspection
agree. Local Rust/Cargo 1.98.0, rustfmt 1.9.0, Clippy 0.1.98 and Python 3.14.5
remain separate from hosted Rust/Cargo 1.100.1, rustfmt 1.11.0 and Clippy 0.1.100.

## Commands and results

The eight focused tests pass with:

```text
cargo test --locked --test schedule_release
cargo clippy --locked --test schedule_release -- -D warnings
```

All final baseline commands pass:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --history-ref c828be19b446c2add1b5193690d7dcded354a09c --output target/review-2026-12-06/final-quality --check
git diff --check
```

RUSTDOCFLAGS is set to -D warnings before Cargo documentation. The workspace
passes 407 tests; the Python suite passes eighteen tests. The input report
and final report share the same history anchor and pinned tools. The current
final report is also copied to target/code-quality without rerunning analysis.

## Independent public consumer

The identical final test source and complete guide fragment pass in:

```text
C:/Users/drrsm/AppData/Local/Temp/rff-schedule-release-19791820d94847018f45f3c2c44585bf
```

From the framework root, the guide's cargo new/add/copy recipe is followed by:

```text
cargo check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo test --manifest-path <consumer>/Cargo.toml --locked --offline --test schedule_release
cargo run --manifest-path <consumer>/Cargo.toml --locked --offline --example inspect
cargo metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

All eight identical tests and the wrapped guide fragment pass. Metadata confirms
one independent edition-2024 library workspace member, its sole framework path
dependency and two graph packages; the framework has no dependencies. Exact
source bytes and SHA256 match: 17,733 bytes / 480 lines, SHA256
`7ecd5cb000b41c6683bb74fbc73e9473f89b742db30fdbec577596438a796ab9`.
The final copy follows the author's additional per-poll clock-count assertions;
an earlier passing copy is superseded. No maintained crate is added.

## Source and document review

Root and independent Codex review find no actionable source/test/design defect.
Complete schedules skip time; pending polls read once; future polls retain the
head; due polls advance before returning. Private execution maps this same
decision before owner invocation. Polling has no runtime handle or storage
growth. No allocation-instrumentation result is claimed. Both owner wrappers
and reporting cleanup-before-clock ordering remain unchanged.

Eight public-only histories cover empty/exhausted clock suppression, inclusive
and overdue equal-time release, release of Registered work without callbacks,
mixed release/execution, later stop rejection without reporting effects, exact
owned error allocation identity and separate release/event timestamps. Messaging
failure clears exactly two selected messages; the healthy peer retains FIFO
11/22 and can work while a rejected event is retained. Explicit retry at time
20 preserves the original event timestamp 8, after release observation 3.
The fixture's two-message storage is a fixed scenario bound.

Same-tool/history reports cover 71 Rust files, 1,615 named bodies and 276
closures. All fingerprints match current source. Poll's cognitive estimate is
two; private run_next is one; the new consumer maximum is two. Seven new
token-count prompts (329–628) retain cohesive linear timing/error/peer histories;
source review finds extraction would obscure those bounded scenarios. Other
advisory counts and leading hotspots are unchanged. No expression candidates
or cognitive estimates above 15 occur. These are tool-defined review signals;
Python tooling remains local, outside hosted CI.

The full audit covers 71 Rust files, 36,803 physical and 1,874 comment-only
lines with zero width findings and three unchanged fulfilled expectations.
All 1,086 relative paths, 108 Markdown fragments and 362 exact test references
resolve. All thirteen changed Markdown documents pass rendered content/structure
review of headings, code, links, tables and prose. Generated rustdoc exposes poll
and all three outcome variants with the recorded contract. No pixel QA is claimed.
Root and independent Codex accept the complete source/test/design diff without
findings; final evidence/document acceptance is recorded with publication.
No public API freeze, dependency, workflow, lint or waiver is changed.
Architecture prose also corrects the existing event-admission name to Enqueued.

## Publication and limits

Root and independent Codex accept implementation tree
`2d7a8c80ff80c58758a3e9153db545dcf91f4b17` without findings, including final
evidence/document prose. It is committed as
`c145afd72b4a0d3dbce8862a328be9430f87ea44` and published by ordinary
fast-forward to origin/main. Accepted and committed complete patches match
byte-for-byte. Exact [push run 47583501432](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/47583501432),
job 145873113396, passes all twenty steps at that logged checkout: 407 workspace
tests, separate fourteen adapter/five sample tests, warnings-denied rustdoc and
both whitespace checks. All 222 sample stdout lines equal input. Connector job
steps/full logs agree with raw metadata/log inspection.

Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100 and runner
2.338.2 match input. Actual image 20261129.326.1 differs from input
20261123.321.1; no image equality is implied. Local tools remain 1.98.0.
Formatting/60-line Clippy/unsafe-code/warnings-denied policies are unchanged;
Python tooling remains local only. This source-preserving evidence completion
receives separate document/diff and exact hosted review; final results remain
in automation memory. No unobserved head inherits a pass. Ignored
target/review-2026-12-06 holds raw evidence; this record retains durable results.

Release is final even when no operation follows. Hosts own any retention,
disposal and retry policy; one rejected-event slot covers this consumer's one
reporting failure role. Event and release time are separate observations.
Clocks/callbacks must return and origins remain caller-scoped. No invocation,
completion, delivery, fairness, real-time, recovery, adoption, API stability or
operational suitability is established. Reassess actual consumer setup friction
before adding more wrappers, agenda mutation or orchestration.

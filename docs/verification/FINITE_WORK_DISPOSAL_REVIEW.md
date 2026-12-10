# Finite work disposal review — 2026-12-11

## Scope and input

RFF-LIB-REQ-033 revision 1 / [ADR-0060](../adr/0060-finite-head-disposal.md)
lets a host abandon one pending finite item without waiting for its due time.
The [guide](../FINITE_WORK_DISPOSAL.md) distinguishes immediate pending-item
accounting from earlier peer execution, bulk cancellation and retraction of
already released work. Due-time filtering remains a viable host alternative.

Input main 56e6e7e4b582751fca02d2850e5575b7cde41ef1 is clean and matches
refreshed origin/main. All locked local baseline commands pass with 418 tests,
eighteen Python tests, warnings-denied Clippy/rustdoc and the pinned report.
Local Rust/Cargo 1.98.0, rustfmt 1.9.0, Clippy 0.1.98 and Python 3.14.5 remain
separate from hosted stable 1.100.1 and the supported floor job 1.98.0.
Exact [input run 48409038488](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/48409038488)
passes stable job 148679228163 (twenty steps) and floor job 148679228839
(eleven steps), each with 418 workspace tests. Connector metadata and complete
job logs confirm both exact checkouts and successful results.

## Implementation and review scope

discard_next copies the current item before advancing the existing cursor.
The exhausted lookup returns None before mutation. No runtime or clock is
borrowed and no allocation, callback, scan or automatic draining is introduced.
Polling and both existing execution methods remain unchanged. Disposal retains
later item order/times and consumed storage until schedule drop.

Four public-only tests pass with cargo test --locked --test schedule_disposal;
cargo clippy --locked --test schedule_disposal -- -D warnings also passes.
They cover empty/exhausted and future/equal-time/final disposal, copied ownership
after schedule drop, mixed polling/execution, retained releases, both owners'
exact work failures, selected inbox clearing and peer FIFO/work. Both failure
histories discard the final item due at 30 while time remains 20 and complete
without another clock read. Healthy peers still wait until their original
due times. The two-message receive array is a fixed consumer scenario bound.

Root and independent Codex source/design review find no actionable issue.
No original test, owner operation, dependency, workflow, lint or waiver changes.
The first focused Clippy check found one 66/60-line consumer; meaningful
running/full-inbox fixture composition removes that finding without suppression.
All final baseline commands pass:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --history-ref 56e6e7e4b582751fca02d2850e5575b7cde41ef1 --output target/review-2026-12-11/final-quality --check
git diff --check
```

RUSTDOCFLAGS is set to -D warnings before Cargo documentation. The workspace
passes 422 tests, retaining all 418 original tests; the Python suite passes
eighteen tests. Full test time includes compilation/relinking after the library
change. No test timeout, retry or weakened gate is introduced.

## Source quality and documentation

Same-tool/history reports cover 72 Rust files, 1,666 named bodies and 278
closures, with no expression candidates or cognitive estimates above 15.
The new method has Lizard CCN two (including its question-mark exit), cognitive
estimate zero, 34 tokens and five NLOC. Four new test token advisories
(427/581/441/405 tokens) retain cohesive serial traces; their cognitive estimates
are four/one/one/one and maximum syntactic nesting is one. These are review
signals, not canonical complexity or proof of comprehension. Other advisory
counts are unchanged. Tools/configuration and 70 original Rust files are
unchanged; only scheduling.rs changes beside the new consumer.

Root and independent Codex review accept source ordering, naming, finite
fixture bounds, final-consumption accounting and error/peer observations.
The method cannot reach an exhausted increment: the copied lookup must succeed
first. No allocator-instrumentation result is claimed. Python tooling remains
local, outside hosted Cargo CI. The full width audit finds zero issues across
37,693 physical and 1,903 comment-only lines; the three existing expectations
are unchanged. Thirteen changed Markdown documents pass rendered content and
structure inspection of prose, headings, code, links and tables. The initial
render check caught a generic signature interpreted as HTML; inline code
formatting corrects it before final inspection. No pixel QA is claimed.

## Independent public consumer

The guide's recipe passes on the named supported compiler in:

```text
C:/Users/drrsm/AppData/Local/Temp/rff-schedule-disposal-gradxprz/consumer
```

After cargo +1.98.0 new --lib --edition 2024 --vcs none and cargo +1.98.0 add
with the framework path and --offline, these exact argument forms pass:

```text
cargo +1.98.0 check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo +1.98.0 clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo +1.98.0 test --manifest-path <consumer>/Cargo.toml --locked --offline --test schedule_disposal
cargo +1.98.0 run --manifest-path <consumer>/Cargo.toml --locked --offline --example finite_disposal_guide
cargo +1.98.0 metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

All four identical tests pass; the complete guide fragment wrapped in main
compiles/runs with no stdout. Metadata confirms one independent edition-2024
library workspace member, its sole framework path dependency and two graph
packages. The framework has no dependencies and retains rust_version 1.98.
Exact source bytes and SHA256 match: 13,677 bytes / 398 lines, SHA256
`d9b2dbd0ed5ecaa9f9d76cc69c3772038e2d636970f594e76ff181b7af1e5846`.
The temporary package adds no maintained crate. Raw commands, metadata, logs
and source identity are retained under ignored target/review-2026-12-11.

## Publication

Root and independent Codex accept exact implementation tree
43753abf7c5b079a2c02d067fcf6596d9bcfdc88 without findings. Accepted and
committed complete patches match SHA256
`16ed95d8e230e3b1046cbe29f4443b055fa67c1cc2ce38006b4cd755ecc2df71`.
Ordinary fast-forward publication places commit
70a37e2c8c0260ae91ff85ef54325303c3d96730 on origin/main.
Exact [run 48666922554](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/48666922554)
passes floor job 149582409988 (all eleven steps/422 tests) and stable job
149582410160 (all twenty steps/422 workspace tests plus separate fourteen
adapter/five sample tests). Complete connector logs confirm both exact
checkouts, warnings-denied rustdoc and all 222 sample lines equal input.

Floor Rust/Cargo 1.98.0 and stable Rust/Cargo 1.100.1, rustfmt 1.11.0 and
Clippy 0.1.100 retain the recorded policy. Both runners are 2.338.2 and images
are 20261129.326.1. Python tests/quality remain local only. Implementation
document review resolves 1,238 relative paths, 118 fragments and 377 exact test
references. This four-document evidence completion preserves source, tests,
tools and workflow; it receives separate document/diff and exact published-head
inspection. Final head/result remains in automation memory. A completed earlier
revision never establishes an unobserved head's hosted pass.

## Limits

Disposal can abandon healthy work when selected incorrectly. It cannot retract
host-retained releases, undo application effects or reclaim storage. A returned
copy establishes abandonment from this agenda, not callback execution. No
origin validation, bulk cancellation, recovery, deadline, delivery, adoption,
API stability, qualification or operational suitability is established.

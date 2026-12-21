# Ordinary-work output fan-out review — 2026-12-13

## Scope and input

RFF-LIB-REQ-034 / [ADR-0061](../adr/0061-work-output-fanout.md) joins ordinary
work, owned output and selected publication in a separate public-only consumer.
The [guide](../WORK_OUTPUT_FANOUT.md) defines a fixed two-subscriber acceptance
policy. No library API, existing source/test, dependency, workflow, lint or waiver
change is introduced. Acceptance is inbox enqueue, including copies later cleared.

Input main a51af6d801d9fd480abe9b6410169232e6d800a4 is clean and matches refreshed
origin/main. The locked local baseline passes 422 tests, warnings-denied Clippy
and rustdoc, eighteen Python tests and pinned quality. Local Rust/Cargo 1.98.0,
rustfmt 1.9.0, Clippy 0.1.98 and Python 3.14.5 are recorded separately from hosted
stable. Exact [input run 48789685185](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/48789685185)
passes stable job 149999128826 (twenty steps) and floor job 149999129194 (eleven
steps). Both full logs confirm the input SHA and 422 workspace tests; stable
also passes fourteen adapter/five sample tests. Stable uses Rust/Cargo 1.100.1;
floor uses 1.98.0. Root and an independent Codex reviewer inspect the input logs
and quality CSV/metadata. Python tooling remains local, outside hosted Cargo CI.

## Implementation and behavioral evidence

The independently authored consumer imports only std and the public crate.
One application-owned non-Copy Record captures revision/value during work. Shared
output taking moves it into one host PendingFanout, retaining two flags. A target
enum prevents unchecked caller indices. Temporary encoding fits exactly nine
bytes; no retained second message or broadcast report is needed. Full/unavailable
and typed errors return before flag mutation; only Delivered advances a flag.
Both accepted flags clear the host slot. Dispatch guards precede dequeue.

All six [traceability histories](TRACEABILITY.md#stage-5-ordinary-work-output-fan-out--2026-12-13)
pass. They verify full and unavailable destinations, both production gates,
configuration replacement retaining earlier output, output-gated FIFO dispatch,
selected stop discarding exactly one accepted copy, explicit restart without
replay, exact topology errors and defensive handoff retention. A multi-byte
revision sentinel checks all eight encoded revision bytes in an older FIFO copy.
The source has defensive callback guards, but these tests do not newly exercise
direct callback-failure cleanup; existing owner tests retain that evidence.
Deliberate test-only target corruption/restoration is not automatic route repair.

## Actual commands and results

All commands below complete successfully; rustdoc runs with RUSTDOCFLAGS=-D
warnings. The input and final locked baselines pass 422 and 428 tests respectively,
retaining every old test. The focused test and Clippy commands pass six histories.

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
cargo test --locked --test work_fanout
cargo clippy --locked --test work_fanout -- -D warnings
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --history-ref a51af6d801d9fd480abe9b6410169232e6d800a4 --output target/review-2026-12-13/quality-before --check
python tools/code_quality.py --history-ref a51af6d801d9fd480abe9b6410169232e6d800a4 --output target/review-2026-12-13/quality-after --check
git diff --check
```

Eighteen Python tests pass at input; unchanged tool sources retain that result.
The final Rust baseline and quality report run against frozen consumer source.
Raw logs and metadata remain under ignored target/review-2026-12-13. No tool
upgrade, threshold, waiver or checker exclusion is introduced.

## Independent public consumer

The guide's recipe passes on named Rust 1.98.0 in:

```text
C:/Users/drrsm/AppData/Local/Temp/rff-work-fanout-w5qmeqo4/consumer
```

After cargo +1.98.0 new --lib --edition 2024 --vcs none and cargo +1.98.0 add
with --path pointing to this checkout and --offline, the original integration
source is copied to the independent package's tests directory. Actual check,
Clippy, test and metadata commands use the following common manifest/options:

```text
cargo +1.98.0 check --manifest-path C:/Users/drrsm/AppData/Local/Temp/rff-work-fanout-w5qmeqo4/consumer/Cargo.toml --locked --offline --all-targets
cargo +1.98.0 clippy --manifest-path C:/Users/drrsm/AppData/Local/Temp/rff-work-fanout-w5qmeqo4/consumer/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo +1.98.0 test --manifest-path C:/Users/drrsm/AppData/Local/Temp/rff-work-fanout-w5qmeqo4/consumer/Cargo.toml --locked --offline
cargo +1.98.0 metadata --manifest-path C:/Users/drrsm/AppData/Local/Temp/rff-work-fanout-w5qmeqo4/consumer/Cargo.toml --locked --offline --format-version 1
```

All pass: six identical histories plus the separate cargo-new smoke test.
Metadata confirms one edition-2024 library workspace member, sole framework path
dependency, two graph packages, framework rust-version 1.98 and zero library
dependencies. Exact bytes and SHA256 agree: 21,096 bytes / 639 lines,
4a202c2cb3425e1858caaf0eced1eb3f596c4f3818f772c618a9c93788750784.
An earlier package passed commands but its final byte check detected a concurrent
last test-data edit. It is superseded by this frozen identical-source run.

## Source form and documentation acceptance

Same-tool/history quality reports cover 73 Rust files, 1,698 named functions and
279 closures. No expression candidate or cognitive estimate above 15 appears.
All 72 original Rust hashes, named metric rows, hotspot records and four tool
fingerprints are unchanged. The new consumer's maximum cognitive estimate is
five (transfer_turn: CCN seven, syntactic nesting two, 21 NLOC). Six new token
advisories (328, 392, 394, 411, 412, 455) retain cohesive chronological histories;
other advisory counts are unchanged. Root and independent Codex source/metric
review find no actionable issue. No function-size exception is needed.

The width audit checks 38,332 physical / 1,910 comment-only Rust lines with zero
findings and the same three existing expectations. All 1,271 relative paths,
121 fragments and 383 exact traceability test references resolve. Eleven changed
Markdown documents pass rendered content/structure inspection: headings, prose,
links, code blocks and tables retain source content with no malformed markup.
This is rendered-content review, not pixel QA. Root reviews the complete source
and document diff; independent Codex review confirms the same acceptance scope.

## Review and publication boundary

Source-quality, rendered-document and complete-diff acceptance are recorded
before publication. Both exact published-revision Windows jobs must be inspected
after the ordinary main push. Final SHA and hosted results are recorded in
automation memory and the end-of-run report, avoiding a self-referential evidence
commit. Local results alone do not establish hosted success.

This verifies the fixed serial consumer, not general adoption, processing
acknowledgements, transactionality, persistence or deadlines. Stop-cleared accepted
copies deliberately remain lost. Dynamic topology and a different loss policy
need new bounds/contracts; no release, stability or operational claim is made.

## Terminal failures — 2026-12-22

RFF-LIB-REQ-034 revision 2 amends [ADR-0061](../adr/0061-work-output-fanout.md).
Codex reviewed the fixed serial consumer on clean input main
`7955b66c740e14ae0166f9a947487cbfcfa7f008`, matching live origin.
[Input run 50629383703](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50629383703)
passed both Windows jobs. Each log shows that checkout and 475 workspace tests.

### What the tests establish

A one-byte message makes the selected subscriber reject the payload.
The test checks the concrete length error and identity, zero additional
discards, empty inbox and Failed state. Normal transfer retains the record
on Unavailable. The explicit take checks outstanding targets in order,
stopping at the first nonfailed target or lookup error before any move.
Both accepted flags cannot coexist in a pending slot after normal transfer.

The [trace](TRACEABILITY.md#stage-5-incomplete-fan-out--2026-12-22) covers
both target orders, both failed, typed lookup failure and a second record
after configuration replacement. Stopping a peer can discard its accepted
copy without changing its flag. In a temporary separate test target,
changing the guard to defer only for Running compiled but failed the
stopped-peer assertion at line 743. Eight other tests passed. Removed
that mutant and confirmed the original consumer bytes again.

### Local and independent verification

Local Rust/Cargo 1.98.0 and Python 3.14.5 passed these commands before
and after the change, with `RUSTDOCFLAGS=-D warnings` for documentation.

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
git diff --check
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --output target/code-quality --check
```

All 475 original test names remain among 478 passes. All 18 tool tests
passed. The focused `cargo test --locked --test work_fanout` passed nine
tests after correcting the new fixture to inspect the owner's error wrapper.
The [independent recipe](../WORK_OUTPUT_FANOUT.md#verify-the-identical-consumer-independently)
passed exactly as listed in
`C:/Users/drrsm/AppData/Local/Temp/rff-work-fanout-93279c39f7084d9dbf92477450ae4bd6`.
Locked offline check, warnings-denied Clippy and tests passed there
(nine consumer tests and one generated smoke test). Metadata showed
one edition-2024 workspace member and only the framework path dependency.
Both test files matched byte for byte at 26,305 bytes, SHA256
`1c32abdde2d2f1189b14ca17468a4f67c5f709c1d0bec15eccc7b41b73c28b4d`.

### Review limits

The local quality report covers 75 files, 1,815 named functions and 291
closures with zero expression candidates or violations. The consumer's
maximum cognitive estimate rose from five to six in the new take method.
Its loop has two fixed positions. The two new token advisories (409 and
339) and extended error history (417) keep sequential assertions beside
the corresponding host turns. No new waiver, dependency, library code,
tool or workflow change. The caller must bound any results it retains.
This review covers one host policy. It establishes neither processing
acknowledgement nor recovery of a failed application.

### Publication and review

Codex reviewed the complete change against the input above. All 75 Rust
files passed the physical and comment width audit. All 1,435 relative
paths, 180 fragments and 429 referenced test names resolved. Rendered
text, headings, tables, links and code matched the ten changed Markdown
documents. The staged and committed full-index binary diffs matched at
SHA256 `e4151fbb0f88be1dba6e184d946b33472e23c7706282d1d053c38d962901687a`.
Committed whitespace and test source identity passed.

Implementation `ae6a4433f1e5cad079f19e8bd8479581259ff7ee`, tree
`d9bd9ac1e696f65a3426cdd5fef69f90137cbcc6`, passed
[Windows run 50806923491](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50806923491).
Both logs show the exact checkout, all 478 local test names and
warnings-denied rustdoc. Rust/Cargo 1.98.0 job 156794959933 passed 11
steps. Stable job 156794959583 passed 20 steps on Rust/Cargo 1.100.1,
rustfmt 1.11.0 and Clippy 0.1.100. Its separate 14 adapter and five sample
tests passed. All 222 sample output lines matched input run 50629383703.
Python checks remain local. This was a Codex review without a separate
reviewer. The documentation commit receives its own hosted checks.

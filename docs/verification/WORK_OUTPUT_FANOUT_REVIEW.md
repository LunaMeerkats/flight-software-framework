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

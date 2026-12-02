# Conditional configuration consumer review

Date: 2026-12-03. Reviewers: root Codex and independent Codex.
Scope: RFF-LIB-REQ-028 revision 1 / ADR-0054.

## Input and selection

Clean main 2a901778a75ede69071543a0ea3335b75b07ad97 matches freshly fetched
and live origin/main. Input format/check/Clippy, 375 workspace tests,
warnings-denied rustdoc, eighteen tool tests, pinned quality report and Git
whitespace pass. Exact input hosted run 46749503325/job 143008387670 has
all 20 steps successful. Raw evidence is under ignored target/review-2026-12-03.

The selected consumer composes command staging and host inspection to protect
a dispatch-derived configuration request. ADR-0054 compares snapshot equality,
content equality, unconditional replacement and a stronger history token.
Existing repository contracts resolve the design question; no uncertain
external behavior or upstream code reuse is involved.

## Implementation boundary

The separate public-only consumer retains one non-Copy controller request and one host
result. The callback captures the dispatch-time revision; one exclusive serial
host turn gates on result occupancy and Running lifecycle before taking the
request, comparing the current revision and immediately replacing on equality.
Mismatch becomes a retained conflict with correlation and expected/current
revisions. No validator call, table mutation or silent expectation refresh occurs.

The original unconditional example, library source, dependency graph, CI,
quality thresholds and lint expectations are unchanged. Test-only validator
counts use a reset thread-local Cell because the validator is a function
pointer; no consumer operational state depends on that instrumentation.
The peer reuses the application type, with its own request slot; one failure
history stages a peer request to observe retained delivery. That slot is outside
the controller handoff and is never activated by its host turn.

## Local commands and results

All commands below complete successfully on the final source:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --test conditional_configuration
cargo clippy --locked --test conditional_configuration -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --history-ref 2a901778a75ede69071543a0ea3335b75b07ad97 --output target/code-quality --check
git diff --check
git diff --cached --check
```

RUSTDOCFLAGS is `-D warnings`. Nine focused tests, all 384 workspace tests,
including nine doctests, and eighteen tool tests pass. Local Rust/Cargo 1.98.0,
rustfmt 1.9.0-stable, Clippy 0.1.98 and CPython 3.14.5 are unchanged.
Initial authoring errors in an outcome name and Error trait bounds were
corrected before focused acceptance. Three draft comment widths were wrapped
before final verification. No input-baseline failure remains.

The report covers 68 Rust files, 1,527 named bodies and 271 closures with complete
syntax/function coverage, no expression candidates and no cognitive estimate
above 15. All final source fingerprints match. The activation turn's estimate
is five, CCN seven, 189 tokens and nesting one. Two new token prompts (343/355)
describe the cohesive FIFO/gates and terminal-failure histories; their estimates
are one/zero and their NLOC 38/54. Splitting these ordered assertions would hide
the behavior being verified. No waiver is added. Other advisory totals remain
21 CCN, four parameter, nine nesting and nine NLOC; token prompts rise 178 to
180. The input-anchored 90-day first-parent history has full available coverage.
Leading unchanged command-session, messaging-owner and host-progress hotspots
do not justify unrelated edits. Metrics remain tool-defined review signals.

## Independent public consumer

The [guide recipe](../CONDITIONAL_CONFIGURATION.md#verify-identical-source-independently)
runs at
`C:/Users/drrsm/AppData/Local/Temp/rff-conditional-configuration-e9155b8d234e4cf987f6e746d9f8bd87`.
With that actual path substituted for `<consumer>`, these commands all pass:

```text
cargo check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo test --manifest-path <consumer>/Cargo.toml --locked --offline --test conditional_configuration
cargo metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

All nine identical-source tests pass. Metadata confirms one independent
edition-2024 library workspace member, the sole framework path dependency and
two graph packages. Exact bytes match: 20,378 bytes / 608 lines; SHA256
`b83736277f2089f544fb420881c92c03b3b3b3f3b5a4beaa5a9d552dd5a3a179`.

## Source, document and diff review

Root and independent Codex review Rust blob
`eea8f46197b786c2c121c26fbca7961e0ce41fa0` and the complete increment.
The host gates before taking ownership; rollback equality is intentional;
conflict preserves rollback and revision allocation; matched errors retain the
original concrete source after mission destruction. Tests cover fresh commands
after conflict, queue saturation/FIFO, retained stopped requests, terminal
selected cleanup, queued peer retention and selectable peer work/dispatch.
Fixed validated two-byte configuration and constructor-owned table justify
the fixture's checked preconditions for indexing and unwrapping.

The full-tree audit finds 68 Rust files, 35,010 physical lines and 1,778 comment
lines, zero width findings and three unchanged fulfilled expectations. All
1,002 relative paths, 106 fragments and 339 exact test references resolve
across 157 Markdown files. All thirteen changed documents pass rendered
content/structure inspection of headings, code, links, tables and text. The
conditional guide's rendered policy table and ownership text are inspected.
This is structural/content review, not pixel-level visual QA. Final evidence
prose receives the same link/render/diff review before publication.

## Publication and exact hosted acceptance

Root and independent Codex accept the complete implementation tree
`d5441c3ae7e97fe5817fbc8b656424593365ee8a` without actionable findings.
Commit `21a813127c3aaf4cfb2fb925f18d9de5ed9ac2ae` contains that exact tree
and reaches origin/main by ordinary fast-forward. Exact
[push run 46951632562](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46951632562),
job 143714264557, passes all 20 steps at the logged implementation checkout:
384 workspace tests, separate 14 adapter/five sample tests, warnings-denied
rustdoc and both whitespace checks. All 222 sample stdout lines match the input
run. Raw metadata, checkout, steps and test/sample logs are inspected; connector
job conclusions agree with the raw log record.

Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100,
runner 2.338.2 and image 20261123.321.1 match input. Local Rust/Cargo remains
1.98.0. The Python tests and report are local evidence, not part of hosted CI.
This evidence-only completion changes Markdown only; its complete diff,
links/rendered content and committed whitespace receive separate review before
ordinary publication. Its exact hosted result is recorded in automation memory
after inspection and is not inferred from the implementation run.

## Limitations

This proves the fixed serial public consumer, not general adoption, API
stability, origin authentication, every-change detection or durable activation.
Restoring the expected revision deliberately passes. Concurrency, ingress-bound
expectations, automatic recovery and a framework history token remain separate
needs. No release, tag, crate publication or deployment is performed.

# Finite schedule inspection review

Date: 2026-12-05. Reviewers: root Codex and independent Codex agent.
Scope: RFF-LIB-REQ-030 revision 1 and ADR-0056.

## Input and objective

Clean main `8b30ad48712c4a804cbb9a3b765e8e13c4b63b6b` matches fetched
and live origin/main. Locked input format/check/Clippy, 393 workspace tests,
warnings-denied rustdoc, eighteen tool tests, pinned quality report and
whitespace pass. Exact input [hosted run 47283616776](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/47283616776),
job 144874887370, passes all 20 steps at its logged checkout, including
separate 14 adapter/five sample tests and 222 sample stdout lines.
Local Rust/Cargo 1.98.0 and Python 3.14.5 remain separate from hosted
Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100, runner 2.338.2
and Windows image 20261129.326.1.

The finite host needs the next application and release instant before choosing
a wait or deferring occupied bounded output. A copied observer removes the
need to mirror the private agenda/cursor or invoke work to discover its head.
The existing private execution path shares that lookup and retains all timing,
final-consumption and owner-specific error/cleanup semantics.

## Local commands and results

These commands complete successfully on the final implementation:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --test schedule_inspection
cargo clippy --locked --test schedule_inspection -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --history-ref 8b30ad48712c4a804cbb9a3b765e8e13c4b63b6b --output target/review-2026-12-05/final-quality --check
git diff --check
git diff --cached --check
```

RUSTDOCFLAGS is `-D warnings`. All six focused histories, 399 workspace tests
and eighteen tool tests pass. Existing finite/periodic scheduling, lifecycle,
configuration, messaging and failure-event consumer sources remain unchanged.
No dependency, workflow, tool pin, lint threshold or waiver changes.

## Independent consumer

Executed the [guide recipe](../FINITE_SCHEDULE.md#verify-identical-source-independently)
at `C:/Users/drrsm/AppData/Local/Temp/rff-schedule-inspection-43d5153c366a44c4bd426f80f23bbdf1`.
After `cargo new --lib --edition 2024 --vcs none <consumer>` and
`cargo add --manifest-path <consumer>/Cargo.toml rust-flight-framework --path
<framework> --offline`, these commands pass:

```text
cargo check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo test --manifest-path <consumer>/Cargo.toml --locked --offline --test schedule_inspection
cargo run --manifest-path <consumer>/Cargo.toml --locked --offline --example inspect
cargo metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

All six identical tests pass. The guide's complete Rust fragment is wrapped
in main in temporary examples/inspect.rs and runs with its assertions passing.
Metadata confirms one independent edition-2024 library workspace member, its
sole framework path dependency and two graph packages; the framework has no
dependencies. Exact source bytes and SHA256 match: 14,008 bytes / 412 lines,
SHA256 `a1c37fcea1e95813f6faa7f902d3c9261c5818102f86dd05ed5dfd336ef7690a`.
The temporary example adds no maintained crate or consumer source.

## Source and document review

Root and independent Codex source/diff review find no actionable
defect. The observer is one checked immutable lookup followed by a copy; it
has no runtime or clock handle. run_next retains its decision, cursor advance
and owner delegation. Public-only tests independently compose bounded output
gating, direct waiting/equal-time/exhaustion, copied observations and both
owners' error advancement. Messaging selected cleanup and peer FIFO/work remain
observable. Existing messaging schedule tests retain waiting/order/complete
coverage. The bounded two-message fixture dispatches exactly two accepted
records; its fixed observation storage is not a general message recorder.

Same-tool/history reports cover 70 Rust files, 1,590 named bodies and 276
closures. All fingerprints match current source. The observer's cognitive
estimate is zero, private run_next remains two and new consumer functions are
at most two. Five new token-count prompts (359–460) retain cohesive linear
inspection/error/output histories; splitting those assertions would obscure
the transitions being checked. Other advisory counts and leading hotspots
are unchanged. No expression candidates or cognitive estimates above 15 occur.
These remain tool-defined review signals; Python checks run locally, outside CI.

The full audit covers 70 Rust files, 36,269 physical and 1,847 comment-only
lines with zero width findings and three unchanged fulfilled expectations.
All 1,057 relative paths, 108 Markdown fragments and 354 exact test references
resolve. All twelve changed Markdown documents pass rendered content/structure
review, including headings, code, links, tables and retained prose; generated
WorkSchedule API documentation exposes the observer and its contract. Initial
rendering caught two unquoted generic types being interpreted as HTML; inline
code spans corrected them before passing reinspection. No browser pixel review
is claimed. Raw command, independent, quality, audit and rendered evidence is
under ignored target/review-2026-12-05; this record retains durable results.

## Publication

Accepted implementation tree `352bb5f30d67d94a1a20b7b3a57f7ec6e8f3fd9f`
is committed as `496fcaf89dd58681788276e1cdd948dd61efc806` and published
by ordinary fast-forward to origin/main. The staged and committed complete
patches match byte-for-byte. Exact [push run 47341425107](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/47341425107),
job 145069983599, passes all 20 steps at that logged checkout: 399 workspace
tests, separate 14 adapter/five sample tests, warnings-denied rustdoc and both
whitespace checks. All 222 sample stdout lines equal the input. Connector job
steps/full logs agree with raw metadata/log inspection. The CLI watcher lost
its network connection during testing; direct inspection confirmed success
without rerunning CI. This was an observation failure, not a hosted test failure.

Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100 and runner
2.338.2 match input. Actual Windows image 20261123.321.1 differs from input
20261129.326.1; runner-pool variation is recorded without assuming equality.
The job updates its installed 1.100.0 to 1.100.1 before the recorded baseline.
Local tools remain 1.98.0. Configuration retains the same formatting/60-line
Clippy/unsafe-code/warnings-denied policy; Python tooling remains local only.

This source-preserving evidence completion receives separate document/diff
review and exact hosted inspection. Final revision, result and clean remote
agreement remain in automation memory; no unobserved revision inherits a pass.

## Limits and next work

Observation is neither a reservation nor a due/lifecycle/origin check. A copy
can become stale. Deferring the agenda head retains every later item too;
separate agendas or direct peer work remain caller choices. No skip, retry,
release/poll API, fairness, deadline or output delivery guarantee is added.
Callbacks and clocks must return. Assess a concrete finite release/diagnostic
composition before extending schedule ownership or adding another result type.
No adoption, stability, qualification or operational-suitability claim follows.

# Host configuration inspection review

Date: 2026-12-02. Reviewers: root Codex and independent Codex.
Scope: RFF-LIB-REQ-027 revision 1 and ADR-0053.

## Input and selection

Clean main 16cc7fb63ccb701f1fdf7769cbe02d8a25f72f2c matches refreshed
origin/main. Locked format/check/Clippy, 365 workspace tests, warnings-denied
rustdoc, eighteen quality-tool tests and the pinned quality report pass before
implementation. Exact [input run 46536011775](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46536011775)
completes successfully at that revision. Raw local logs and hosted metadata are
under ignored target/review-2026-12-02.

Inspection is a concrete missing host capability after table ownership moves
into a runtime. ADR-0053 compares direct table exposure, owned copies, callback
observations and duplicate host ledgers with reusing the existing view. Existing
repository contracts resolve the design question; no new external research is
needed. Conditional activation is deliberately deferred.

## Implementation boundary

Both runtime owners lend ApplicationConfigurationView without an Application
trait bound. The direct owner also needs no registered application; the
messaging constructor retains its existing nonempty topology requirement.
One private view constructor maps the table snapshot for host and callbacks.
No mutable table, validator, rollback snapshot or storage bound is exposed.
No dependency, workflow, threshold, waiver or existing consumer changes.

## Local commands and results

The following commands complete successfully on the implementation:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --test configuration_inspection
cargo test --locked --doc
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --output target/code-quality --check
git diff --check
```

RUSTDOCFLAGS is `-D warnings`. Six focused tests, nine doctests and all 375
workspace tests pass. The eighteen tool tests pass. Local Rust/Cargo 1.98.0,
rustfmt 1.9.0-stable, Clippy 0.1.98 and CPython 3.14.5 are unchanged.
The full baseline retains all earlier consumers and failure/history tests.

The pinned report covers 67 Rust files, 1,497 named bodies and 269 closures,
with complete syntax/function coverage and no expression candidates or estimates
above 15. Both getters and the private view constructor have cognitive estimate
zero; the new consumer's maximum is two. Its four token-size prompts describe
cohesive lineage/lifecycle histories and do not justify further fragmentation.
Other advisory counts remain unchanged: 21 CCN, four parameter, nine nesting
and nine NLOC prompts. The 90-day first-parent history remains anchored at input
16cc7fb with full available history; its leading unchanged command-session and
host-progress hotspots do not justify unrelated edits. No metric is treated as
proof of correctness or canonical cognitive complexity.

A draft messaging rustdoc example initially used no inboxes; its runtime
NoInboxes error was corrected to a registered unit value and one inbox,
preserving the constructor contract. Draft missing Error implementation,
test length and doc-comment widths were corrected before acceptance without
waivers. The final comment-only wrapping receives format/check/Clippy rechecks;
the full test run's doctests and warnings-denied docs use the final wrapping.
An initial corrected standalone probe discarded a must-use Result; retaining
its explicit unwrap fixes that probe. No input or accepted baseline failure
remains.

## Independent public consumer

The [guide recipe](../HOST_CONFIGURATION.md#verify-identical-source-independently)
runs at
`C:/Users/drrsm/AppData/Local/Temp/rff-configuration-inspection-df17ccfb274b43fc88801ca2d36541a2`.
With that path replacing `<consumer>`, all commands pass:

```text
cargo check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo test --manifest-path <consumer>/Cargo.toml --locked --offline --test configuration_inspection
cargo metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

All six identical-source tests pass. Metadata identifies one independent
edition-2024 library workspace member, the sole framework path dependency and
two graph packages. Exact source bytes match: 15,056 bytes / 445 lines; SHA256
`625352fc85d46c9bb14a91904a2fb8ae583cd3fb5f5de99176b1f6c750364c42`.

## Borrowing and source review

Extract the direct and messaging accessor compile-fail blocks into
`target/review-2026-12-02/borrow-<owner>-negative.rs`, each wrapped in main.
The corresponding positive source moves the final use before mutation. With
`<rlib>` the current target/debug/deps/librust_flight_framework-*.rlib, run:

```text
rustc --edition=2024 --extern rust_flight_framework=<rlib> -L dependency=target/debug/deps target/review-2026-12-02/borrow-<owner>-negative.rs --out-dir target/review-2026-12-02
rustc --edition=2024 --extern rust_flight_framework=<rlib> -L dependency=target/debug/deps target/review-2026-12-02/borrow-<owner>-positive.rs --out-dir target/review-2026-12-02
rustdoc --test docs/HOST_CONFIGURATION.md --edition=2024 --extern rust_flight_framework=<rlib> -L dependency=target/debug/deps
```

Both negative probes fail with the inspected E0502 owner-borrow diagnostic;
both corrected counterparts compile with warnings denied. The standalone guide
snippet passes one test. These probes explicitly check compiler diagnostics
in addition to Cargo's compile-fail doctests.

Root and independent Codex review the complete source and diff without
unresolved findings. The full-tree audit finds 67 Rust files, 34,402 physical
and 1,768 comment-only lines, zero width findings and three unchanged fulfilled
expectations. The implementation audit resolves all 978 relative paths,
105 fragments and 330 exact test references across 154 Markdown files.
All twelve changed Markdown documents pass
rendered content/structure inspection of headings, code, links and tables;
both generated Rust accessor sections are also inspected. No pixel-level visual
QA is claimed. Final record prose receives its
own link/render/diff review before publication. Exact hosted evidence follows
the ordinary main push; local checks do not establish hosted success.

## Publication and exact hosted acceptance

Implementation `05ac61f3d58c88ccb6a6da7543ec16115468db5c` matches accepted
staged tree `aa225980beff5fd46cc4f9b0b6f18d60251f1cbf` and reaches origin/main
by ordinary fast-forward. Exact
[push run 46748817579](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46748817579),
job 143005937675, passes all 20 steps at that logged checkout: 375 workspace
tests, separate 14 adapter/five sample tests, warnings-denied rustdoc and both
whitespace checks. All 222 combined-sample stdout lines match input exactly.
Raw metadata, step conclusions, checkout and test/sample logs are inspected.

Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100,
runner 2.338.2 and image 20261123.321.1 match input. Local Cargo remains
separately on 1.98.0; the Python tests/reports are local evidence rather than
a claimed CI step. This four-document evidence-only completion receives its
own document/diff review and exact hosted inspection. Final results remain in
automation memory. No implementation remains.

## Limits

This is a borrowed current snapshot, not conditional activation or a transaction.
Revisions identify table-local acceptance; replacement followed by rollback can
restore the same revision. Copied observations do not refresh. Controlled host
evidence does not establish API stability, general adoption or operational use.

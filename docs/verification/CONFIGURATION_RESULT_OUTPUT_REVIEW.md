# Retained configuration-result output review

Scope: RFF-LIB-REQ-035 revision 1 /
[ADR-0063](../adr/0063-retained-configuration-result-output.md).
Reviewers: root Codex and independent Codex agents, 2026-12-16.

## Selection and input evidence

Input main 94076b7175f5a6800bdd54d46a58ec6192ca4a3a matches refreshed origin/main.
The interrupted prior run left only PLANS.md, the new requirement and ADR-0063;
these were inspected and preserved. Fresh local checks pass before source edits:
locked format/check/Clippy, 439 workspace tests, warnings-denied rustdoc,
eighteen Python tests and the pinned quality report. Local tools are Rust/Cargo
1.98.0 and Python 3.14.5. Exact input
[run 49113794818](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/49113794818)
reports success for stable job 151079371055/all twenty steps and floor job
151079371405/all eleven steps.

The original configuration-command file driver takes its result before output;
its documented terminal error policy can lose that result after activation.
Select a separate retained-output consumer, preserving that original evidence.
The source register records existing presenters and a current official
[Write/Cursor recheck](../research/SOURCES.md#src-rff-configuration-result-output--retained-output-progress).
Compare whole-line replay, switching borrowed writers, changing the original
driver and a framework output service. Keep the result, writer and progress
together as consumer policy, with no new framework API or dependency.

## Implementation and local verification

Only the new [public-only consumer](../../tests/configuration_result_output.rs)
adds handwritten Rust. Two-byte commands stage one non-Copy request; a later
exclusive turn performs replacement and retains the exact non-Copy result.
Request/result gates precede dispatch and request taking. One writer, 192-byte
render array and accepted-byte cursor survive each explicit output attempt.
Every external write error retains progress without retry; full acceptance
moves the original typed result. Separate flush cannot restore it.

The following commands pass on final source:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
cargo test --locked --test configuration_result_output
cargo clippy --locked --test configuration_result_output -- -D warnings
git diff --check
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --source-ref HEAD --history-ref HEAD --output target/review-2026-12-16/quality-before --check
python tools/code_quality.py --history-ref 94076b7175f5a6800bdd54d46a58ec6192ca4a3a --output target/review-2026-12-16/quality-after --check
```

RUSTDOCFLAGS is `-D warnings`. The workspace increases from 439 to 446 passing
tests; all seven focused tests pass. The eighteen Python tests run at input;
tools are unchanged. Requirements and the ADR precede implementation. No
existing Rust source, dependency, workflow, lint setting or waiver changes.

## Identical independent consumer

The [guide recipe](../CONFIGURATION_RESULT_OUTPUT.md#verify-identical-source-independently)
is exercised at
`C:/Users/drrsm/AppData/Local/Temp/rff-configuration-result-output-__hn_ij4/consumer`.
With that directory replacing `<consumer>`, these commands pass:

```text
cargo +1.98.0 new --lib --edition 2024 --vcs none <consumer>
cargo +1.98.0 add --manifest-path <consumer>/Cargo.toml rust-flight-framework --path <framework> --offline
cargo +1.98.0 check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo +1.98.0 clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo +1.98.0 test --manifest-path <consumer>/Cargo.toml --locked --offline
cargo +1.98.0 metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

The identical copied integration source passes all seven tests; the generated
Cargo library smoke test passes separately. Metadata confirms one independent
edition-2024 library workspace member, the sole framework path dependency,
two graph packages, no framework dependencies and rust-version 1.98.
Exact bytes and SHA256 match throughout: 24,077 bytes / 768 lines,
`750dedaee02aca91d3048a5ab4739e575dde5b1fff4b4cceac90b8139793570f`.
The consumer imports only public framework APIs and owns its mission policy.

## Source quality and review

The pinned report covers 74 Rust files, 1,757 named bodies and 280 closures.
Maximum named-function cognitive estimate remains 15; the new consumer maximum
is five, with no expression candidates or gate violations. Five new token
advisories (306, 376, 383, 421 and 435) retain cohesive linear histories.
The FIFO history's Lizard NLOC 62 is also advisory; Clippy's distinct 60-line
measurement passes without suppression. Existing source metrics and four tool
hashes are unchanged at the same history anchor. The committed-input report
uses LF bytes while 24 working files use CRLF; normalized source comparison
confirms all 73 pre-existing files are unchanged. Raw hash differences are not
misreported as code changes or exact-byte equality.

Root and independent Codex source review find no substantive issue. Review
checks request/result guards, exclusive replacement after the shared take,
owned non-Copy result/error contexts, checked counts before cursor arithmetic,
one sink call, temporary rendering assignment and separate flush. The one
presenter expect documents a serial invariant after borrowing an existing result;
no expected I/O, configuration or lifecycle rejection depends on a panic.
The unchanged hotspot leaders and other advisory signals remain separate
review prompts; no source ordering or architecture claim is inferred from metrics.

The [consumer guide](../CONFIGURATION_RESULT_OUTPUT.md) records resource bounds
and local acceptance limits. The full width audit covers 74 Rust files / 39,677
physical / 1,924 comment-only lines with zero findings and three unchanged
expectations. All 1,305 relative paths, 127 fragments and 401 exact test
references resolve across 184 Markdown files. All eleven changed Markdown
documents pass rendered content/structure inspection and manual content review.
Complete source/document/diff acceptance accompanies this review.
Raw command logs, metadata,
hashes and temporary review aids are under ignored target/review-2026-12-16;
these aids adopt no checker or CI policy. Rendered inspection establishes
content/structure, not browser pixel QA.

## Evidence limits

The seven fixed histories are controlled host evidence, not general adoption,
API stability, reliable transport or operational suitability. A conforming
writer's accepted-count/error contract is a premise; invalid counts reveal no
trustworthy external progress. The fixed result formats fit the render buffer;
render failure retention is inspected, not injected through a new generic
formatter. Dropping the host abandons its state. Calls must return, and neither
acceptance nor flush proves durability, physical delivery or a deadline.
Python quality checks remain local, outside hosted Cargo CI. Final publication
and both exact-revision hosted results are recorded in automation memory and
the end-of-run report; local passes alone do not establish hosted acceptance.

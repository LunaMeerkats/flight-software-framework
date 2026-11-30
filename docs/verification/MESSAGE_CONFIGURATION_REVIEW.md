# Dispatch-time message configuration review

Date: 2026-11-30. Reviewers: root Codex and independent Codex agents.
Scope: RFF-LIB-REQ-025 revision 1 and ADR-0050.

## Input and objective

Clean main f6fca8c949c411817e67ac81dbd1e98149a3b15a matches refreshed
tracking and live origin/main. The locked input baseline passes 347 workspace
tests, format, check, Clippy, warnings-denied rustdoc and whitespace. Exact
[input run 46148968742](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46148968742),
job 140991106436, passes all 20 steps, 347 workspace tests and separate
14 adapter/five sample tests. Raw metadata/logs identify the exact checkout;
connector steps agree. All 222 sample lines retain the earlier transcript.

The new command consumer needs the current validated limit during message
handling. Reusing the existing immutable view avoids an application cache
that requires work refresh. ADR-0050 compares that cache, a common service
context and admission-bound versions before selecting dispatch-time policy.
The official Rust field-borrow/lifetime sources are recorded in the source
register. No upstream source code is reused.

## Implementation boundary

ApplicationMessageContext gains one optional borrowed configuration view.
Runtime work and message dispatch share the private split-field invocation;
the existing running-record validation and Failed commitment remain shared.
There is no new allocation, dependency, public type parameter, callback
signature or operation family. Lifecycle callbacks remain context-free.

The public-only consumer uses schema 1 plus a percent limit, bounded command
and decision messages, two inboxes and inline observation slots. Above-limit
commands return a rejected decision with callback success. An injected returned
error retains its typed owned source and selected cleanup boundary. Historical
consumer sources and ADR-0018's isolated experiment remain unchanged.

## Local commands and result

All of these commands complete successfully on the final source:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --test message_configuration
cargo test --locked --doc
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
git diff --check
```

RUSTDOCFLAGS is `-D warnings` for rustdoc. Seven focused tests, 355 workspace
tests and all doc tests pass, including the new negative borrowing example.
Local Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and Clippy 0.1.98 are unchanged.
Focused test-inclusive Clippy also passes. Existing consumers remain unchanged.

The histories cover a queued command using a replacement at dispatch, its
typed reply retaining the original revision after another replacement,
above-limit rejection as successful handling, absent versus empty configured
content, rejected activation, rollback/restart/fresh revision, work agreement,
live views across publication, saturation, original non-Copy error/source
retention, exact selected clearing of two deliveries, accepted peer effects
and opt-in event reporting. Empty/nonrunning/unknown dispatch suppresses the
consumer. Existing dispatch/work/event tests remain regression evidence.

Source review corrected a long assertion. Expanding it triggered the 60-line
Clippy gate; extracting its independent unknown-identity assertion restored
the gate without a waiver. Final format/check/Clippy/focused/doc/workspace
checks were rerun after that edit. Draft consumer enum/const inference errors
were corrected before the passing runs.

## Identical independent consumer

The guide recipe runs at
`C:/Users/drrsm/AppData/Local/Temp/rff-message-configuration-55e67033279c44559292a0db5fe84628`.
Cargo new uses `--lib --edition 2024 --vcs none`; cargo add selects only the
framework path dependency with `--offline`. With that absolute package path
substituted for `<consumer>`, these commands pass:

```text
cargo check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo test --manifest-path <consumer>/Cargo.toml --locked --offline --test message_configuration
cargo metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

All seven identical consumer tests pass. The earlier all-package test command
also passes one generated Cargo template test; it is not counted as framework
consumer evidence. The temporary summary initially expected seven total and
was corrected to distinguish that template test. No Cargo failure was hidden.
Metadata confirms one independent edition-2024 library workspace member, one
integration target, sole framework path dependency, two graph packages and
no framework dependencies. The final source is exactly 24,488 bytes/752 lines,
SHA256 `475303c88856018dde8940f22c95baf7d999c97b94d0e636ef8dfff0b286120e`.

## Borrowing and source/document review

An explicit rustc probe uses `--edition=2024 --crate-type lib`, the actual
framework rlib via `--extern`, its dependency directory via `-L`, `-D warnings`
and the ignored review directory for output. Returning configuration bytes
as a static slice fails with the intended lifetime diagnostic requiring the
callback lifetime to outlive static. Corrected callback-scoped borrowing and
an owned u64 revision return compile. These are language-shape checks; the
public consumer supplies runtime integration evidence.

Whole-tree review finds 65 Rust files/32,986 physical/1,675 comment-only lines,
zero width findings and three unchanged narrow expectations. Across 145 Markdown
files, 922 relative paths, 102 fragments and 314 exact test references resolve.
All 12 changed documents pass rendered content/structure inspection.
Generated ApplicationMessageContext rustdoc correctly presents the
new method, lifetime, absence/empty behavior and publication borrowing. These
checks do not claim browser pixel QA. Root and independent Codex accept the
complete 17-file source, consumer, guide, requirements, ADR and actual evidence
without findings at staged tree 68ee454b869f3cbd623627a8888737d4a4320dad.
Raw commands, hashes, metadata, borrowing diagnostics and temporary review
aids remain under ignored target/review-2026-11-30; no checker is adopted.

## Publication and hosted result

Implementation fd89f3d6c4fbe15da5c25b612236f35712503c5e matches the accepted
tree and reaches origin/main by ordinary fast-forward. Exact
[push run 46377541536](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46377541536),
job 141708502324, passes all 20 steps at the logged checkout. Raw metadata and
logs confirm 355 workspace tests, separate 14 adapter/five sample tests,
warnings-denied rustdoc and both whitespace checks. All 222 combined-sample
stdout lines match input. Connector step tuples agree with raw job metadata.
The CLI locates the push run because the connector commit lookup is PR-only.

Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100,
runner 2.338.2 and image 20261123.321.1 match input. Local tools remain
separately on 1.98.0; no new toolchain claim is inferred. Independent Codex
reviews exact hosted evidence and the evidence-only completion separately.
The completion commit receives exact hosted inspection; final results remain
in automation memory. Source, dependencies, lints and workflow are unchanged
by that documentation-only record. Stop after this one increment.

## Evidence limits

The handler applies current policy at dispatch. A command protocol needing
admission-time policy must carry and enforce it explicitly. Revisions are
table-local acceptance identifiers, not origin validation. Application-owned
copies retain old values. Callbacks and validators must return. Accepted
publication is enqueue only; failed callbacks do not retract peer effects.
This controlled consumer provides no retry, transaction, recovery, general
adoption, stable API, qualification or operational suitability evidence.

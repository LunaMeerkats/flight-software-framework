# Project state

## Current milestone

Stage 5 practical-library development. RFF-LIB-REQ-032 / ADR-0059 declares
Rust 1.98 as a conservative supported floor, with a separate Windows functional
CI job alongside the unchanged stable development baseline.

## Verified baseline

Input main d6999d1a0891664c5bf844a55b276513befd7e88 matches refreshed
origin/main; exact stable CI 48160752754/job 147812281596 passes twenty steps.
Input and post-manifest local locked Cargo checks pass 418 tests and
warnings-denied static/rustdoc checks on Rust/Cargo 1.98.0. Eighteen Python
tests and pinned quality pass. All 71 Rust sources and quality tools remain unchanged.
Four quickstart and four identical independent tests, check/Clippy/run/metadata
and seven matching stdout lines pass. Reviewed actionlint 1.7.12 accepts the
workflow. Published implementation 78199b90f48e1b38a563a5d8e701a3b713823cd5 passes
exact run 48408256480: floor job 148676404480 eleven steps/418 tests on 1.98.0;
stable job 148676404924 twenty steps/418 workspace and separate fourteen adapter/
five sample tests on 1.100.1. All 222 sample lines match input. Root/independent
Codex accepts implementation tree ed3f3824687e07ebd1a4f6cbc88ad4803f4bd12d;
accepted/committed patches match. Fifteen rendered docs, widths/links pass.

## Current architecture

One unpublished package retains synchronous lifecycle/work, bounded messaging,
clocks, schedules, events and validated configuration. No runtime/API/dependency
change. Cargo metadata now communicates the supported compiler prerequisite.
Stable owns formatting/Clippy; the floor checks package functionality.

## Work in progress

Implementation is complete; source/document/diff review and both exact hosted
jobs pass. The four-document evidence completion preserves source/workflow and
receives its own review and hosted inspection; final head/result is retained in
automation memory. No implementation remains. The
[decision](adr/0059-supported-rust-floor.md) and
[focused review](verification/RUST_SUPPORT_REVIEW.md) record policy and evidence.

## Highest risks and uncertainties

Only floor and observed stable on Windows are tested; intermediate versions
and other hosts are not individually verified. Stable and hosted images float.
A declared floor is not vendor bug-fix support or the earliest viable compiler.
Existing callbacks/I/O must return; output acceptance is not durable delivery.

## Important unresolved decisions

Dynamic agendas, schedule cancellation, broader orchestration and persistence
remain undecided. Release, platform, security and other consequential decisions
retain their gates. Future compiler-floor changes need a concrete recorded need.

## Most likely next task

Assess one concrete consumer capability/error/resource gap. Preserve the
supported floor when evolving APIs; avoid runner/recovery machinery without need.

## Latest run

2026-12-10. Selected a missing downstream compiler prerequisite. Local floor,
independent-consumer, source/document and exact hosted verification pass.
Stop after this one coherent increment; completion evidence retains its own
exact checks.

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
workflow. Exact hosted two-job acceptance remains pending publication.

## Current architecture

One unpublished package retains synchronous lifecycle/work, bounded messaging,
clocks, schedules, events and validated configuration. No runtime/API/dependency
change. Cargo metadata now communicates the supported compiler prerequisite.
Stable owns formatting/Clippy; the floor checks package functionality.

## Work in progress

Source/document/diff review passes without findings. Ordinary-push main and
inspect both jobs at the exact revision before recording completion. The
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

2026-12-10. Selected a missing downstream compiler prerequisite. Local floor
and independent-consumer verification pass; final review/publication/hosted
results remain to be recorded before stopping after this increment.

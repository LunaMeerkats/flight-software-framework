# Project state

## Current milestone

Stage 5 practical-library development. RFF-LIB-REQ-033 / ADR-0060 adds explicit
disposal of one pending finite agenda head independently of its due time.
A host can abandon disabled-application work while retaining later healthy
entries, their order and their original due times.

## Verified baseline

Input main 56e6e7e4b582751fca02d2850e5575b7cde41ef1 matches refreshed
origin/main. Exact input run 48409038488 passes stable job 148679228163
(twenty steps) and floor job 148679228839 (eleven steps), both with 418 tests.
Local locked Cargo checks pass 418 tests and warnings-denied Clippy/rustdoc
on Rust/Cargo 1.98.0. Eighteen Python tests and pinned quality pass.
The input width/link audit finds no issues; existing policies remain unchanged.
Post-change locked checks pass 422 tests, eighteen tool tests and pinned quality.
Four identical independent tests/check/Clippy, the complete guide fragment and
metadata/source identity pass on named Rust 1.98.0. Root and independent Codex
source/design review find no actionable issue.
Published implementation 70a37e2c8c0260ae91ff85ef54325303c3d96730 passes exact
run 48666922554: floor job 149582409988 eleven steps/422 tests; stable job
149582410160 twenty steps/422 workspace and separate fourteen adapter/five
sample tests. All 222 sample lines equal input. Both exact checkouts/logs pass.

## Current architecture

One unpublished package retains synchronous lifecycle/work, bounded messaging,
clocks, schedules, events and validated configuration. WorkSchedule disposal
advances the same cursor used by polling and both execution paths. No callback,
clock, new allocation or runtime/lifecycle access is added to disposal.
Rust 1.98 remains the supported floor; stable retains development-tool policy.

## Work in progress

Implementation and local verification are complete through both owners. The
[decision](adr/0060-finite-head-disposal.md),
[guide](FINITE_WORK_DISPOSAL.md) and
[focused review](verification/FINITE_WORK_DISPOSAL_REVIEW.md) record scope and
actual evidence. Source/document/diff review and both exact implementation jobs
pass. This source-preserving evidence completion receives its own document/diff
review and exact published-head inspection; final head/result remains in
automation memory. No implementation remains.

## Highest risks and uncertainties

Disposal is final: a host can abandon the wrong head. It cannot retract already
released work, undo application effects or reclaim agenda storage. Peer due times
do not change. Application/clock origins remain caller-scoped. Callbacks/I/O must
return; output acceptance is not durable delivery. Only Windows floor/stable
jobs establish the current compiler support evidence.

## Important unresolved decisions

Bulk/indexed cancellation, dynamic agendas, broader orchestration and persistence
remain undecided. Release, platform, security and other consequential decisions
retain their gates. Future compiler-floor changes need a concrete recorded need.

## Most likely next task

Assess a concrete consumer capability/error/resource need after this one-item
operation. Do not infer a general cancellation or runner requirement from it.

## Latest run

2026-12-11. Explicit finite head disposal passes focused/independent, full local
and exact hosted verification. Stop after this one coherent verified increment;
the source-preserving evidence completion retains its own exact checks.

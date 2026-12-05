# Project state

## Current milestone

Stage 5 practical-library development. RFF-LIB-REQ-031 revision 1 / ADR-0057
let a finite host release one due item and explicitly select the existing work
failure-reporting operation. Both ordinary scheduled execution paths share the
same release decision and preserve their owner contracts.

## Verified baseline

Clean input main c828be19b446c2add1b5193690d7dcded354a09c matches
fetched/live origin. Locked input Cargo checks/399 tests, warnings-denied
rustdoc, eighteen Python tool tests, pinned quality report and whitespace pass.
Exact input hosted run 47343705775/job 145077798592 passes all twenty steps,
separate adapter/sample checks and the 222-line sample.
Final local checks pass 407 Cargo tests, eight focused and identical independent
tests, the complete guide fragment, eighteen tool tests and pinned quality.
Local Rust/Cargo 1.98.0/Python 3.14.5 remain separate from hosted 1.100.1.
Implementation c145afd72b4a0d3dbce8862a328be9430f87ea44 is published and
passes exact hosted run 47583501432/job 145873113396: all twenty steps, 407
workspace tests, separate fourteen adapter/five sample tests and unchanged
222-line stdout. Hosted tools/runner match input; actual image 20261129.326.1
differs from input 20261123.321.1 and is recorded without an equality claim.

## Current architecture

One unpublished package retains synchronous lifecycle/work, bounded messaging,
clocks, schedules, events and validated configuration. WorkSchedule::poll
consumes one due item without invoking an owner. Existing execution shares
that decision; explicit hosts can select reporting and retain release context
beside its exact result. Event time remains a later post-cleanup observation.

## Work in progress

No implementation remains. Root and independent Codex accept the complete
implementation and evidence without findings. Exact implementation hosted
inspection passes. This source-preserving completion receives separate document/
diff and exact hosted review; final results remain in automation memory.
The [focused review](verification/FINITE_WORK_RELEASE_REVIEW.md) records actual
commands, independent source/metadata and evidence boundaries.

## Highest risks and uncertainties

- Release is final without invocation. Hosts own bounded retention/disposal.
- One rejected-event slot covers one failure role; further roles need a bound.
- Origins remain caller-scoped; clocks/callbacks must return. A released item
  reserves no lifecycle state. Quality metrics remain review signals.

## Important unresolved decisions

Dynamic agendas, cancellation, broader orchestration, MSRV and persistence
remain undecided. Release, platform, security and other consequential decisions
retain their separate gates.

## Most likely next task

Reassess practical consumer setup and error/resource documentation before more
wrappers or schedule machinery. Select a demonstrated gap rather than symmetry.

## Latest run

2026-12-06. Finite release and both owners' reporting composition pass the full
local baseline, independent histories and guide fragment. Published implementation
passes all twenty exact hosted steps. Stop after this increment; release alone
establishes no execution, delivery or adoption claim.

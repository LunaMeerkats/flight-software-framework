# Project state

## Current milestone

Stage 5 practical-library development. The consumer resource reference completes
existing RFF-LIB-REQ-001 setup/resource guidance under ADR-0025. It connects logical
bounds, setup errors and caller-owned retention across supported services.
Executable behavior and API contracts are unchanged.

## Verified baseline

Clean input main fc3465c1f72e0c8edea5ebe461ca20f350d0784e matches refreshed
origin/main. Locked Cargo baseline passes 407 tests, static checks and
warnings-denied rustdoc; eighteen Python tests and pinned quality pass.
Exact input CI 47583861740/job 145874244488 passes all twenty configured steps.
Quickstart and composition each pass four focused and identical independent
tests, independent check/Clippy/run/metadata and exact source/stdout equality.
Local Rust/Cargo 1.98.0/Python 3.14.5 remain separate from hosted 1.100.1.
Published implementation 5f1088924c303e1cfeadb33355843b1542b26a64 passes exact
CI 47771247800/job 146467992385: all twenty steps, 407 workspace tests, separate
fourteen adapter/five sample tests and 222 sample lines equal input. Connector
and raw checks agree; hosted tools/runner/image match input.

## Current architecture

One unpublished package retains synchronous lifecycle/work, bounded messaging,
clocks, schedules, events and validated configuration. Queues reserve storage
during setup; broadcast creates a separate outcome report. Finite agenda
consumption retains its allocation. Applications, errors, host outputs and retry
slots need their own bounds. The reference describes existing ownership.

## Work in progress

No implementation remains. The [resource guide](RESOURCE_BOUNDS.md) and
[focused review](verification/RESOURCE_BOUNDS_REVIEW.md) pass source, independent
consumer, link, rendered-content and complete diff review without findings.
Root and independent Codex accept implementation tree
4b1d20039d96409a9d92c17b06c68a7717ffd208 and exact published CI without findings.
This source-preserving evidence completion receives separate document/diff and
exact hosted review; final results remain in automation memory.

## Highest risks and uncertainties

- Queue bounds do not establish a whole-process, stack or duration budget.
- Callbacks, equality, validators, clocks, errors and writers have their own effects.
- Origins remain caller-scoped; clocks/callbacks must return. Release establishes
  no invocation, and accepted queue copies establish no delivery guarantee.

## Important unresolved decisions

Dynamic agendas, cancellation, broader orchestration, MSRV and persistence
remain undecided. Release, platform, security and other consequential decisions
retain their separate gates.

## Most likely next task

Reassess a concrete command/error-handling composition that is still awkward
through public APIs. Choose a bounded capability or usability change from that
evidence; do not add wrappers, model machinery or documentation by symmetry.

## Latest run

2026-12-07. Consolidated resource/setup contracts with an existing composition
inventory and explicit evidence limits. Executable source, requirements and
regression tests remain unchanged. Published implementation passes all twenty
exact hosted steps. Stop after this one documentation increment.

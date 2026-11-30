# Project state

Last updated: **2026-11-30**

## Current milestone

Stage 5 practical library use under ADR-0025. RFF-LIB-REQ-025 revision 1
and ADR-0050 give message handlers optional immutable dispatch-time
configuration. Reviewed host v0.1 remains the regression baseline. Package
0.0.0 is unpublished and its APIs remain provisional.

## Verified baseline

- Clean input f6fca8c949c411817e67ac81dbd1e98149a3b15a matches refreshed
  and live origin/main. Exact input run 46148968742 passes all 20 steps,
  347 workspace tests and separate host checks.
- Locked input local baseline passes 347 tests. Final format/check/Clippy,
  355 workspace tests, warnings-denied rustdoc and whitespace pass.
- Seven focused and seven identical independent consumer tests pass.
  Metadata confirms one separate workspace and sole framework path dependency;
  exact bytes/SHA256 match. Borrow escape fails for the intended lifetime;
  callback-scoped and copied-revision counterparts compile.
- Local Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and Clippy 0.1.98 are
  unchanged. Input hosted tools are Rust/Cargo 1.100.1, rustfmt
  1.11.0-stable, Clippy 0.1.100, runner 2.338.2 and image 20261123.321.1.
- Implementation fd89f3d6c4fbe15da5c25b612236f35712503c5e is published
  by ordinary fast-forward. Exact run 46377541536/job 141708502324 passes
  all 20 steps, 355 workspace tests and separate host checks. All 222 sample
  lines match input. Hosted tools, runner and image match input.

## Current architecture

One unpublished package owns synchronous lifecycle/work, bounded messaging,
manual/host elapsed time, schedules, events and optional validated configuration.
Work and message dispatch share a private immutable configuration borrow.
The existing message context can publish while the view remains borrowed.
Replacement/rollback require exclusive owner access between callbacks.
Queued messages do not bind a configuration revision. Lifecycle callbacks
remain context-free; no dependency, allocation or callback family is added.

## Work in progress

No implementation remains. Local and independent checks pass. The
[focused review](verification/MESSAGE_CONFIGURATION_REVIEW.md) records the
consumer, complete root/independent source/document/diff acceptance and exact
implementation hosted evidence. This evidence-only completion receives its
own document/diff review and exact hosted inspection; final results remain
in automation memory. Stop at this increment.

## Highest risks and uncertainties

- A queued command can see newer policy at dispatch. Admission-time binding
  needs an explicit mission protocol and retention policy.
- Application-owned copies retain old values. Revisions and application
  identities do not validate their origin.
- Callbacks/validators must return. Failure can retain application effects and
  accepted peer messages; configuration visibility adds no rollback/recovery.

## Important unresolved decisions

MSRV and external interchange/persistence remain undecided. Release, platform,
security, major API freeze and other consequential decisions retain gates.

## Most likely next task

Assess a concrete command-driven configuration request staged for explicit
host activation between callbacks before adding mutable context services.

## Latest run

2026-11-30. Dispatch-time configuration and a bounded public command consumer
pass 355 local workspace tests, seven independent consumer tests and borrowing
probes. Complete source/document review, publication and exact implementation
CI pass. No dependency, lint or workflow change is needed.

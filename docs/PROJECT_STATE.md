# Project state

## Current milestone

Stage 5 practical-library development. The [composition host](COMPOSING_APPLICATIONS.md#try-your-own-commands)
accepts a finite sequence of percentages under RFF-LIB-REQ-002 revision 3
and [ADR-0067](adr/0067-composition-admission.md). Intake pauses when the
relay fills, while dispatch and output collection continue.

## Verified baseline

Input main 98001adfe6929fb1fa915a738d83698706c71ff8 matched origin/main.
[Windows run 50302671320](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50302671320)
passed 466 tests on each toolchain. Local locked checks now pass 471
including all 466. Formatting, all-target checking, Clippy, warnings-denied
rustdoc, 18 Python tests and pinned quality pass with Rust/Cargo 1.98.0
and Python 3.14.5. The [review](verification/COMPOSITION_REVIEW.md#command-admission--2026-12-20)
records 15 matching independent tests and 18 paired executable cases.
Implementation 300a3a632d9ec0e1e74bfc8ece18fb7deafbe028 passed both
jobs in [Windows run 50491923463](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50491923463).
Each matched all 471 local tests. Stable reproduced all 222 host sample
lines. Python checks remain local.

## Current architecture

One unpublished package owns synchronous lifecycle and work, bounded messaging,
clocks, finite and periodic schedules, events and validated configuration.
The serial example checks the relay's pending count against its fixed
capacity before pulling a value. Each turn then dispatches one message or
drains one output. Both strict application callbacks remain unchanged.

## Work in progress

Command admission is complete. The nightly report records the separate
Windows results for the evidence commit.

## Highest risks and uncertainties

A bad argument can arrive after earlier commands have advanced. The driver
drops remaining work on error. A writer can accept a prefix. One host owns
this fixed route and must keep draining it. Inspection reserves no space.

## Important unresolved decisions

Finishing queued work after invalid input, multiple subscribers and reliable
output need explicit policies. Release, platform and security gates remain.

## Most likely next task

Compare the admission checks here and in the [recorder relay](INBOX_INSPECTION.md#keep-relay-input-queued-under-backpressure).
Assess whether a single query for free slots would simplify both callers
while keeping lifecycle and retry choices with the host. Revisit
[ADR-0065](adr/0065-relay-backpressure.md) only with a concrete benefit.

## Latest run

2026-12-20. Codex verified intake pauses and ordered output with caller
input. No library API, dependency, lint or workflow changes.

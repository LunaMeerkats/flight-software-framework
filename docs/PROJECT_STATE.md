# Project state

## Current milestone

Stage 5 practical-library development. RFF-LIB-REQ-036 revision 2 /
[ADR-0065](adr/0065-relay-backpressure.md) lets the
[two-channel host](INBOX_INSPECTION.md#keep-relay-input-queued-under-backpressure)
keep a relay sample queued when the recorder cannot accept it.

## Verified baseline

Input main 1588c9ffd2f009c6f84b5138f6a0f143b9378204 matched origin/main.
Both Windows jobs in [run 49805666063](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/49805666063)
passed 455 tests. Local locked checks pass 460 tests after the change.
Format, all-target check, Clippy, warnings-denied rustdoc, 18 Python tests
and pinned quality pass on Rust/Cargo 1.98.0 and Python 3.14.5. The
[focused review](verification/INBOX_INSPECTION_REVIEW.md#relay-backpressure--2026-12-18)
records all 11 independent consumer tests, source identity, borrow probes
and the local environment adjustments.

## Current architecture

One unpublished package owns synchronous lifecycle and work, bounded messaging,
clocks, finite and periodic schedules, events and validated configuration.
The serial host inspects the queued input and the fixed peer's lifecycle and
inbox capacity before forwarding. The recorder checks its own output slots
when selected. Neither the library nor the callback contract changes.

## Work in progress

Local implementation and consumer checks are complete. Hosted results
are specific to each published revision.

## Highest risks and uncertainties

The relay can remain full indefinitely. The host must select recorder turns
and drain outputs. A failed recorder is terminal. Stopping the relay abandons
its queued input, and stopping the recorder can discard an accepted copy.
The observations reserve nothing. Application IDs remain caller-scoped.

## Important unresolved decisions

Multiple destinations, self-publication, scheduling fairness and processing
acknowledgements need their own policies. Release, platform and security
decisions retain their separate gates.

## Most likely next task

Assess whether the runnable application composition example needs a
backpressure-aware path alongside its deliberate partial-delivery failure
case. Check its broadcast topology before applying a single-peer policy.

## Latest run

2026-12-18. Codex reproduced both rejection paths and verified relay waits,
ordered resume, terminal destination handling and explicit abandonment.

# Project state

## Current milestone

Stage 5 practical-library development. RFF-LIB-REQ-036 revision 1 /
[ADR-0064](adr/0064-shared-inbox-head.md) gives hosts a shared view of
the oldest queued message before they decide to dispatch.

## Verified baseline

Input main f7bf4a6a167204b40927e054f73ec4aa7e741b0f matched refreshed
origin/main and passed both Windows jobs in run 49548221343. The local
locked baseline passes 446 tests before and 455 after the change. Format,
all-target check, Clippy, warnings-denied rustdoc, 18 Python tests and
pinned quality pass on Rust/Cargo 1.98.0 and Python 3.14.5. The
[focused review](verification/INBOX_INSPECTION_REVIEW.md) records the
independent package, six tests, source identity and compiler diagnostics.
Published implementation 0f552039570a7e01765ced07fbe8dc1abd2c1d7a
passed [run 49805180233](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/49805180233).
Both Windows jobs passed 455 tests and warnings-denied rustdoc. Stable also
passed the separate adapter and sample tests and reproduced all 222 sample
lines. Python quality checks remain local.

## Current architecture

One unpublished package owns synchronous lifecycle and work, bounded messaging,
clocks, finite and periodic schedules, events and validated configuration.
MessageBus lends the current FIFO head through `inbox_front`. MessagingRuntime
delegates to the same query and retains control of delivery through dispatch.
The [recorder](INBOX_INSPECTION.md) checks the output required by the head
without duplicating the inbox. No existing consumer or callback API changes.

## Work in progress

No open implementation work for this requirement. The evidence record
changes only documentation. Its own hosted result is tracked separately
in the nightly report.

## Highest risks and uncertainties

Deferring a head blocks its whole inbox. Copies can become stale and outlive
cleanup. Hosts must scope IDs to their issuer. Callbacks must return. The
relay fixture treats rejected forwarding as terminal. Queue capacity alone
does not bound the memory or time used by a host.

## Important unresolved decisions

Reservations, concurrent dispatch, durable results and scheduling policy
need separate consumer contracts. Release, platform and security decisions
retain their separate gates.

## Most likely next task

Assess whether a producer can defer a relay turn before consuming its input
when the recorder is full or stopped, using existing public queries first.

## Latest run

2026-12-17. Codex reviewed, published and verified shared inbox inspection
with a two-channel consumer. All earlier workspace tests passed.

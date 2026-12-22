# Project state

## Current milestone

Stage 5 practical-library development. Two new command-session histories
verify RFF-LIB-REQ-014 revision 1 and [ADR-0039](adr/0039-runnable-command-session.md)
when a subscriber becomes unavailable during a pending reply.

## Verified baseline

Input main `982d756de8301c3d80b8445c3de97dc22eebca1d` matched origin.
[Windows run 50807309960](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50807309960)
passed both jobs. Locked local checks passed all 480 tests, formatting,
checking, Clippy, warnings-denied rustdoc, 18 Python tests and pinned
quality. The [review](verification/COMMAND_SESSION_REVIEW.md#pending-replies--2026-12-23)
records identical independent execution and regression sensitivity.

## Current architecture

One unpublished package owns synchronous lifecycle and work, bounded messaging,
clocks, finite and periodic schedules, events and validated configuration.
The [command host](COMMAND_SESSION.md#decide-whether-to-retry-or-cancel)
selects Retry or Cancel. The producer retains one operation and two
enqueue flags. A pending result gates producer dispatch.

## Work in progress

The command-session review is complete at
`234102279e0170649952d01adf1004133f96d0f0`. Both jobs passed in
[Windows run 51064448369](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/51064448369).
The nightly report records the separate documentation run.

## Highest risks and uncertainties

A failed subscriber stays in the routing set. Later operations can each
require cancellation. A cleared accepted reply can go unprocessed.
The file driver exits on errors.

## Important unresolved decisions

Changing membership or requiring processing acknowledgements would need
a separate policy. Release, platform and security decisions remain separate.

## Most likely next task

Check whether a host can identify the pending operation and outstanding
destinations after draining the last result and restarting the producer.
Assess the existing shared application lookup before adding an API.

## Latest run

2026-12-23. Codex verified cancellation after failure and retry after
restart without changing the library or executable behavior.

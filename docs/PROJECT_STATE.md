# Project state

## Current milestone

Stage 5 practical-library development. RFF-LIB-REQ-034 revision 2 and
[ADR-0061](adr/0061-work-output-fanout.md) let a serial host take an
incomplete fan-out after terminal subscriber failure.

## Verified baseline

Input main `7955b66c740e14ae0166f9a947487cbfcfa7f008` matched origin.
[Windows run 50629383703](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50629383703)
passed 475 tests per job. Local locked checks passed all 478 tests,
formatting, checking, Clippy, warnings-denied rustdoc, 18 Python tests
and pinned quality. The [review](verification/WORK_OUTPUT_FANOUT_REVIEW.md#terminal-failures--2026-12-22)
records independent package and fault evidence.

## Current architecture

One unpublished package owns synchronous lifecycle and work, bounded messaging,
clocks, finite and periodic schedules, events and validated configuration.
The [two-subscriber consumer](WORK_OUTPUT_FANOUT.md) keeps one host
record and two enqueue flags. A separate turn returns that record and
both flags only when all outstanding subscribers have failed. Normal
transfer still clears the slot after both accept.

## Work in progress

Implementation `ae6a4433f1e5cad079f19e8bd8479581259ff7ee` passed both
jobs in [Windows run 50806923491](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50806923491).
The consumer change is complete. The nightly report records the
separate documentation run.

## Highest risks and uncertainties

A stopped or full peer can still stall production. Enqueue history
survives later cleanup and cannot prove processing. A failed subscriber
remains a target for subsequent records.

## Important unresolved decisions

Hosts must bound any incomplete results they retain. No framework retry
or recovery service is implied. Release, platform and security decisions
remain separate.

## Most likely next task

Check the [command session](COMMAND_SESSION.md) for the same distinction
between a stopped subscriber and a terminally failed one while a reply
is outstanding. Verify existing cancellation behavior before changing it.

## Latest run

2026-12-22. Codex verified both failure orders, two failed
subscribers, peer cleanup and later production. The library API is unchanged.

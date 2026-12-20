# Project state

## Current milestone

Stage 5 practical-library development. [RFF-LIB-REQ-037](REQUIREMENTS.md#rff-lib-req-037--inspect-inbox-fullness)
and [ADR-0068](adr/0068-inbox-fullness.md) give two consumers a shared
check for a full inbox.

## Verified baseline

Input main `0c520d4f90f35f4eabc823ced604441de0109d86` matched origin/main.
[Windows run 50492112463](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50492112463)
passed all 471 input tests on both toolchains. Local locked checks now
pass 475 including those 471. Formatting, all-target checking, Clippy,
warnings-denied rustdoc, 18 Python tests and pinned quality pass with
Rust/Cargo 1.98.0 and Python 3.14.5. The
[review](verification/INBOX_INSPECTION_REVIEW.md#inbox-fullness--2026-12-21)
covers the independent packages and both finite history tests.
Implementation `f92d23c746eafd88b6ccc7a8cf8d5a58430b2845` passed both
jobs in [Windows run 50629147299](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50629147299).
Each job matched all 475 local tests. Stable reproduced the 222 host
sample lines. The Python checks run locally.

## Current architecture

One unpublished package owns synchronous lifecycle and work, bounded messaging,
clocks, finite and periodic schedules, events and validated configuration.
MessageBus and MessagingRuntime expose `is_inbox_full(id)` through the
same limit check as enqueue. The [recorder relay](INBOX_INSPECTION.md)
checks state before forwarding. The [command driver](COMPOSING_APPLICATIONS.md#try-your-own-commands)
waits before taking its next argument. Both handle publication outcomes.

## Work in progress

The shared limit check is complete. The nightly report records separate
Windows results for the documentation commit.

## Highest risks and uncertainties

A free slot can disappear before a send. Stopped or failed applications
reject delivery even when empty. Blocking on a full self-addressed inbox
can prevent the very dispatch that would free space.

## Important unresolved decisions

Multi-subscriber progress and the disposition of retained records depend
on host policy. Release, platform and security decisions remain separate.

## Most likely next task

Assess the [two-subscriber work consumer](WORK_OUTPUT_FANOUT.md) when one
target fails before accepting a retained record. Distinguish temporary
backpressure from terminal failure and preserve the other target's
acceptance history.

## Latest run

2026-12-21. Codex verified inbox fullness across both owners and consumers.
All three composition transcripts are unchanged. No dependency, lint or
workflow changes.

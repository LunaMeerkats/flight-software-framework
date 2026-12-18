# Project state

## Current milestone

Stage 5 practical-library development. The
[composition burst](COMPOSING_APPLICATIONS.md#run-a-burst-without-losing-queued-commands)
implements RFF-LIB-REQ-002 revision 2 under
[ADR-0066](adr/0066-composition-burst.md). A host can keep both applications
running when all three message slots and the host output slot fill.

## Verified baseline

Input main 9373cee203b7222ef7827039116a54c1b382dd6f matched origin/main.
Both Windows jobs in [run 50061890261](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50061890261)
passed 460 workspace tests. Local locked checks now pass 466 including
all 460 input tests. Formatting, all-target check, Clippy, warnings-denied
rustdoc, 18 Python tests and pinned quality pass with Rust/Cargo 1.98.0
and Python 3.14.5. The [review](verification/COMPOSITION_REVIEW.md#composition-burst--2026-12-19)
records ten matching independent tests, two transcripts and argument checks.
Implementation fc81c84990b596e2a24d2459d261570c70acb4fa passed both
Windows jobs in [run 50302333395](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50302333395).
Each matched all 466 local tests. Stable also retained all 222 host sample
lines. Python quality checks remain local.

## Current architecture

One unpublished package owns synchronous lifecycle and work, bounded messaging,
clocks, finite and periodic schedules, events and validated configuration.
The optional composition host selects one relay callback, sink callback
or output drain per turn. The framework and strict callbacks are unchanged.

## Work in progress

The burst work is complete. The nightly report records the separate
hosted results for the documentation commit.

## Highest risks and uncertainties

One serial host relies on a single fixed subscriber. A missed drain can
stall both applications and delay validation. Callback errors remain
terminal. Stop can clear accepted messages. A trace error can leave only
a prefix after the application state has advanced.

## Important unresolved decisions

Longer streams need an explicit admission policy. Multiple subscribers,
fairness and recoverable output remain separate decisions. Release,
platform and security gates remain unchanged.

## Most likely next task

Assess how a host should pause command admission before reading a fifth
value while both relay slots are occupied. Check the existing command
session's input staging policy before adding any new storage or API.

## Latest run

2026-12-19. Codex verified the twelve-turn burst and retained the default
run and direct failure cases. No dependency, runtime or workflow changes.

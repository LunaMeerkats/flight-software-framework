# Project state

## Current milestone

Stage 5 practical-library development. Command outcome guidance supports existing
RFF-LIB-REQ-001 typed-error integration under ADR-0025. It connects expected
negative decisions with successful callbacks, terminal returned errors and
bounded feedback ownership. Executable behavior and API contracts are unchanged.

## Verified baseline

Clean input main cf7ee373b67484319238ec1908da1c9623d04e4a matches refreshed
origin/main. Exact input CI 47771882625/job 146470016265 passes all twenty steps.
Locked input and post-edit Cargo baselines pass 407 tests, static checks and
warnings-denied rustdoc. Eighteen Python tests pass. Focused nine doctests,
seven message-configuration and 24 command-session tests pass.
Quickstart and composition each pass four focused and identical independent
tests, independent check/Clippy/run/metadata and exact source/stdout equality.
Local Rust/Cargo 1.98.0/Python 3.14.5 remain separate from hosted 1.100.1.
The pinned quality gate passes with unchanged body metrics, advisory signals and
hotspots. Only dispatch rustdoc changes; source widths and existing expectations
pass. Twelve implementation documents pass rendered-content/structure inspection;
all relative links, fragments and traceability references resolve. Published
implementation 170388cb810781b473d8127e80734234723fbff2 passes exact
CI 47829981743/job 146666025363: all twenty steps, 407 workspace tests, separate
fourteen adapter/five sample tests and 222 sample lines equal input. Raw and
connector inspections agree; hosted tools/runner/image match input.

## Current architecture

One unpublished package retains synchronous lifecycle/work, bounded messaging,
clocks, schedules, events and validated configuration. Enqueue acceptance,
successful callback, mission decision and writer acceptance are separate
observations. Existing consumers compose negative results and explicit finite
feedback gates without a new framework error classification or retry service.

## Work in progress

No implementation remains. The [command outcome guide](COMMAND_OUTCOMES.md),
entry links and public dispatch rustdoc clarify existing policies. The
[focused review](verification/COMMAND_OUTCOMES_REVIEW.md) records sources, checks,
regression mappings and root/independent Codex acceptance of tree
8d487118e34691a967b49b835a3a59422ba3031b. Its implementation has exact hosted
verification. This evidence completion receives separate document/diff and exact
hosted inspection; final results remain in automation memory.

## Highest risks and uncertainties

- Callback success alone does not establish command acceptance or reply delivery.
- Callbacks can retain effects before returning errors; peer effects are not undone.
- Saved commands, results, events and byte cursors need deliberate bounds and gates.
- Origins remain caller-scoped; clocks/callbacks/writers must return.

## Important unresolved decisions

Dynamic agendas, schedule cancellation, broader orchestration, MSRV and persistence
remain undecided. Release, platform, security and other consequential decisions
retain their gates.

## Most likely next task

Assess a command host using actual finite host input rather than only fixed
in-process scenarios. Establish a concrete ingress/output and error-policy need
before extending a runnable consumer or adding APIs; retain its finite bounds.

## Latest run

2026-12-08. Selected command outcome/error-policy discoverability after source
assessments found existing APIs sufficient and no command-consumer correctness
defect. Preserved executable source and existing contracts; local, identical
independent-consumer and exact implementation CI checks pass. Complete source/
document/diff review accepts the bounded guidance. Stop after this one increment.

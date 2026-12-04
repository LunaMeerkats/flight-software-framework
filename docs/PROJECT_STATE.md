# Project state

## Current milestone

Stage 5 practical-library development. RFF-LIB-REQ-029 revision 1 / ADR-0055
select opt-in returned-start failure events through both runtime owners.
A public-only partial-start host composes primary diagnostics with separate
reverse cleanup using bounded records.

## Verified baseline

Clean input main 62f9d61e7e6f69fac849d4d27bbd6caa80853f3a matches
refreshed/live origin/main. Locked input format/check/Clippy, 384 workspace
tests, warnings-denied rustdoc, eighteen tool tests, pinned quality report and
whitespace pass. Exact input hosted run 46952673677/job 143718132716 passes
all 20 steps, separate adapter/sample tests and the 222-line sample.
Local Rust/Cargo 1.98.0 and Python 3.14.5 remain separate from hosted 1.100.1.
The final local baseline passes 393 workspace tests, nine focused and identical
independent tests, eighteen tool tests and the pinned quality report. Width,
relative links and rendered content/structure checks pass.
Implementation e38ef745ec7622e18848c398deeec3d32a7242f7 is published and
passes exact hosted run 47282747934/job 144872053809: all 20 steps, 393
workspace tests, separate 14 adapter/five sample tests and unchanged 222-line
sample. Hosted tools/runner/image match input.

## Current architecture

One unpublished package retains synchronous lifecycle/work, bounded messaging,
clocks, schedules, events and validated configuration. Optional start reporting
delegates through each ordinary owner before reading time or offering an event.
Typed start errors, exact admission outcomes and messaging cleanup counts stay
owned by the caller. Ordinary start/restart and existing consumers are unchanged.

## Work in progress

No implementation remains. Root and independent Codex accept complete source/
diff and exact implementation hosted evidence without findings. This evidence-
only completion receives separate document/diff and exact hosted inspection;
final results remain in automation memory. The
[focused review](verification/START_FAILURE_EVENTS_REVIEW.md) retains actual
commands, independent source evidence and limitations.

## Highest risks and uncertainties

- Failed starts can retain application effects. Diagnostics do not compensate
  or clean up the failed application; ordinary Failed remains terminal.
- Event saturation needs explicit bounded host retention/retry. Multiple
  reporting roles cannot assume one shared rejected-event slot is sufficient.
- Callbacks and clocks must return; identity and clock domains remain local.
- Quality measurements remain tool-defined review signals.

## Important unresolved decisions

Restart diagnostics, generic lifecycle orchestration, MSRV and persistence
remain undecided. Release, platform, security and other consequential decisions
retain their separate gates.

## Most likely next task

Reassess concrete consumer friction after this startup increment. Do not extend
restart reporting or generic orchestration solely for API symmetry.

## Latest run

2026-12-04. Both owners' startup diagnostics and bounded partial-start cleanup
composition pass local and independent verification. Source/diff review finds
no actionable defect. The published implementation passes all 20 exact hosted
steps. Stop after this startup increment; no operational or adoption claim.

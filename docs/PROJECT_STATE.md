# Project state

## Current milestone

Stage 5 practical-library development. RFF-LIB-REQ-027 revision 1 / ADR-0053
add immutable host configuration inspection through both runtime owners.
The previously completed quality tools remain the local review baseline.

## Verified baseline

Input main 16cc7fb63ccb701f1fdf7769cbe02d8a25f72f2c matches refreshed
origin and passes exact hosted run 46536011775. Final locked local format,
check, Clippy, 375 workspace tests and warnings-denied rustdoc pass. Six focused
and identical independent-consumer tests, nine doctests, eighteen quality-tool
tests and the pinned report pass. Inspected negative borrowing probes reject
with E0502; corrected counterparts and the standalone guide snippet compile.
Exact evidence is in the [focused review](verification/HOST_CONFIGURATION_REVIEW.md).

## Current architecture

One unpublished package retains synchronous lifecycle/work, bounded messaging,
clocks, schedules, events and validated configuration. Runtime and
MessagingRuntime now lend the existing immutable configuration view to the
host without callbacks or validators. A shared private constructor maps the
same active snapshot for host/work/message use. Live borrows prevent exclusive
owner mutation. No dependency, mutable table access or activation policy is added.

## Work in progress

Implementation and local/independent checks are complete. Root and independent
Codex source/diff review find no unresolved issues. Final record prose receives
link/render/diff review before the authorized main push. Exact hosted CI remains
separate until publication; final publication results will be recorded.

## Highest risks and uncertainties

- Revisions identify table-local acceptance, and rollback restores an older
  revision. Equality does not prove the absence of intervening changes.
- Copied host observations do not refresh. Live borrowed bytes require exclusive
  owner operations to wait until the last use.
- Quality estimates remain tool-defined review signals; macro expansion and
  human comprehension remain outside those measurements.

## Important unresolved decisions

Conditional activation, MSRV and external interchange/persistence remain
undecided. Release, platform, security, major API freeze and other consequential
decisions retain their separate gates.

## Most likely next task

Assess whether a serial command consumer needs explicit stale-request handling,
including what replacement followed by rollback should mean. Preserve the
existing unconditional activation policy unless a new requirement justifies it.

## Latest run

2026-12-02. Immutable host configuration access is implemented with six new
public-consumer tests and positive/negative borrowing evidence. Full local and
independent verification passes. Publication/hosted results are recorded after
inspection; no operational, compatibility or general adoption claim is made.

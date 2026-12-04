# ADR-0056: Inspect finite scheduled work before execution

- Status: Accepted; implementation and verification recorded separately
- Date: 2026-12-05
- Scope: Read-only observation of the next WorkSchedule item

## Context

A serial host can gate a producer's work while its bounded output remains
occupied. For a finite WorkSchedule, that decision needs the next application
before invoking run_next_scheduled_work. A host may also need the release time
to plan its next wait. The existing public surface exposes only remaining and
is_complete; Waiting supplies the item only after reading a clock. A due call
consumes work and can invoke an application, so it cannot be an inspection
operation. Duplicating the immutable agenda and its cursor adds bookkeeping
that can diverge after lifecycle rejection or returned work failure.

PeriodicWork already exposes next_scheduled_work for the same host planning
boundary. RFF-LIB-REQ-030 revision 1 records this finite consumer need before
implementation. This is a repository-source assessment, not adoption evidence.

## Decision

Add WorkSchedule::next_scheduled_work returning `Option<ScheduledWork>` by copy.
It returns the next unattempted item, or None for empty/exhausted agendas.
Inspection reads no clock, invokes no callback, allocates nothing and changes
neither schedule nor runtime. Repeated reads preserve configured equal-time
order. The existing private execution path uses the same lookup and retains
its clock, waiting and final-consumption behavior through both runtime owners.

The host can inspect the selected application's output before execution and
return without touching the schedule when output is occupied. Explicit draining
allows a later turn to execute that same item. This gate is consumer policy;
the accessor supplies no reservation, due/lifecycle check or readiness promise.
A copied item remains an old observation after the schedule advances.

## Alternatives considered

- Duplicate the agenda/cursor in each host: possible, but requires mirrored
  accounting for every consumed success, rejection and returned error.
- Call run_next_scheduled_work to discover the item: retain as execution, not
  inspection; it reads time and can consume/invoke due work.
- Add a standalone finite poll/release API: defer. Separating finite release
  from owner invocation could enable other compositions, but needs its own
  consumer contract and result semantics. Observation closes this smaller gap.
- Expose the remaining slice or mutable agenda: reject for this need. The host
  needs one copied item; broader access adds no demonstrated value here.

## Evidence and consequences

SRC-RFF-FINITE-INSPECTION records the existing schedule, periodic cursor,
owner and output-gating contracts. No external code or upstream policy is
reused. The [guide](../FINITE_SCHEDULE.md) and
[focused review](../verification/FINITE_SCHEDULE_REVIEW.md) record public-only
consumer behavior, identical independent-source verification and actual checks.
Original scheduled-work and periodic consumers remain regression evidence.

## Risks and revisit conditions

Deferring the head also defers later items in that agenda, including equal-time
peers. Hosts needing independent progress can select separate agendas or direct
work. Copies authenticate no runtime/clock origin and reserve no future item.
Execution still consumes due work before owner invocation, including rejection
and returned failure; messaging retains selected cleanup and peer queues.
Callbacks and clocks must return. No fairness, timing, output delivery,
qualification, stability or operational-suitability claim follows.

Revisit for a concrete finite release/diagnostic composition, independent agenda
selection, skipping/cancellation or dynamic schedule need. Do not infer those
policies from this observer.

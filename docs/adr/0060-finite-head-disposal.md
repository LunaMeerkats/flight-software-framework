# ADR-0060: Explicit disposal of the next finite work item

- Status: Accepted; implementation and verification recorded separately
- Date: 2026-12-11
- Scope: One pending finite agenda head, independently of due time

## Context

A host disables an application after a returned work failure while retaining
the shared finite agenda for healthy peers. WorkSchedule inspection can identify
the failed application's future head, but poll consumes it only when due.
Dropping the schedule abandons every peer entry too. Rebuilding or maintaining
a second agenda/cursor duplicates final-consumption bookkeeping.

The existing public consumer can skip invocation after a due release, so
disabled-application filtering is already possible. The missing operation is
immediate abandonment of one pending item without reading time or waiting for
a distant cancelled release. It also permits completion when only cancelled
heads remain. Sorted peer entries keep their due times; this does not accelerate
them or fix timing starvation. RFF-LIB-REQ-033 records the need before implementation.

## Decision

Add `WorkSchedule::discard_next() -> Option<ScheduledWork>`. It copies and consumes
exactly the next pending item regardless of scheduled instant, or returns None
without mutation when complete. Later items retain configured order, including
equal-time entries. The operation advances the existing cursor and adds no
allocation, scan, automatic draining or new storage.

Disposal reads no clock and borrows no runtime. It performs no callback,
lifecycle or origin validation and changes no application, inbox or event.
Both existing execution paths and poll keep their contracts and share the same
cursor with disposal. A returned item is evidence of abandonment from this
agenda, not execution. An already released item cannot be retracted, restored
or identified as cancelled by this operation.

The consumer inspects one head and compares its application ID with the
locally failed application. A matching head is discarded on that host turn;
a peer head remains pending until the host chooses ordinary polling/execution.
This policy is head-only: no scan past a peer and no hidden loop. Hosts choose
whether to dispose additional entries on later turns and bound any retained log.

## Alternatives considered

- Keep due-time filtering: viable when waiting for cancelled releases is
  acceptable. It cannot immediately finish an all-disabled suffix or expose
  the next retained peer before the cancelled head is due.
- Drop or rebuild the agenda: dropping also loses peers; rebuilding needs a
  caller-owned copy and parallel consumed-position accounting. Avoid requiring
  that duplication for one deliberate head decision.
- Remove by application, index or predicate: adds bulk selection, return/log
  bounds and potentially movement/scan policy. Defer until a concrete consumer
  needs cancellation beyond the head.
- Return a mutable agenda or expose its cursor: expands invariants and lets
  callers reorder items. A copied result preserves the fixed ordered agenda.
- Reuse poll with a fabricated clock: misstates the time observation and can
  release an unintended item. Disposal makes the host decision explicit.

## Evidence and consequences

SRC-RFF-FINITE-DISPOSAL records current repository contracts and the consumer
gap. No external code, dependency or upstream cancellation policy is reused.
The [guide](../FINITE_WORK_DISPOSAL.md) documents the host policy and identical
independent-source recipe; actual verification belongs in the
[focused review](../verification/FINITE_WORK_DISPOSAL_REVIEW.md).

## Risks and revisit conditions

The host can abandon the wrong item and disposal cannot be undone. Application
IDs retain caller-scoped origin limitations. Consumed storage remains allocated
until the schedule is dropped; disposal does not recover that memory. Returned
copies, previously released work and application effects remain caller-owned.
No timing, fairness, recovery, delivery, adoption, stability or qualification
claim follows. Revisit for a demonstrated bulk/selective cancellation, dynamic
agenda or origin-validation need; this head operation does not settle those.

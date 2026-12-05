# ADR-0057: Release finite work for explicit host composition

- Status: Accepted; implementation and verification recorded separately
- Date: 2026-12-06
- Scope: Public finite release decision without application invocation

## Context

A finite host needs to select the existing work_with_failure_event operation
and retain its exact error and bounded event attempt. Both existing
run_next_scheduled_work methods select ordinary work internally. Inspection
under ADR-0056 exposes the head but does not consume it or decide whether it is
due. Mirroring the agenda cursor would duplicate final-consumption accounting.

The host can already construct an event after a scheduled application error;
finite diagnostics are therefore possible without another library API. That
route repeats the existing reporting policy and error composition. The present
consumer instead needs to select that existing operation itself. PeriodicWork
already separates release from invocation. RFF-LIB-REQ-031 revision 1 records
the finite composition need before implementation.

## Decision

Add WorkSchedule::poll returning WorkSchedulePollOutcome with three variants:

- Complete: no item remains and no clock is read.
- Waiting: one clock reading precedes the head's scheduled instant; retain
  the item and return it with observed_at.
- Released: the head is due or overdue; consume exactly one item before
  returning its copied ScheduledWork and observed_at.

Polling invokes no runtime, callback or lifecycle check and allocates no new
storage. Equal-time items retain configured order. Release is final regardless
of later host invocation, error, rejection or disposal. Both existing execution
methods share this decision through the private run_next path, retaining their
current success/error types and owner-specific cleanup.

A serial host can poll once and explicitly call work_with_failure_event on
the released application. The release timestamp records the due decision;
the event timestamp comes from a separate clock read after the selected owner
commits failure and finishes cleanup. A host can retain both observations and
the exact returned error without redefining either timestamp.

The public-only consumer executes at most one released item per turn and
retains at most one rejected terminal event for explicit retry. It continues
healthy-peer work independently. More simultaneous failure-reporting roles
require a separately chosen retention bound; polling adds no retry queue.

## Alternatives considered

- Build an event after the existing scheduled error: viable and smaller for
  hosts that want their own event policy. Retain that option, but avoid requiring
  a consumer to repeat the existing work-reporting policy merely to schedule it.
- Add scheduled failure-event methods on both owners: would close this one
  composition but add operation/result wrappers and timestamp choices. Select
  the smaller reusable release boundary and retain existing owner operations.
- Expose a public executor callback or trait: unnecessary for returning one
  copied item; it would couple scheduling to arbitrary caller error/result types.
- Mirror agenda/cursor state in each host: reject because consumption on every
  success, rejection and returned failure would need parallel bookkeeping.
- Change existing execution methods to release only: reject; callers retain
  their established invocation, success and error contracts.

## Evidence and consequences

SRC-RFF-FINITE-RELEASE records the inspected repository contracts. No external
source code, upstream policy or new dependency is reused. The
[guide](../FINITE_WORK_RELEASE.md) records public composition and an identical
independent-package recipe. Actual commands and findings belong in the
[focused review](../verification/FINITE_WORK_RELEASE_REVIEW.md); this decision
does not itself establish a test pass or downstream adoption.

## Risks and revisit conditions

Release proves neither invocation nor completion. The host must retain or
dispose of the returned value deliberately; collecting releases can exceed an
intended host resource bound. A later lifecycle change can reject execution
without restoring the released item. Deferring polling retains the head and
later items, while polling lets the host discard work deliberately.

Application and clock origins remain caller-scoped. Clocks and callbacks must
return. No fairness, deadline, retry, recovery, output delivery, stability,
qualification or operational-suitability guarantee is added. Revisit for a
concrete cancellation, dynamic agenda, origin validation or multi-release
retention requirement rather than broadening this one-item boundary speculatively.

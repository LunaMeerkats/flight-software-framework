# ADR-0055: Returned-start failure events

- Status: Accepted; implemented and reviewed by Codex
- Date: 2026-12-04
- Scope: RFF-LIB-REQ-029 revision 1

## Context

A partial-start host needs to retain a structured primary startup diagnostic
while separately attempting reverse cleanup of applications already started.
[ADR-0048](0048-bounded-startup-cleanup-consumer.md) establishes that cleanup
policy and preserves every bounded stop result, including secondary failures.
[ADR-0046](0046-returned-stop-failure-events.md) standardizes opt-in shutdown
diagnostics but defers start reporting until a concrete consumer needs it.
The new public-only startup diagnostic consumer supplies that need. Reporting
does not itself perform or resolve partial-start cleanup.

The existing start errors retain the original application error. Registered
messaging endpoints are unavailable and normally have empty inboxes, but the
owner's ordinary start path still defines selected cleanup and its count.
The verified input is `62f9d61e7e6f69fac849d4d27bbd6caa80853f3a`.

## Decision

Add Runtime::start_with_failure_event and the matching MessagingRuntime
operation. Delegate exactly once through each owner's ordinary start method.
Preserve ApplicationState on success. Only a returned application error causes
one injected clock read and one application-sourced Error event with the
caller's identifier. Terminal Failed commitment and owner-specific selected
inbox cleanup must finish before reading the clock.

A distinct `RuntimeStartEventError<E, EventId>` retains RuntimeStartError and
an optional exact FailureEventAttempt. Supply borrowing and ownership-transfer
accessors, Display and Error::source. Messaging retains the enclosing
MessagingOperationError and exact discarded-delivery count. Reuse the private
failure-event constructor without translating start errors into another
operation's errors. Success and lifecycle rejection read no clock and emit
nothing; lifecycle rejection preserves queued messages.

Queue saturation preserves older FIFO records, the original start error and
the rejected event with its original timestamp. Explicit retry belongs to the
host and needs a finite retained-record bound. A later rejected start does not
repeat the application callback or report the original failure again.
Ordinary start, restart and the existing startup-cleanup example remain
unchanged. The new consumer composes reporting with its own cleanup policy.

## Alternatives considered

- Construct events explicitly in the host from existing public errors:
  feasible, but repeats the established opt-in timestamp, severity and bounded
  admission policy when primary start and secondary stop diagnostics coexist.
- Always report from ordinary start: changes existing consumers and requires
  reporting services for every startup. Retain the optional operation.
- Add start and restart reporting together: restart has no selected concrete
  consumer here. Its in-place lifecycle policy remains a separate contract.
- Introduce a generic lifecycle error/event abstraction: broadens the public
  surface and obscures operation-specific success/errors without resolving
  startup ordering, cleanup eligibility or compensation policy.

## Evidence and consequences

The repository's existing contracts are authoritative: ADR-0003/0006 for owned
startup, ADR-0011 for messaging ownership, ADR-0046 for bounded failure-event
reporting and ADR-0048 for partial-start cleanup. SRC-RFF-START-FAILURE in the
[source register](../research/SOURCES.md) records the exact input and adoption.
No external behavior, uncertain tooling fact or source reuse is needed.

The [guide](../START_FAILURE_EVENTS.md) and
[focused review](../verification/START_FAILURE_EVENTS_REVIEW.md) retain actual
public-only and identical independent-package checks. Nine focused and identical
independent tests, 393 workspace tests, eighteen tool tests and the pinned report
pass. Root and independent Codex source review accepts the bounded extension.
Publication receives separate exact hosted inspection. No dependency,
workflow, service ownership or lint policy change is selected.

Callbacks and clocks must return. A failed start can leave application-owned
effects; terminal Failed does not make that application eligible for ordinary
stop/restart recovery. Reporting adds no automatic cleanup, compensation,
rollback, retry, reserved event capacity or delivery guarantee. Separate
reporting roles need explicit retention bounds. Identity and clock domains
remain caller-scoped; provisional APIs and experimental host evidence do not
establish operational suitability.

## Revisit conditions

Revisit for a concrete restart-diagnostic consumer, burdensome error nesting,
or application-authored lifecycle events. Preserve original errors and owner
commitment/cleanup before reporting in any extension. A reusable startup group
still requires demonstrated ordering, ownership and cleanup policy beyond this
fixed consumer.

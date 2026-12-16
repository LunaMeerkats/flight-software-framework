# ADR-0064 — Inspect one queued message before dispatch

- Date 2026-12-17
- Scope RFF-LIB-REQ-036 revision 1
- Status Implemented and locally verified by Codex

## Context

The [retained result consumer](../CONFIGURATION_RESULT_OUTPUT.md) defers all
controller dispatch while its only result slot is full. Extend that idea to
two independent sample outputs on the same topic. A free voltage slot can
accept the oldest voltage sample even while a temperature result is pending.
Dispatching a second temperature sample would consume it before the callback
could report a full slot. A returned callback error would also fail the
application and clear its tail under [ADR-0012](0012-application-message-dispatch.md).

The host can check pending counts and subscriptions. Neither reveals which
output the actual head needs. Tracking copies of each accepted payload would
duplicate FIFO history across host and callback publications and selected
cleanup. A host that waits for every output to drain stalls unrelated work.

## Decision

Expose `inbox_front(id)` beside `pending` on MessageBus and MessagingRuntime.
Return `Result<Option<&Message<Topic, MAX_PAYLOAD_BYTES>>, InboxAccessError>`.
Use the checked endpoint lookup and borrow the front of its existing deque.
The runtime delegates to the bus. No application bound for dispatch is needed
to inspect a queue. This is host access only. Keep the callback context,
dispatch validation, one in-flight delivery and cleanup contracts unchanged.

The serial consumer uses the same frame interpretation for deciding which
slot to check and for handling the message. End the borrow before dispatch.
Recheck on each later turn. Deferring one head also defers its tail. The
host can still select a peer. Malformed frames follow explicit callback
failure policy in this consumer.

## Alternatives

- Topic alone cannot distinguish payload-selected channels. A copied message
  would copy the full inline array even when the host examines only one byte.
- An indexed view or iterator exposes more queued content than the decision
  needs. Popping and republishing can reorder or lose a delivery.
- A predicate inside dispatch would introduce user code before consumption,
  another result shape and a new callback boundary. Ordinary serial host
  control already separates inspection and the next exclusive operation.

## Evidence, risks and revisit conditions

The [source register](../research/SOURCES.md) records the queue, lifecycle
and borrowing sources. The [review](../verification/INBOX_INSPECTION_REVIEW.md)
records six consumer histories and both owner borrow probes.
The host can observe both topic and payload data through the owner.
Any explicit copies belong to the caller and may outlive
cleanup. Inspection supplies no reservation or processing acknowledgement.
IDs remain positional. Revisit if a host needs restricted payload visibility,
concurrent mutation or selection beyond the head. Each would change this
ownership or ordering contract.

# ADR-0068 — Share the inbox limit check with hosts

- Date 2026-12-20
- Scope RFF-LIB-REQ-037 revision 1
- Status Implemented and locally verified on 2026-12-21

## Context

The [recorder relay](0065-relay-backpressure.md) previously looked up
the destination inbox twice and mapped two possible lookup errors to
decide whether to wait. The [command driver](0067-composition-admission.md)
cached the relay's capacity across startup and compared it with the
pending count before taking each argument. Both independently reproduced
the endpoint's limit check. Dispatching or pulling input too soon can
lose work in these consumers.

## Decision

Expose `is_inbox_full(id) -> Result<bool, InboxAccessError>` on MessageBus
and MessagingRuntime. The bus checks one endpoint and calls the same
private predicate as enqueue. The runtime delegates. Compare queued
length with the configured limit. The [source notes](../research/SOURCES.md#src-rff-inbox-fullness)
explain why allocator capacity is unsuitable.

The host still checks the recorder's lifecycle before looking at its
inbox. Command intake still runs between successful startup and shutdown
or the first error. Both check publication outcomes. Dispatch priority,
queue counts for tracing and output collection stay with the caller.

## Alternatives and limits

- The existing comparisons work, but keeping them in both callers
  duplicates the queue rule and makes it possible to compare one
  endpoint's length against another's limit.
- A free-slot count supports batch sizing. Both consumers ask about one
  delivery. A predicate shares the existing comparison without subtraction
  or a new interpretation of batch acceptance.
- Keep ADR-0065's decision against combined readiness and reservations.
  Empty stopped inboxes have room and still reject publication. A query
  cannot decide which subscribers matter, whether a sender will publish
  to itself after dequeue or how to handle a failed destination.

The boolean can go stale after any queue change. Callers must recheck
after intervening work and handle the actual result. Revisit the count
if a host needs to size a batch. A reservation would require a separate
ownership and cleanup contract.

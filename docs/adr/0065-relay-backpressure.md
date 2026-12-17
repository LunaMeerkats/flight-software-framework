# ADR-0065 — Keep relay input queued while the recorder cannot accept it

- Date 2026-12-18
- Scope RFF-LIB-REQ-036 revision 2
- Status Implemented and locally verified for the serial inbox inspection consumer

## Context

The [two-channel recorder](../INBOX_INSPECTION.md) already waits for a free
output before consuming a sample. Its relay has a different constraint.
It needs one recorder inbox slot. [Ordinary dispatch](0012-application-message-dispatch.md)
removes the relay input before the callback tries to forward it. Returning
an error on a full or unavailable destination would lose the input and
leave the relay permanently Failed.

## Decision

Check only a nonempty relay. Read the destination from the application
itself. For this fixed, distinct subscriber, inspect its current state and,
when Running, compare pending count with logical inbox capacity. Wait for
start, restart or a free slot as appropriate. Return a distinct error for
a Failed recorder so the host can explicitly abandon the input by stopping
the relay. Preserve the ordinary empty and lifecycle outcomes.

Recheck immediately before each selected dispatch. The host is serial,
the topic is fixed and the relay makes exactly one selected publication
as its first callback action. Removing the relay's input cannot change
the recorder's queue. Its output slots matter only on recorder dispatch.
Keep the callback's checks of the actual publication result.

## Alternatives and limits

- Retaining rejected output in the application would need a second slot
  and a separate retry trigger. Here the existing input holds the complete
  message until a later turn.
- A framework readiness query would repeat existing observations without
  reserving capacity. A reservation would change ownership and cleanup.
  Neither is needed for this fixed route.

The [local sources](../research/SOURCES.md#src-rff-relay--deferring-a-single-forward)
define the relevant ordering. A blocked input can wait indefinitely and
occupies the only relay slot. Later recorder cleanup can discard an accepted
copy. Revisit for self-publication (dispatch frees a slot), changing routes,
multiple sends, intervening mutations or a requirement to acknowledge
processing. No library signature or callback contract changes.

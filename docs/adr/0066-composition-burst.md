# ADR-0066 — Dispatch a burst through the existing relay and sink

- Date 2026-12-19
- Scope RFF-LIB-REQ-002 revision 2
- Status Implemented and locally verified for the runnable composition

## Context

The [composition](0027-independent-application-composition.md) deliberately
fails a callback on incomplete publication or occupied output. Direct
dispatch into a full sink loses the in-flight command and clears the
relay's queued tail. Dispatching the sink too soon can also fail it.
The [recorder policy](0065-relay-backpressure.md) covers one targeted send.
Here the relay broadcasts to a single distinct subscriber and the host
must choose which of two callbacks to run, or when to take an output.

## Decision

Add an opt-in finite burst. Give a queued sink message priority. When
the sink has a message and the host slot is busy, request a drain and
leave both queues alone. With a free slot, dispatch that sink head.
An empty sink inbox can accept the relay's
single publication even while an earlier output awaits collection.
Check the sink's current lifecycle before forwarding a queued command.
With both inboxes empty, drain any last output before reporting idle.

Use the existing capacity-one sink and check the slot it actually writes.
Re-evaluate at each serial turn. Keep the callback report and returned
errors authoritative. The [local evidence](../research/SOURCES.md#src-rff-composition-burst)
defines the observation and consumption order.

## Alternatives and limits

Pausing every time the output slot is busy would waste one available
inbox slot. Dispatching first and retrying on error cannot restore the
removed command or restart a Failed application. The priority belongs
to this mission. A library reservation would add ownership and cleanup
rules without resolving any contention in this serial host.

This policy can delay validation until dispatch. It cannot prevent report
allocation failure or recover output after a writer error. Revisit for
additional subscribers, changing routes, multiple sends per callback or
intervening mutations. The fixed run demonstrates ordering only.

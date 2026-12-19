# ADR-0067 — Pause command intake before advancing the iterator

- Date 2026-12-20
- Scope RFF-LIB-REQ-002 revision 3
- Status Implemented and locally verified for the serial composition example

## Context

Extending the [fixed burst](0066-composition-burst.md) by one value
reproduced `InboxFull` on turn 5. Draining 9 on turn 4 freed the host
slot. Both commands still occupied the relay. The sink needs turn 5
to stage 42 and the relay needs turn 6 to free one command slot.

## Decision

Add `--commands` for a finite list of percentages. Share one driver with
the fixed burst. Use the remaining argument count for a checked turn
budget. Advance the iterator and validate one command only if the
relay's pending count is below its configured capacity. Continue the
existing dispatch or drain decision even when admission pauses.
Check the actual publication report every time. The two applications
start before intake and run until normal stop or the first error.

This loop can delay discovery of a bad argument. Report its one-based
position and end the run before enqueueing it. As with a failed trace
write, earlier effects stand and the driver drops remaining local state.
The [review](../verification/COMPOSITION_REVIEW.md#command-admission--2026-12-20)
records the fifth-command probe and observed intake turns.
The [sources](../research/SOURCES.md#src-rff-composition-admission) cover
the runtime observations and the iterator contract.

## Alternatives and limits

The [command session](0058-command-file-input.md) can retain an issued
command across rejection. This producer can wait before taking a value.
A saved command would add ownership and retry rules. Waiting for an empty
pipeline between values would leave usable slots idle. Reading every
argument up front would require a second pass or storage for parsed values.

One host controls the fixed route between inspection and publication.
The observation reserves no space. The host adds no input queue and
makes no assumption about how the OS stores arguments. Revisit for sources
that cannot pause, partial frames, concurrent publishers or a requirement
to validate the entire batch before effects.

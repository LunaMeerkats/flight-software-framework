# Choose command outcomes and callback error policy

Decide what a negative command response means before returning an error from
`MessagingApplication::handle_message`. The framework treats a returned callback
error as terminal application failure. Expected command rejection can instead be
an application-defined result followed by `Ok(())`.

## Read the outcome at its own boundary

| Observation | What it establishes | Maintained consumer |
| --- | --- | --- |
| `DeliveryStatus::Delivered` | One copy entered the selected inbox. It can still be cleared by stop/failure before dispatch. | [Quickstart](GETTING_STARTED.md) checks reject-newest saturation. |
| `MessageDispatchOutcome::Dispatched` | One oldest message reached its callback and that callback returned `Ok(())`. The mission decides whether the command was accepted. | [Dispatch-time configuration](MESSAGE_CONFIGURATION.md) returns a negative decision for an above-limit request. |
| A mission `Decision`, `CommandResult` or `ActivationResult` | The particular local decision recorded by that consumer. Inspect its fields; a recorded result can itself describe rejection or partial inbox acceptance. | [Command session](COMMAND_SESSION.md) records `Busy`/`NoMatch`; [configuration commands](CONFIGURATION_COMMANDS.md) retain the exact activation result. |
| A complete line accepted by a writer | That writer accepted the line's bytes. Flush, durability and remote receipt remain separate. | [Retained command output](COMMAND_SESSION.md#write-a-result-or-reply) advances only the accepted prefix. |

For a running application, an empty inbox returns `InboxEmpty` without invoking a
callback. Publication and dispatch do not automatically produce a remote
acknowledgement. A callback's successful return does not establish later
processing by a reply subscriber.

## Choose how the application rejects a command

The [quickstart source](../examples/quickstart.rs) returns `InvalidPercent` for a
value above 100. That is its deliberately strict application policy: the selected
application becomes `Failed`. It is useful for demonstrating typed faults, but a
host that expects invalid requests during ordinary use can choose another policy.

The [configuration-aware consumer](../tests/message_configuration.rs) compares the
request with the active limit, publishes a `Decision` with `accepted: false` when
appropriate, and returns `Ok(())`. The application remains running. Its publication
report still needs inspection: a negative decision can encounter a full reply
inbox, and this particular consumer provides no retry. The
[command session](../examples/command_session.rs) instead records local `Busy` and
`NoMatch` results in a capacity-one host slot. Those outcomes also return normally.

In Rust, [`?` propagates an error to the caller](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#propagating-errors).
If validation inside `handle_message` propagates its error out of the callback,
the runtime applies terminal failure policy even if the mission considers that
input rejection routine. Handle that expected case locally, record the chosen
feedback within explicit bounds, and return success when handling has succeeded.
Choose separately which malformed input, unavailable resource or application
fault should return `Err`; the framework does not classify them for the mission.

## Keep feedback and retry ownership explicit

The command session checks its result slot before dispatch. While a result is
occupied, it leaves the next queued command untouched until the host drains the
older result. That gate protects feedback from overwrite. Subscriber output has
its own gate. A recovering writer retains the same presenter, record and byte
cursor across turns; resubmitting the command is a separate action.

Ingress `InboxFull` or `Unavailable` means the offered copy was not enqueued at
that destination. The session's retained ingress turn keeps the same command and
ID for an explicit admission retry. A dispatched `Busy` result describes an
already consumed command and needs its own host resubmission decision. Repeating
an accepted publication can enqueue duplicates; no automatic deduplication or
retry is supplied. These are different ownership situations, even when both
eventually lead the host to try again.

## Preserve the terminal failure evidence

Identity or running-state rejection happens before dequeue. A returned callback
error instead consumes the attempted head, commits the selected application to
`Failed` and clears its remaining inbox. The returned
`MessagingOperationError<MessageDispatchError<E>>` retains the concrete error
and exact discarded-delivery count; that count excludes the attempted head.
Accepted peer publications and application-defined effects are not rolled back.
Restart is supported from `Stopped`, not `Failed`.

[Message-failure reporting](MESSAGE_FAILURE_EVENTS.md) adds a separate event
attempt after cleanup. When the queue is full, the returned attempt retains the
rejected event. The host must keep that attempt or a bounded copy for an explicit
retry; this does not restore the command or recover the application. Use the
[resource guide](RESOURCE_BOUNDS.md) to bound saved commands, results, rejected
events and output slots together.

These choices compose existing public APIs and tested mission policies. They add
no new command protocol, recovery service, delivery guarantee or API stability
claim. The [focused review](verification/COMMAND_OUTCOMES_REVIEW.md) maps the
guidance to existing tests and records verification and its limits.

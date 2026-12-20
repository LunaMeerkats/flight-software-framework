# Check an inbox before dispatch

Use `inbox_front(id)` when the oldest queued message determines which
resource must be free before a callback runs. Both `MessageBus` and
`MessagingRuntime` lend the message directly. If you only need a queue
count, use `pending(id)`.

| Result | What the host can do |
| --- | --- |
| `Ok(Some(message))` | Read `message.topic()` and `message.payload()`. Leave the message queued if the required output is busy. |
| `Ok(None)` | The inbox exists and is empty. Use `runtime.state(id)` to check lifecycle separately. |
| `Err(InboxAccessError::UnknownApplication { .. })` | Check the supplied ID. An ID from another owner can still match a valid position here. |

The query performs no allocation, message copy, topic comparison or
application callback. It leaves the queue and its capacity unchanged.
Finish using the reference before mutating the owner. If another operation
intervenes, inspect again. A copied observation can outlive a stop that
clears the queue. Budget any copies separately from the inbox.

## Check for a full inbox

Use `is_inbox_full(id)` on either owner when you need room for one message.
It checks the same slot limit as enqueue. All topics share the inbox.
For example, an inbox with a limit of two is full with one temperature
sample and one voltage sample. Use `pending(id)` for the count and
`inbox_capacity(id)` for the configured limit.

- `Ok(true)` means every slot is occupied. A host can leave the next
  input at its source and keep other work moving, as in the
  [command driver](COMPOSING_APPLICATIONS.md#try-your-own-commands).
- `Ok(false)` means there is space now. Check `state(id)` on the runtime
  and `subscribes_to(id, &topic)` on either owner if the route is uncertain.
  A stopped application has an empty inbox and rejects delivery.
- `Err(InboxAccessError::UnknownApplication { .. })` means the position
  has no inbox. Use IDs from this owner.

The check reserves nothing. If a relay fills the last slot after the
host saw space, the next offer can still return `InboxFull`. Always handle
the actual result. When sending to yourself, remember that dispatch frees
one slot before the callback runs. A full inbox alone is no reason to
block that dispatch. [ADR-0068](adr/0068-inbox-fullness.md) explains the
scope of this check.

## Gate one of two output slots

Run the [complete public consumer](../tests/inbox_inspection.rs) with
`cargo test --locked --test inbox_inspection`. The recorder has a two-message
inbox, one temperature slot and one voltage slot. Each slot holds one reading.
Both sample types use the same topic. A two-byte payload carries a channel
code (0 for temperature, 1 for voltage) and a raw reading. A relay with a
one-message inbox can send a sample from its callback.

1. Read the head and use the same decoder as the recorder callback.
2. If the selected output is occupied, return `Deferred(channel)` without
   dispatch. A pending temperature output still allows a voltage head to
   proceed. A blocked temperature head also blocks voltage samples behind it.
3. Otherwise call `dispatch_one` once. An empty running inbox still returns
   `InboxEmpty`. A stopped application still rejects dispatch. The host can
   take a stored output and check the head again on a later turn.

For example, with temperature 20 pending and voltage free, the host can
dispatch voltage 12. When temperature 21 reaches the front it waits until
the host takes 20. Voltage 13 queued behind 21 waits too. A peer can still
publish to any remaining queue space. No second copy of the FIFO is needed.

The host deliberately dispatches malformed samples. The recorder callback
returns a typed error, so the attempted head is consumed, the recorder enters
`Failed` and only its queued tail counts as discarded. An occupied output
remains intact. Choose a [command error policy](COMMAND_OUTCOMES.md)
appropriate to your host.

Standalone hosts can still use `MessageBus::dequeue`. Runtime delivery
continues through dispatch. The callback context gains no queue inspection.
The query offers no reservation, acknowledgement, fairness or deadline.

## Keep relay input queued under backpressure

Suppose the recorder inbox holds temperatures 20 and 21. The relay has
voltage 12 to forward. Calling `dispatch_one(relay)` now would remove 12
before the relay learned the inbox was full. This callback treats a rejected
publication as an error, so the relay would enter `Failed` and lose 12.

Instead, call the consumer's `dispatch_if_ready`. When the relay has input,
the host reads the recorder ID from `runtime.application(relay)` and checks
that destination on every turn.

| Recorder observation | Result for the relay | Next host action |
| --- | --- | --- |
| `Registered` | `WaitingForRecorder(Start)` | Start the recorder when ready. |
| `Stopped` | `WaitingForRecorder(Restart)` | Restart it explicitly. Cleared copies stay discarded. |
| `Running` and `is_inbox_full(recorder)` returns `Ok(true)` | `WaitingForRecorder(InboxSpace)` | Free a slot by dispatching the recorder when its output allows. |
| `Running` with space | Attempt one ordinary dispatch | Check the result. The recorder still has to process the sample. |
| `Failed` | `RecorderFailed(id)` | The destination is terminal. Stopping the relay explicitly discards its queued input. |

In this example, dispatching temperature 20 frees one inbox slot. The relay
can now append 12 behind 21 even while the temperature output holds 20.
The recorder must still wait for the host to take 20 before it can process
21 and then 12. While the relay waits, its single slot stays occupied and a
second input gets `InboxFull`. An empty relay follows ordinary dispatch rules.

This check relies on one fixed, distinct subscriber, one forward and no
intervening host mutation. The callback still checks `publish_to`. A route
with multiple destinations or self-publication needs its own policy. See
[the decision](adr/0065-relay-backpressure.md) for the assumptions.

## Verify identical source independently

Run from the framework checkout in PowerShell with the named Rust floor.

```powershell
$framework = (Get-Location).Path
$consumer = Join-Path $env:TEMP ('rff-inbox-inspection-' + [guid]::NewGuid().ToString('N'))
cargo +1.98.0 new --lib --edition 2024 --vcs none $consumer
if ($LASTEXITCODE -ne 0) { throw 'consumer creation failed' }
$manifest = Join-Path $consumer 'Cargo.toml'
cargo +1.98.0 add --manifest-path $manifest rust-flight-framework --path $framework --offline
if ($LASTEXITCODE -ne 0) { throw 'dependency setup failed' }
New-Item -ItemType Directory -Path "$consumer/tests" | Out-Null
$source = Join-Path $framework 'tests/inbox_inspection.rs'
$copy = Join-Path $consumer 'tests/inbox_inspection.rs'
Copy-Item -LiteralPath $source -Destination $copy
cargo +1.98.0 check --manifest-path $manifest --locked --offline --all-targets
if ($LASTEXITCODE -ne 0) { throw 'consumer check failed' }
cargo +1.98.0 clippy --manifest-path $manifest --locked --offline --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw 'consumer lint failed' }
cargo +1.98.0 test --manifest-path $manifest --locked --offline
if ($LASTEXITCODE -ne 0) { throw 'consumer tests failed' }
cargo +1.98.0 metadata --manifest-path $manifest --locked --offline --format-version 1
if ($LASTEXITCODE -ne 0) { throw 'consumer metadata failed' }
Get-FileHash -Algorithm SHA256 -LiteralPath $source, $copy
if (-not [Linq.Enumerable]::SequenceEqual([IO.File]::ReadAllBytes($source), [IO.File]::ReadAllBytes($copy))) {
    throw 'source bytes differ'
}
```

Check for one independent edition-2024 library workspace member with only
the framework path dependency, two graph packages and no framework
dependencies. The [focused review](verification/INBOX_INSPECTION_REVIEW.md)
records the observed checks and limits. [ADR-0064](adr/0064-shared-inbox-head.md)
explains why the host can borrow only the front message.

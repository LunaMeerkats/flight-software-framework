# Report a returned startup error

Use Runtime::start_with_failure_event or MessagingRuntime::start_with_failure_event
when a host needs a structured diagnostic for a returned startup callback error.
Each call borrows the clock and event queue. Ordinary start remains available
without those reporting services.

```rust
match runtime.start_with_failure_event(
    application_id,
    MissionEventId::StartupReturnedError,
    &clock,
    &mut events,
) {
    Ok(state) => observe_started(state),
    Err(error) => {
        let discarded = error.discarded_deliveries();
        let (start_error, attempt) = error.into_operation_error().into_parts();
        retain_primary_failure(start_error, discarded, attempt);
    }
}
```

This messaging fragment uses mission-defined names. Direct Runtime returns
ApplicationState on success and RuntimeStartEventError on error, without the
outer messaging wrapper. The complete compiling public-only consumer is
[tests/start_failure_events.rs](../tests/start_failure_events.rs).
Run `cargo test --locked --test start_failure_events`.

## Ordering and outcomes

Each method delegates once through its owner's ordinary start. Success retains
ApplicationState::Running and emits nothing. Lifecycle rejection invokes no
callback, reads no clock and attempts no event. It preserves queued messages.
Only Registered applications can start; Running, Stopped, Failed and unknown
identities retain ordinary start's typed lifecycle errors.

A returned application error commits terminal Failed and completes selected
messaging inbox cleanup before one clock read and one event attempt. Registered
endpoints are unavailable, so the selected inbox is normally empty and its
clear count is zero. The event has the failed application's identity, Error
severity, the supplied identifier and the captured framework timestamp. That
time is the framework observation after commitment and cleanup; it does not
identify when an internal application fault began. Peer inboxes and subsequent
caller-selected work retain their existing behavior.

RuntimeStartEventError retains the exact RuntimeStartError and concrete
StartError. Its start_error and failure_event_attempt accessors borrow those
values; into_start_error and into_parts transfer ownership. Error::source
preserves the original chain. The messaging wrapper retains its exact selected
discarded-delivery count. No error conversion to a string is required.

FailureEventAttempt exposes the exact record and Recorded or QueueFull.
Saturation leaves older events intact and retains the original start error.
Retain the rejected record within an explicit host bound and re-offer it to
EventQueue::emit on a later turn; its original timestamp stays unchanged.
A later start on the Failed application is lifecycle rejection, so it cannot
duplicate the original report. Another reporting role needs its own retained
capacity rather than silently sharing an occupied single-failure slot.

## Compose partial startup and cleanup explicitly

Start applications in the mission's chosen order. On the first error, retain
the primary start error and its event attempt, then separately stop only the
successfully started prefix in reverse order. Preserve every stop result and
continue cleanup after returned stop errors. The new consumer demonstrates
this fixed, bounded host composition; event reporting adds no group operation.

The [startup-cleanup example](STARTUP_CLEANUP.md) retains its existing policy
and source. A failed start can leave application effects, and Failed is terminal
for ordinary lifecycle operations. Reporting does not undo those effects or
make the failed application eligible for cleanup. Stop callback success is
also distinct from independent proof that application resources were released.

Callbacks and clocks must return. Reporting provides no implicit retry,
compensation, rollback, recovery, reserved queue capacity or guaranteed delivery.
IDs and clock domains remain caller-scoped; equal-slot foreign IDs can alias a
receiving owner's record. Logical queue bounds do not bound application
allocation or callback duration. This is experimental host integration with
provisional APIs and no operational or flight qualification claim.

## Verify identical source independently

From the framework checkout in PowerShell:

```powershell
$framework = (Get-Location).Path
$consumer = Join-Path ([System.IO.Path]::GetTempPath()) (
    'rff-start-failure-events-' + [guid]::NewGuid().ToString('N'))
cargo new --lib --edition 2024 --name start_failure_events_consumer $consumer
if ($LASTEXITCODE -ne 0) { throw 'cargo new failed' }
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework
if ($LASTEXITCODE -ne 0) { throw 'cargo add failed' }
New-Item -ItemType Directory -Path "$consumer/tests" | Out-Null
Copy-Item -LiteralPath "$framework/tests/start_failure_events.rs" `
    -Destination "$consumer/tests/start_failure_events.rs"
Get-FileHash -Algorithm SHA256 -LiteralPath `
    "$framework/tests/start_failure_events.rs", "$consumer/tests/start_failure_events.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
if ($LASTEXITCODE -ne 0) { throw 'consumer check failed' }
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw 'consumer lint failed' }
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline --test start_failure_events
if ($LASTEXITCODE -ne 0) { throw 'consumer tests failed' }
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
if ($LASTEXITCODE -ne 0) { throw 'consumer metadata failed' }
```

Inspect metadata for one independent edition 2024 library member and the sole
framework path dependency. Compare exact source bytes as well as SHA256.
The [focused record](verification/START_FAILURE_EVENTS_REVIEW.md) records the
actual package path, commands, nine passing identical tests and limitations.
The design is recorded in [ADR-0055](adr/0055-returned-start-failure-events.md).

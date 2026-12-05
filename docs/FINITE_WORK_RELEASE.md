# Release finite work before selecting its operation

Use WorkSchedule::poll when a finite host needs to choose how a due application
runs. Each poll returns WorkSchedulePollOutcome: Complete reads no clock;
Waiting reads once and retains the future head; Released reads once and consumes
exactly one due or overdue item. Equal-time items retain configured order.
Polling invokes no application and performs no lifecycle check.

```rust
use std::time::Duration;
use rust_flight_framework::{
    FrameworkInstant, LifecycleRegistry, ManualClock, ScheduledWork, WorkSchedule,
    WorkSchedulePollOutcome,
};

let mut registry = LifecycleRegistry::new(1).unwrap();
let application = registry.register().unwrap();
let instant = FrameworkInstant::from_elapsed(Duration::ZERO);
let item = ScheduledWork::new(application, instant);
let mut schedule = WorkSchedule::new(&[item]).unwrap();
let clock = ManualClock::new();
assert_eq!(
    schedule.poll(&clock),
    WorkSchedulePollOutcome::Released {
        scheduled_work: item,
        observed_at: instant,
    },
);
assert!(schedule.is_complete());
assert_eq!(schedule.poll(&clock), WorkSchedulePollOutcome::Complete);
```

This complete fragment demonstrates release without execution. Real execution
must pair the application ID with its issuing runtime and use the intended
clock origin. A Released item is already consumed even if the host discards it,
delays it, or later receives a lifecycle rejection. Retrying needs an explicit
host policy; the schedule does not restore released items.

## Compose existing failure reporting

After Released, pass scheduled_work.application_id() to the selected owner's
work_with_failure_event operation. Keep scheduled_work and observed_at beside
its returned result when the host needs release context. The existing operation
retains its exact owned work error, bounded FailureEventAttempt and messaging
discard count; it remains responsible for lifecycle commitment and selected
inbox cleanup.

The release observation and event timestamp answer different questions. Poll
observes whether the item is due. A returned application failure reads the
reporting clock later, after owner cleanup, before attempting its event. The
times may differ even when both operations use the same clock. Success and
lifecycle rejection do not produce a failure event or read the reporting clock.

The [public-only consumer](../tests/schedule_release.rs) composes both owners,
retains one rejected terminal event when the queue is full and retries that
original record explicitly after older output is drained. That retry preserves
the original timestamp. Healthy peer work remains selectable; messaging failure
clears only the selected inbox and leaves accepted peer messages available.
One rejected-event slot covers this consumer's one reporting failure role.
Additional simultaneous roles require an explicit retention bound.

Execute or retain at most the number of released items the host has storage for.
Polling repeatedly into an unbounded collection would be a new host resource
policy. To defer without consuming, inspect
[next_scheduled_work](FINITE_SCHEDULE.md) and return before polling. Deferring
the head also defers every later item in that agenda.

## Keep existing execution when it fits

Runtime::run_next_scheduled_work and MessagingRuntime's corresponding operation
continue to consume and invoke one due item through ordinary work. They share
poll's timing and consumption decision and retain their existing success and
error types. Polling and execution can alternate on the same agenda; each
consumes only its selected item. The execution methods do not emit failure
events automatically.

The fixed agenda retains consumed storage until dropped. Polling allocates no
additional storage. Release establishes no callback invocation/completion,
origin validation, fairness, deadline or delivery guarantee. Clocks and callbacks
must return; the APIs remain provisional and host-based.

## Verify identical source independently

Run the focused public-API tests:

```text
cargo test --locked --test schedule_release
```

Then use an unused temporary destination in PowerShell:

```powershell
$framework = (Get-Location).Path
$consumer = Join-Path $env:TEMP ('rff-schedule-release-' + [guid]::NewGuid().ToString('N'))
cargo new --lib --edition 2024 --vcs none $consumer
if ($LASTEXITCODE -ne 0) { throw 'cargo new failed' }
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
if ($LASTEXITCODE -ne 0) { throw 'cargo add failed' }
New-Item -ItemType Directory -Path "$consumer/tests" | Out-Null
Copy-Item -LiteralPath "$framework/tests/schedule_release.rs" -Destination "$consumer/tests/schedule_release.rs"
Get-FileHash -Algorithm SHA256 -LiteralPath "$framework/tests/schedule_release.rs", "$consumer/tests/schedule_release.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
if ($LASTEXITCODE -ne 0) { throw 'consumer check failed' }
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw 'consumer lint failed' }
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline --test schedule_release
if ($LASTEXITCODE -ne 0) { throw 'consumer tests failed' }
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
if ($LASTEXITCODE -ne 0) { throw 'consumer metadata failed' }
```

Inspect metadata for one independent edition-2024 library workspace member and
its sole framework path dependency. Compare exact source bytes as well as hashes.
Compile and run the complete Rust fragment above in that package too. The
[focused review](verification/FINITE_WORK_RELEASE_REVIEW.md) records actual
commands, package path and results. This temporary consumer adds no maintained
crate and establishes no general adoption, API stability or operational claim.

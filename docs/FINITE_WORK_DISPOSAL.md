# Abandon one pending finite work item

Use WorkSchedule::discard_next when your host deliberately abandons the next
pending item, including a future release for an application it has disabled.
It returns that copied ScheduledWork and consumes exactly one agenda entry.
An empty or exhausted schedule returns None. Disposal reads no clock, invokes
no application and does not check lifecycle or identity origin.

Inspect the head before selecting disposal. This complete fragment abandons
one disabled application's distant release and preserves a healthy peer:

```rust
use std::time::Duration;
use rust_flight_framework::{
    FrameworkInstant, LifecycleRegistry, ManualClock, ScheduledWork, WorkSchedule,
    WorkSchedulePollOutcome,
};

let mut registry = LifecycleRegistry::new(2).unwrap();
let disabled = registry.register().unwrap();
let peer = registry.register().unwrap();
let at = |seconds| FrameworkInstant::from_elapsed(Duration::from_secs(seconds));
let cancelled = ScheduledWork::new(disabled, at(100));
let retained = ScheduledWork::new(peer, at(200));
let mut agenda = WorkSchedule::new(&[cancelled, retained]).unwrap();

// One explicit host turn: inspect and discard only the matching head.
if agenda.next_scheduled_work().map(|item| item.application_id()) == Some(disabled) {
    assert_eq!(agenda.discard_next(), Some(cancelled));
}
assert_eq!(agenda.remaining(), 1);
assert_eq!(agenda.next_scheduled_work(), Some(retained));
let clock = ManualClock::new();
assert_eq!(
    agenda.poll(&clock),
    WorkSchedulePollOutcome::Waiting { next: retained, observed_at: at(0) },
);
```

The registry only supplies local IDs for this fragment; it invokes no work.
Real execution must pair IDs with their issuing owner. The healthy peer keeps
its original due time. Removing a cancelled head does not make the peer due
earlier or change the order of later equal-time entries.

## Dispose after a terminal failure

The [public-only consumer](../tests/schedule_disposal.rs) composes this policy
with both runtime owners. A returned work failure consumes its scheduled item
and commits terminal Failed through the existing owner. The messaging owner
clears only the selected inbox; healthy peer messages remain available.
On a later host turn, inspect the agenda and discard one matching failed-app
head. Return from that turn; do not scan past a peer or drain the suffix
implicitly. Later selected turns can dispose additional matching heads.

This lets a host account for abandoned pending work immediately and finish an
all-disabled suffix without waiting for meaningless due times. The alternative
of waiting and skipping invocation after each due poll remains valid. The host
chooses that policy; the library does not automatically cancel work on failure.
Keeping an unbounded disposal log would add a new host resource policy. This
consumer observes one returned record per turn without retaining a growing log.

Disposal, polling and both run_next_scheduled_work operations advance the same
cursor. Consumption is final. Discarding the current head cannot retract a
previously released copy retained by the host, undo callbacks or remove messages
and events. A discarded copy can still be passed to an owner manually; doing
so is a new explicit host operation, not restored scheduled execution.

All original agenda storage remains allocated until the schedule is dropped.
Disposal adds no allocation or scan and does not reclaim consumed memory.
Broader indexed/bulk cancellation, dynamic agendas, origin validation, recovery
and timing guarantees remain separate needs. APIs remain provisional and host-based.

## Verify identical source independently

Run the focused consumer:

```text
cargo test --locked --test schedule_disposal
```

Then use an unused temporary destination in PowerShell:

```powershell
$framework = (Get-Location).Path
$consumer = Join-Path $env:TEMP ('rff-schedule-disposal-' + [guid]::NewGuid().ToString('N'))
cargo new --lib --edition 2024 --vcs none $consumer
if ($LASTEXITCODE -ne 0) { throw 'cargo new failed' }
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
if ($LASTEXITCODE -ne 0) { throw 'cargo add failed' }
New-Item -ItemType Directory -Path "$consumer/tests" | Out-Null
Copy-Item -LiteralPath "$framework/tests/schedule_disposal.rs" -Destination "$consumer/tests/schedule_disposal.rs"
Get-FileHash -Algorithm SHA256 -LiteralPath "$framework/tests/schedule_disposal.rs", "$consumer/tests/schedule_disposal.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
if ($LASTEXITCODE -ne 0) { throw 'consumer check failed' }
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw 'consumer lint failed' }
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline --test schedule_disposal
if ($LASTEXITCODE -ne 0) { throw 'consumer tests failed' }
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
if ($LASTEXITCODE -ne 0) { throw 'consumer metadata failed' }
```

Inspect metadata for one independent edition-2024 library workspace member and
its sole framework path dependency. Compare exact source bytes as well as hashes.
Compile and run the complete Rust fragment above in that package too. The
[focused review](verification/FINITE_WORK_DISPOSAL_REVIEW.md) records actual
commands, package path and results. This demonstrates this controlled consumer,
not general adoption, API stability or operational suitability.

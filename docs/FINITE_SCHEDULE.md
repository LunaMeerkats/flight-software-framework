# Inspect finite work before choosing a host turn

Use WorkSchedule::next_scheduled_work() to inspect the next one-shot item before
executing it. It returns a copied `Option<ScheduledWork>`: Some contains the
application and earliest release instant; None means the agenda is empty or
exhausted. The item is the next unconsumed entry, whether the host later selects
ordinary execution or [explicit finite release](FINITE_WORK_RELEASE.md).
Repeated reads consume nothing, read no clock and invoke no callback.

```rust
use std::time::Duration;
use rust_flight_framework::{FrameworkInstant, LifecycleRegistry, ScheduledWork, WorkSchedule};

let mut registry = LifecycleRegistry::new(1).unwrap();
let application = registry.register().unwrap();
let first = ScheduledWork::new(
    application,
    FrameworkInstant::from_elapsed(Duration::from_secs(2)),
);
let schedule = WorkSchedule::new(&[first]).unwrap();
assert_eq!(schedule.next_scheduled_work(), Some(first));
assert_eq!(schedule.remaining(), 1);
```

This fragment constructs an observation only; real execution must pair the
application ID with its issuing runtime and instants with the intended clock.

## Gate output before execution

A serial host can inspect next.application_id(), look up that application's
bounded output and defer the entire agenda while output is occupied. Return
before run_next_scheduled_work or poll to preserve the item and avoid a clock read.
Drain output explicitly, then attempt the retained item on a later turn. This
does not require a second agenda or a host copy of the schedule's cursor.

The [public-only consumer](../tests/schedule_inspection.rs) exercises this
policy with bounded output. Inspection also exposes next.scheduled_at() for
host wait planning. The host chooses how to observe/wait; the accessor supplies
no clock reading, due-time decision, sleep operation or timing guarantee.

Deferring the head preserves later items too. It does not skip an unavailable
application or let an equal-time peer overtake it within the same agenda.
Select separate agendas or ordinary peer work when the host needs independent
progress. This accessor adds no priority or fairness policy.

## Interpret inspection and execution separately

Equal-time items retain configured order. A copied observation stays unchanged
after later execution advances the agenda; re-inspect when current state is
needed. The copy reserves nothing and does not validate lifecycle or origins.

Both Runtime::run_next_scheduled_work and MessagingRuntime's corresponding
operation retain their existing contracts: a future item waits after one clock
read, and a due item is consumed before invoking its owner's ordinary work.
Consumption remains final after success, lifecycle rejection or returned work
failure. Messaging failure still clears only the selected inbox and preserves
peer queues. Inspection changes none of those error or cleanup rules.

For a different host-selected work operation, use
[finite polling](FINITE_WORK_RELEASE.md) after the inspection gate. Polling
consumes the due item without invoking work; subsequent execution and error
retention are explicit host choices. Inspection itself remains non-consuming.

The agenda remains fixed and retains consumed storage until dropped. Inspection
adds no allocation or history. Application callbacks and clocks must return;
host tests establish no real-time, output-delivery or operational suitability
claim. APIs remain provisional.

## Verify identical source independently

Run the focused tests from the framework checkout:

```text
cargo test --locked --test schedule_inspection
```

Then use an unused temporary destination in PowerShell:

```powershell
$framework = (Get-Location).Path
$consumer = Join-Path $env:TEMP ('rff-schedule-inspection-' + [guid]::NewGuid().ToString('N'))
cargo new --lib --edition 2024 --vcs none $consumer
if ($LASTEXITCODE -ne 0) { throw 'cargo new failed' }
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
if ($LASTEXITCODE -ne 0) { throw 'cargo add failed' }
New-Item -ItemType Directory -Path "$consumer/tests" | Out-Null
Copy-Item -LiteralPath "$framework/tests/schedule_inspection.rs" -Destination "$consumer/tests/schedule_inspection.rs"
Get-FileHash -Algorithm SHA256 -LiteralPath "$framework/tests/schedule_inspection.rs", "$consumer/tests/schedule_inspection.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
if ($LASTEXITCODE -ne 0) { throw 'consumer check failed' }
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw 'consumer lint failed' }
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline --test schedule_inspection
if ($LASTEXITCODE -ne 0) { throw 'consumer tests failed' }
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
if ($LASTEXITCODE -ne 0) { throw 'consumer metadata failed' }
```

Inspect metadata for one independent edition-2024 library member and its sole
framework path dependency. Compare exact source bytes as well as SHA256 hashes.
The [focused review](verification/FINITE_SCHEDULE_REVIEW.md) records actual
commands, package path and results. This temporary consumer adds no maintained
crate and establishes no general adoption or API stability.

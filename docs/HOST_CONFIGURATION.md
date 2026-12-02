# Inspect configuration from the host

Use `Runtime::configuration()` or `MessagingRuntime::configuration()` to borrow
the active configuration between callbacks. Each returns
`Option<ApplicationConfigurationView<'_>>`, the same immutable view supplied to
work and message callbacks. The host can read the current used bytes and their
original acceptance revision without invoking a callback or validator.

```rust
use std::convert::Infallible;
use rust_flight_framework::{ConfigurationTable, Runtime};

fn validate(_bytes: &[u8]) -> Result<(), Infallible> {
    Ok(())
}

let table = ConfigurationTable::<Infallible, 2>::new(&[1, 40], validate).unwrap();
let mut runtime = Runtime::<(), Infallible, 2>::with_configuration(1, table).unwrap();
let current = runtime.configuration().unwrap();
let observed_revision = current.revision();
assert_eq!(current.bytes(), &[1, 40]);

// The shared view's last use precedes exclusive owner mutation.
assert_eq!(runtime.replace_configuration(&[1, 75]).unwrap(), 2);
assert_eq!(runtime.configuration().unwrap().bytes(), &[1, 75]);
assert_eq!(observed_revision, 1);
```

This complete fragment needs no application implementation or registration.
Its validator accepts any bytes within the table's two-byte storage bound;
real mission validation remains caller-defined. Messaging inspection delegates
to its owned runtime and has the same view semantics.

## Interpret the observation

`None` means that the runtime owns no configuration table. A configured table
with empty accepted content returns `Some` with empty bytes and its acceptance
revision. The view contains only used bytes, so unused inline storage is not
exposed. It supplies no mutable table, validator, storage-capacity accessor or
rollback snapshot.

Inspection is available before startup and while applications are Registered,
Running, Stopped or Failed. It changes no lifecycle, inbox, revision allocation
or rollback history. Repeated inspection neither invokes work nor dispatches or
clears queued messages. Existing callback contexts continue to observe the
configuration active when their callbacks run.

The view borrows its owner. A live view or byte slice prevents exclusive owner
operations until its last use, including replacement, rollback and callback
invocation. The API documentation includes compile-fail examples. Copy a revision
or explicitly copy bytes when a host needs an observation after mutation; those
copies retain the old values and do not refresh automatically.

Rejected replacement leaves the active snapshot and rollback history intact.
Rollback restores the prior snapshot's original acceptance revision and consumes
the rollback slot. Later acceptance allocates above the retained revision
high-water mark. Consequently, a replacement followed by rollback can return
to an earlier revision: equality with a saved revision does not prove that no
intervening change occurred. Revisions also do not authenticate origin. This
accessor supplies an observation. The [conditional request consumer](CONDITIONAL_CONFIGURATION.md)
uses it for an explicit serial host policy with deliberate rollback equality.
It does not add a library transaction or all-change detector.

## Verify identical source independently

The [public-only consumer](../tests/configuration_inspection.rs) exercises both
runtime owners. From the framework checkout in PowerShell:

```powershell
$framework = (Get-Location).Path
$consumer = Join-Path $env:TEMP ('rff-configuration-inspection-' + [guid]::NewGuid().ToString('N'))
cargo new --lib --edition 2024 --vcs none $consumer
if ($LASTEXITCODE -ne 0) { throw 'cargo new failed' }
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
if ($LASTEXITCODE -ne 0) { throw 'cargo add failed' }
New-Item -ItemType Directory -Path "$consumer/tests" | Out-Null
Copy-Item -LiteralPath "$framework/tests/configuration_inspection.rs" -Destination "$consumer/tests/configuration_inspection.rs"
Get-FileHash -Algorithm SHA256 -LiteralPath "$framework/tests/configuration_inspection.rs", "$consumer/tests/configuration_inspection.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
if ($LASTEXITCODE -ne 0) { throw 'consumer check failed' }
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw 'consumer lint failed' }
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline --test configuration_inspection
if ($LASTEXITCODE -ne 0) { throw 'consumer tests failed' }
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
if ($LASTEXITCODE -ne 0) { throw 'consumer metadata failed' }
```

Inspect metadata for one independent edition-2024 library member and the sole
framework path dependency. Compare exact source bytes as well as SHA256 hashes.
The [focused review](verification/HOST_CONFIGURATION_REVIEW.md) records actual
commands, package path, borrowing probes and results. This controlled consumer
does not establish general adoption, API stability or operational suitability.

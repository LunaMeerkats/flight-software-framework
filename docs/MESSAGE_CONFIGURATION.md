# Read configuration while handling a command

Use ApplicationMessageContext::configuration when a command decision needs
the configuration active at dispatch. The same ApplicationConfigurationView
used by ordinary work supplies the accepted revision and borrowed bytes.
No configuration type or byte bound is added to MessagingApplication.

The complete public-only consumer is
[tests/message_configuration.rs](../tests/message_configuration.rs).
Run `cargo test --locked --test message_configuration`.

## Decide from the current snapshot

The consumer validates a two-byte mission configuration: schema version 1
and a command percentage limit in 0..100. A one-byte command requests a
percentage. Its callback compares that request with the current limit and
publishes a bounded decision containing the request, limit, accepted flag
and full u64 configuration revision. An above-limit request produces a
rejected decision and a successful callback; expected command rejection
does not require terminal application failure.

```rust
let configuration = context
    .configuration()
    .ok_or(MessageFailure::MissingConfiguration)?;
let limit = decode_limit(configuration.bytes())
    .map_err(MessageFailure::InvalidConfiguration)?;
let decision = Decision {
    revision: configuration.revision(),
    requested: *requested,
    limit,
    accepted: *requested <= limit,
};
let reply = decision_message(decision).map_err(MessageFailure::Message)?;
let report = context.publish(&reply).map_err(MessageFailure::Publication)?;
```

This fragment uses the consumer's mission-defined types and decoding policy.
The framework does not prescribe this format, percentage range or command
policy. The source retains a copied view across mutable context publication,
then reads its original revision and bytes again.

A command queued before replacement uses the snapshot active when its
callback runs. The command does not capture configuration at enqueue time.
Replacing configuration after a decision is enqueued leaves that decision's
original revision unchanged; its receiver can simultaneously observe a newer
configuration through its own callback context.

## Ownership and failure behavior

An unconfigured runtime supplies None. A runtime owning a valid zero-byte
table supplies Some with empty bytes, including when its type matches the
default unconfigured runtime representation. The consumer deliberately tests
both cases and returns distinct typed errors because its command schema
requires two bytes. Other missions may accept empty configuration.

The view borrows the current runtime-owned snapshot. Exclusive runtime access
is required for replacement or rollback, so neither can occur through the
runtime API while this synchronous callback is active. The view does not
expose the validator, mutable bytes, replacement or rollback. Borrowed bytes
cannot outlive the owner borrow. Explicit copies of bytes and revision are
application-owned observations and retain their original values.

The consumer uses eight inline invocation records and eight inline received
decisions per application. Exhaustion returns a typed callback error. Its
two inboxes have capacities three and one; publications report acceptance
per destination. A full peer inbox preserves its older reply. Accepted
publication establishes enqueue only, while later selected dispatch records
processing. The example supplies no retry or duplicate-suppression policy.

Rejected replacement preserves the active configuration and rollback slot.
Explicit rollback restores the original revision, consumes that slot and
does not reset revision allocation. Stop/restart retains the configuration.
The tests also compare subsequent ordinary-work observations.

A returned message error retains its original concrete source, commits only
the selected application to Failed and clears its remaining queued input and
accepted self-reply. The attempted in-flight input is excluded from the clear
count. An accepted peer reply survives, and configuration plus rollback
history remain available. The opt-in failure-event wrapper delegates through
the same path; reporting adds no automatic rollback or recovery.

Callbacks and validators must return. Configuration revisions are table-local
acceptance identifiers, and application IDs remain runtime-local keys without
origin validation. These tests establish this controlled host consumer,
not general adoption, stable APIs, operational suitability or qualification.

## Verify identical source independently

From the framework checkout in PowerShell:

```powershell
$framework = (Get-Location).Path
$consumer = Join-Path ([System.IO.Path]::GetTempPath()) (
    'rff-message-configuration-' + [guid]::NewGuid().ToString('N'))
cargo new --lib --edition 2024 --name message_configuration_consumer $consumer
if ($LASTEXITCODE -ne 0) { throw 'cargo new failed' }
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework
if ($LASTEXITCODE -ne 0) { throw 'cargo add failed' }
New-Item -ItemType Directory -Path "$consumer/tests" | Out-Null
Copy-Item -LiteralPath "$framework/tests/message_configuration.rs" `
    -Destination "$consumer/tests/message_configuration.rs"
Get-FileHash -Algorithm SHA256 -LiteralPath `
    "$framework/tests/message_configuration.rs", "$consumer/tests/message_configuration.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
if ($LASTEXITCODE -ne 0) { throw 'consumer check failed' }
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw 'consumer lint failed' }
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline --test message_configuration
if ($LASTEXITCODE -ne 0) { throw 'consumer tests failed' }
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
if ($LASTEXITCODE -ne 0) { throw 'consumer metadata failed' }
```

Inspect metadata for one independent edition 2024 library member and the
sole framework path dependency. Compare exact source bytes and SHA256.
The [focused review](verification/MESSAGE_CONFIGURATION_REVIEW.md) records
the actual package path, commands, results and evidence limits.

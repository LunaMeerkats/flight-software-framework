# Retain configuration results during output

Use one retained typed result and an accepted-byte cursor when a serial host
needs to choose whether to resume output after an error. The complete
public-only consumer is
[configuration_result_output.rs](../tests/configuration_result_output.rs):

```text
cargo test --locked --test configuration_result_output
```

The [original configuration-command example](CONFIGURATION_COMMANDS.md)
demonstrates a different, terminal file-driver error policy. This separate
consumer shows how existing public APIs support retained output without
changing that driver or adding a framework output service.

## Keep activation and presentation separate

The command callback stages one application-owned non-Copy request. A later
exclusive host turn takes it and attempts configuration replacement. The host
retains the exact typed result with its correlation value, including a semantic
rejection. A rejected candidate leaves the active snapshot and Running state
unchanged; it does not become a returned callback failure.

Controller dispatch defers while either request or result storage is occupied.
Activation checks result capacity before taking a request or invoking validation.
These gates preserve queued FIFO commands and prevent overwriting pending state.
Healthy peer work remains a separate selectable turn and can observe the active
configuration while result output is deferred.

This consumer uses two-byte `[correlation, percent]` commands and one-byte
configuration, validated in 0..100. It reserves two controller inbox records
and one unsubscribed peer inbox record. The application request and host result
each have capacity one; the render array holds 192 bytes. The rejection owns
one fixed `Box<[u8; 1]>` context, which the tests use to check allocation identity.
Growable scripted-writer observations are test fixtures, outside these bounds.

## Resume only the unaccepted suffix

One presenter owns its writer, result, fixed render buffer and accepted-byte
cursor. It renders into bounded storage. Each explicit output turn performs at
most one writer call against the remaining suffix. Short acceptance advances
only that prefix; a later turn offers the next suffix to the same owned writer.

An I/O error, including Interrupted or WouldBlock, returns without retry and
preserves the original error, result, rendered bytes and prior cursor. Zero
acceptance becomes WriteZero; a count larger than the offered slice becomes
InvalidData before any cursor arithmetic. A broken writer's external effects
cannot be inferred or undone from its invalid count.

Only full acceptance moves the original typed result to the caller and frees
its slot. The host can then dispatch and activate a later command explicitly.
Flush is a separate operation; a flush error cannot restore an already returned
result. Acceptance and flush describe local writer behavior, not remote
processing, physical delivery or durable activation.

## Verify identical source independently

From the framework checkout in PowerShell, create a separate integration-test
package with only a path dependency on the library:

```powershell
$framework = (Get-Location).Path
$consumer = Join-Path $env:TEMP ('rff-configuration-result-' + [guid]::NewGuid().ToString('N'))
cargo +1.98.0 new --lib --edition 2024 --vcs none $consumer
if ($LASTEXITCODE -ne 0) { throw 'consumer creation failed' }
cargo +1.98.0 add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
if ($LASTEXITCODE -ne 0) { throw 'dependency setup failed' }
New-Item -ItemType Directory -Path "$consumer/tests" | Out-Null
Copy-Item -LiteralPath "$framework/tests/configuration_result_output.rs" -Destination "$consumer/tests/configuration_result_output.rs"
cargo +1.98.0 check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
if ($LASTEXITCODE -ne 0) { throw 'consumer check failed' }
cargo +1.98.0 clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw 'consumer lint failed' }
cargo +1.98.0 test --manifest-path "$consumer/Cargo.toml" --locked --offline
if ($LASTEXITCODE -ne 0) { throw 'consumer tests failed' }
cargo +1.98.0 metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
if ($LASTEXITCODE -ne 0) { throw 'consumer metadata failed' }
Get-FileHash -Algorithm SHA256 -LiteralPath "$framework/tests/configuration_result_output.rs", "$consumer/tests/configuration_result_output.rs"
```

Inspect metadata for one independent edition-2024 library workspace member,
the sole framework path dependency, two graph packages and no framework
dependencies. Compare exact source bytes as well as SHA256. The
[focused review](verification/CONFIGURATION_RESULT_OUTPUT_REVIEW.md) records
the actual path, commands, results, source identity and review limits.

This fixed host policy retains no backlog of results and creates no hidden
retry loop or worker. Calls must return; finite state and one-call output turns
establish no deadline. Dropping the host abandons its retained state. Durable
replay, concurrent orchestration and a general output service require separate
contracts and evidence. [ADR-0063](adr/0063-retained-configuration-result-output.md)
records the alternatives and revisit conditions.

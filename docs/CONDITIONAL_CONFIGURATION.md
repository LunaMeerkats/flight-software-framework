# Activate a request only against its expected snapshot

Use the [public-only consumer](../tests/conditional_configuration.rs) when a
command depends on the configuration observed during dispatch. The command
stages its candidate and that snapshot's acceptance revision. On a later
serial host turn, compare the saved revision with `revision()` on the view
returned by `MessagingRuntime::configuration()` before ordinary replacement.
Keep the comparison and replacement together under exclusive host ownership.

This is an optional mission policy built from existing APIs. The runnable
[configuration-command example](CONFIGURATION_COMMANDS.md) continues to apply
unconditional replacement on its explicit activation turn.

## Meaning of the comparison

| Change between dispatch and activation | Result |
| --- | --- |
| No accepted change | Attempt replacement through the retained validator. |
| Accepted replacement | Conflict with expected and current revisions. |
| Accepted replacement containing identical bytes | Conflict: this is a new acceptance. |
| Rejected replacement | Attempt replacement: the expected snapshot remains active. |
| Replacement followed by rollback to the expected revision | Attempt replacement deliberately. |

The guard asks whether the expected accepted snapshot is active now. It does
not detect every intervening change. Rollback restores the original revision;
the next accepted replacement still allocates above the revision high-water
mark. Equal revision numbers from different tables carry no identity guarantee.
This consumer keeps the same table in one serial owner throughout its session.

Expectations are captured during dispatch, so a command enqueued before a
replacement observes the newer snapshot if dispatched afterward. An ingress
protocol carrying an expected revision would need a separate contract.

## Ownership and errors

One non-Copy controller request and one non-Copy host result bound this
configuration handoff. Controller dispatch defers while either slot is occupied.
Activation defers without taking the request while a result remains or the
requester is not Running. Healthy peer turns remain selectable.

On a mismatch, the host takes the request into one explicit conflict result
containing its correlation and expected/current revisions. It does not invoke
the validator, modify configuration or consume a revision. Draining that result
does not retry the candidate; a new command must establish a new expectation.
On a match, the result preserves ordinary replacement's exact typed success
or error. Validation failure leaves the requester Running and retains existing
configuration and rollback history.

A stopped request retains its original expectation. After restart, activation
rechecks the current snapshot rather than refreshing the expectation silently.
A terminally Failed requester retains its staged effect and defers activation.
This is explicit local ownership, not recovery, authentication, deduplication,
remote acknowledgement, durable activation or a concurrent transaction.
Callbacks and validators must return; storage bounds do not impose deadlines.
The tests reuse the application type for a peer with its own request slot;
one history dispatches a peer command to observe selected-inbox retention.
That peer slot is separate from the controller's host activation policy.

## Verify identical source independently

From the framework checkout in PowerShell:

```powershell
cargo test --locked --test conditional_configuration
if ($LASTEXITCODE -ne 0) { throw 'focused tests failed' }
$framework = (Get-Location).Path
$consumer = Join-Path $env:TEMP ('rff-conditional-configuration-' + [guid]::NewGuid().ToString('N'))
cargo new --lib --edition 2024 --vcs none $consumer
if ($LASTEXITCODE -ne 0) { throw 'cargo new failed' }
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
if ($LASTEXITCODE -ne 0) { throw 'cargo add failed' }
New-Item -ItemType Directory -Path "$consumer/tests" | Out-Null
Copy-Item -LiteralPath "$framework/tests/conditional_configuration.rs" -Destination "$consumer/tests/conditional_configuration.rs"
Get-FileHash -Algorithm SHA256 -LiteralPath "$framework/tests/conditional_configuration.rs", "$consumer/tests/conditional_configuration.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
if ($LASTEXITCODE -ne 0) { throw 'consumer check failed' }
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw 'consumer lint failed' }
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline --test conditional_configuration
if ($LASTEXITCODE -ne 0) { throw 'consumer tests failed' }
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
if ($LASTEXITCODE -ne 0) { throw 'consumer metadata failed' }
```

Inspect one independent edition-2024 library workspace member and the sole
framework path dependency. Compare exact source bytes in addition to SHA256.
The [focused review](verification/CONDITIONAL_CONFIGURATION_REVIEW.md) records
actual commands, lineage histories, package path and source/diff review.
This controlled consumer does not establish general adoption or API stability.

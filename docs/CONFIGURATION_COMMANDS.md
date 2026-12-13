# Request configuration from a command

Use a staged application-owned request when a command needs configuration
activation after its callback returns. The complete runnable public-only
consumer is [configuration_commands.rs](../examples/configuration_commands.rs):

```text
cargo test --locked --example configuration_commands
cargo run --locked --example configuration_commands
```

## Follow one request through explicit turns

The mission starts two applications with schema 1 and a percentage setting.
A three-byte command carries a caller-provided correlation byte, schema byte
and percentage candidate. The controller checks framing and stages one owned
request. It reads the configuration active at dispatch; staging changes no table.

A separate activation turn takes the request through the application's shared
method, ends that borrow, then calls the existing exclusive
MessagingRuntime::replace_configuration. The retained validator requires schema
1 and a percentage in 0..100. Acceptance retains the new revision; rejection
retains the exact RuntimeConfigurationError. Either result retains the request's
correlation byte. Semantic rejection leaves the application Running.

The host takes its result explicitly before dispatching the next controller
command. The result records local replacement only. Later explicit message and
work callbacks observe the active accepted snapshot. Earlier copied observations
retain their original values. Rollback uses the existing consume-once lineage.

## Read one command from a file

Pass one optional file path to run the same staged command path with actual
input. The file contains exactly three binary bytes: correlation, schema and
percentage. For example, create correlation 7, schema 1, percentage 75:

```powershell
$requestFile = Join-Path $env:TEMP ('rff-configuration-' + [guid]::NewGuid().ToString('N') + '.bin')
[System.IO.File]::WriteAllBytes($requestFile, [byte[]](7, 1, 75))
cargo run --locked --example configuration_commands -- $requestFile
if ($LASTEXITCODE -ne 0) { throw 'configuration command failed' }
```

The file reader returns an owned request without accessing the runtime. Four
inline scratch bytes hold one complete frame and an overflow probe. Short
reads continue; a nonempty-buffer zero read must be observed before admission.
Empty/truncated input and a fourth byte are input errors. Impossible reported
counts are rejected before indexing. Every read error, including Interrupted
and WouldBlock, propagates with its original I/O source; the reader does not
retry errors. At most four conforming read calls occur, but each must return.

The driver then enqueues the command, dispatches the controller, activates on
a separate host turn, takes/presents the correlated result and invokes later
peer observations. A complete `[7, 1, 101]` command reaches normal semantic
rejection; it leaves revision 1 / percentage 40 active and both applications
Running until shutdown. A framing/read error reaches none of those command
turns. Extra command-line arguments fail before opening input.

On normal completion, including semantic rejection, the file driver stops
both applications and flushes the writer. Other errors propagate without
automatic retry or guaranteed teardown. Input errors abandon the candidate;
retry needs a fresh/reset source. A file may grow after observed EOF, so this
does not establish an atomic filesystem snapshot. Output can have accepted a
prefix before failure; the result was already taken before presentation.

The no-argument scenario retains its original output and behavior. This input
format is a local example contract, not a wire protocol. See
[ADR-0062](adr/0062-configuration-command-file.md) for alternatives and limits.

## Retain bounded ownership

The two application inboxes each hold at most two messages. The payload bound
is four bytes, allowing the callback to reject an extra-byte command frame.
A valid configuration command uses three bytes.

The application owns one non-Copy request in `Cell<Option<Request>>`; the host
owns one result. Controller dispatch waits while either slot is occupied, so
queued commands stay in their inbox and obey its existing finite full policy.
An occupied result also prevents activation from taking or replacing a request.
Idle activation performs no replacement and allocates no revision.

Activation requires the requester to be Running. Stop retains the staged
request and defers activation; explicit restart resumes it. A terminal Failed
requester remains deferred with its request retained. A host abandoning that
request can explicitly take and dispose of it through the application method.
This is mission policy; framework lifecycle cleanup does not erase arbitrary
application-owned effects. Healthy peer work/message turns remain selectable.

Malformed frames return a typed callback error, invoking ordinary terminal
failure and selected inbox cleanup. The application's full-slot callback guard
also preserves the earlier request before returning an error if a host bypasses
the dispatch gate. The example demonstrates that defensive path in tests.

## Verify identical source independently

Run this PowerShell recipe from the framework checkout:

```powershell
$framework = (Get-Location).Path
$consumer = Join-Path $env:TEMP ('rff-configuration-commands-' + [guid]::NewGuid().ToString('N'))
cargo new --bin --edition 2024 --vcs none $consumer
if ($LASTEXITCODE -ne 0) { throw 'cargo new failed' }
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
if ($LASTEXITCODE -ne 0) { throw 'cargo add failed' }
Copy-Item -LiteralPath "$framework/examples/configuration_commands.rs" -Destination "$consumer/src/main.rs"
Get-FileHash -Algorithm SHA256 -LiteralPath "$framework/examples/configuration_commands.rs", "$consumer/src/main.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
if ($LASTEXITCODE -ne 0) { throw 'consumer check failed' }
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw 'consumer lint failed' }
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline
if ($LASTEXITCODE -ne 0) { throw 'consumer tests failed' }
cargo run --manifest-path "$consumer/Cargo.toml" --locked --offline
if ($LASTEXITCODE -ne 0) { throw 'consumer run failed' }
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
if ($LASTEXITCODE -ne 0) { throw 'consumer metadata failed' }
```

Inspect metadata for one independent edition-2024 binary member and the sole
framework path dependency. Compare exact source bytes/SHA256 and deterministic
stdout. The [focused review](verification/CONFIGURATION_COMMANDS_REVIEW.md)
records actual commands, package path, results and review limits.

Run the independent binary with the same file as well:

```powershell
cargo run --manifest-path "$consumer/Cargo.toml" --locked --offline -- $requestFile
if ($LASTEXITCODE -ne 0) { throw 'consumer file command failed' }
```

Compare both binaries on accepted and schema/range-rejected frames, empty and
truncated files, a fourth byte, a missing file and extra arguments. Semantic
rejection completes normally; malformed input and I/O failures exit with an
error. Keep these observed outcomes separate from the fixed default scenario.

The mission format and correlation byte supply no session identity,
authentication, duplicate suppression, remote acknowledgement or reliable
transport. Request acceptance, activation, later observation and local result
taking are separate facts. Callbacks, validators and writers must return;
finite storage does not prove a deadline, recovery, physical delivery or
durability. The demonstration takes results before printing and propagates
writer errors; it adds no partial-write recovery or cleanup-on-error policy.
The consumer adds no mutable callback context or library service.

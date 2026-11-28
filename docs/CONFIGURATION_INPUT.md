# Load bounded configuration from host input

Run the public-only consumer and its tests:

```text
cargo run --locked --example configuration_input
cargo test --locked --example configuration_input
```

[The source](../examples/configuration_input.rs) reads a complete finite input,
validates it through the runtime-owned configuration table, and explicitly runs
work afterward. The library remains experimental and unpublished.

## Read one complete candidate

This mission uses exactly two binary bytes: schema version 1 followed by a
percent from 0 to 100. It is a local example format. Create and load a file in
PowerShell from the framework checkout:

```powershell
$candidate = Join-Path $env:TEMP ("rff-configuration-" + [guid]::NewGuid().ToString("N") + ".bin")
[System.IO.File]::WriteAllBytes($candidate, [byte[]](1, 75))
cargo run --locked --example configuration_input -- $candidate
```

The same loader accepts std::io::Read. Three inline bytes hold the candidate
and one overflow probe. Short reads accumulate into the unused suffix. Only
an observed Ok(0) from a nonempty buffer completes the input; filling the two
permitted bytes does not prove EOF. An overflow byte rejects the candidate
immediately without reading the rest of an oversized or endless source.

Every returned I/O error, including Interrupted and WouldBlock, abandons the
local candidate and preserves the original io::Error. Impossible reported read
counts are rejected before indexing. With compliant positive counts, at most
three read calls occur: two one-byte reads plus EOF, or three one-byte reads
ending in overflow. Each read must return; this is no wall-clock bound.
Retry after failure requires reopening or explicitly resetting the source.
Reading its remaining suffix would not reconstruct the abandoned candidate.

## Activate between callbacks

Only complete bounded input reaches Runtime::replace_configuration. The same
retained validator checks initial and replacement length, version and percent.
Input and validation rejection preserve the active snapshot, rollback history
and revision high-water mark. No work callback runs as part of loading.

The host separately calls work. The application records the configuration
revision and percent it observes; shared application lookup reads that ordinary
owned field. Activation does not rewrite the earlier work observation.
Rollback restores the prior snapshot with its original revision and consumes
the rollback slot. A later acceptance receives a fresh revision above the
existing high-water mark. The default demonstration prints these separate steps.

File mode propagates loading, callback and output errors to the process exit.
Its explicit stop is reached after successful loading, work and output. The
default demonstration handles its expected validation rejection and continues.

The host interprets its first EOF observation as the end of one input. A file
can change during or after reading, and a reader can later produce more bytes.
This recipe verifies observed bytes, not an atomic filesystem snapshot,
authenticity, persistence, recovery or external delivery. The table's bounded
snapshots do not bound caller-owned I/O implementations or their error storage.
[ADR-0049](adr/0049-bounded-host-configuration-input.md) records the design.

## Verify identical source independently

From the framework checkout in PowerShell:

```powershell
$framework = (Get-Location).Path
$consumer = Join-Path $env:TEMP ("rff-configuration-input-" + [guid]::NewGuid().ToString("N"))
cargo new --bin --edition 2024 --vcs none $consumer
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
Copy-Item -LiteralPath "$framework/examples/configuration_input.rs" -Destination "$consumer/src/main.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo run --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo run --manifest-path "$consumer/Cargo.toml" --locked --offline -- $candidate
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
Get-FileHash -Algorithm SHA256 -LiteralPath "$framework/examples/configuration_input.rs", "$consumer/src/main.rs"
```

Compare exact bytes and stdout for default and file execution. Inspect one
independent edition-2024 binary workspace member, the sole framework path
dependency, two graph packages and no framework dependencies. The
[focused review](verification/CONFIGURATION_INPUT_REVIEW.md) records actual
paths, commands and results. This verifies the controlled consumer, not general
adoption, API stability or operational suitability.

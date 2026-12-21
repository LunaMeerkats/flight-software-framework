# Send ordinary-work output to two subscribers

Use a fixed per-destination acceptance ledger when ordinary-work output must be
offered to two subscribers and one may be full or unavailable. The public-only
[complete consumer](../tests/work_fanout.rs) joins configuration-stamped work,
application-owned output transfer and targeted publication through existing APIs:

```text
cargo test --locked --test work_fanout
```

Start with [single-subscriber work output](ORDINARY_WORK_OUTPUT.md) and
[owned output](OWNED_OUTPUT.md) for simpler ownership policies. This integration
adds no library service or generic reliable transport.

## Keep each ownership step explicit

One producer stages a non-Copy record containing the configuration revision and
value observed during ordinary work. A separate handoff takes that record
through the application's shared method and moves it into one host fan-out slot.
Replacing configuration while output is retained does not rewrite that record.
Only later producer work sees the replacement snapshot. The local payload is
nine bytes: the little-endian u64 revision followed by the value byte.

The host retains the record and two initially false acceptance flags for exactly
two fixed subscribers. Each transfer turn selects one target. An already accepted
target receives no publication call. Delivered sets only the selected flag;
InboxFull, Unavailable or a typed publication error leaves owned state retained.
After both inboxes accept, the host clears its slot and may request new work.
No turn broadcasts or loops until capacity returns.

New producer work waits while its application output or the host fan-out slot is
occupied. Each subscriber owns one output slot; its host dispatch turn waits
while that slot is occupied. Explicit output taking permits a later dispatch.
These gates keep backpressure ordinary host policy rather than invoking the
callbacks' defensive full-slot failures. The original strict callback contracts
remain available if a host bypasses a gate.

## Interpret acceptance precisely

Flags record inbox enqueue history only. The two subscribers can accept on
different turns; this is not an atomic operation. A stopped target rejects a new
offer as Unavailable. An explicit restart can permit a later offer to that
unaccepted target while the healthy peer remains selectable.

If a subscriber accepts and is then stopped before dispatch, stop can clear that
copy. Its flag remains accepted, and the retained record is never reoffered to
that subscriber after restart. Both flags can eventually be true even though one
subscriber never processed the record. Normal transfer completion means
all intended inboxes accepted once, not all callbacks completed successfully.
Choose a different, explicitly bounded acknowledgement/loss policy if processing
must be tracked; resetting these flags would silently change the replay policy.

Typed topology errors leave the record and flags available for diagnosis. The
fixed topology is a construction invariant; the error test deliberately violates
it. Do not reinterpret a topology error as ordinary capacity deferral or repair
target identities automatically. IDs remain local to their owner.

## End an incomplete fan-out after failure

A stopped subscriber can restart. A subscriber in `Failed` cannot. Both
return `Unavailable`, so a retry loop based on that status alone can
block the producer forever.

When the host is ready to handle an incomplete record, call
`mission.take_failed_fanout()` as a separate turn. It checks at most
two lifecycle states, skipping accepted targets.

| Result | Host action |
| --- | --- |
| `Ok(None)` | The slot is empty or a remaining subscriber can still accept. Continue normal transfers, draining or restart as appropriate. |
| `Ok(Some(pending))` | Every remaining subscriber has failed. Handle the returned record and flags as an incomplete result. The host slot is now free. |
| `Err(error)` | Investigate the failed lookup. The original record and flags remain in place. |

For example, if the first subscriber fails and the second is full,
drain the second inbox and retry that subscriber. After it accepts,
the explicit take returns the original record with flags
`[false, true]`. Even if stop clears the second copy, its flag stays
true. If both fail before acceptance, both flags stay false.

The take sends nothing. It neither repairs the failed subscriber nor
removes it from future fan-outs. Each new record starts with two false
flags. Handle each returned result before taking another, or provide
bounded storage and a full-slot policy outside this consumer.

## Verify the identical consumer independently

Run from the framework checkout:

```powershell
$framework = (Get-Location).Path
$consumer = Join-Path $env:TEMP ('rff-work-fanout-' + [guid]::NewGuid().ToString('N'))
cargo new --lib --edition 2024 --vcs none $consumer
if ($LASTEXITCODE -ne 0) { throw 'cargo new failed' }
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
if ($LASTEXITCODE -ne 0) { throw 'cargo add failed' }
New-Item -ItemType Directory -Path "$consumer/tests" | Out-Null
Copy-Item -LiteralPath "$framework/tests/work_fanout.rs" -Destination "$consumer/tests/work_fanout.rs"
Get-FileHash -Algorithm SHA256 -LiteralPath "$framework/tests/work_fanout.rs", "$consumer/tests/work_fanout.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
if ($LASTEXITCODE -ne 0) { throw 'consumer check failed' }
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw 'consumer lint failed' }
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline
if ($LASTEXITCODE -ne 0) { throw 'consumer tests failed' }
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
if ($LASTEXITCODE -ne 0) { throw 'consumer metadata failed' }
```

Inspect one independent edition-2024 library workspace member, its sole framework
path dependency, exact source bytes and SHA256. The
[focused review](verification/WORK_OUTPUT_FANOUT_REVIEW.md) records the actual
package, commands, tests and quality/diff review. [ADR-0061](adr/0061-work-output-fanout.md)
compares this consumer with broadcast replay and a generic library service.

The logical bounds are one staged producer record, one retained fan-out record,
two flags, two capacity-one subscriber inboxes and two output slots. The producer
also has an unsubscribed capacity-one inbox. These logical counts do not
bound total process bytes or establish callback deadlines. There is no background
retry, dynamic topology, backlog, duplicate suppression across new records,
durable output or recovery guarantee. Callbacks must return. This remains an
experimental host integration, with the [project's scope](CHARTER.md#safety-maturity-and-affiliation).

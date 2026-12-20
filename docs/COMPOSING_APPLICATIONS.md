# Compose independently implemented applications

This second controlled consumer shows how a host can reuse two distinct
application implementations in one runtime. Start with the
[single-application quickstart](GETTING_STARTED.md) for dependency setup and
basic lifecycle/report semantics. The library remains experimental, unpublished
and provisional. It is not flight-qualified, safety-certified, NASA-affiliated
or operationally suitable. It claims no compatibility with cFS, CCSDS or an RTOS;
no TRL is proven.

## Run the composition

From the framework checkout:

```text
cargo test --locked --example composition
cargo run --locked --example composition
```

The [complete source](../examples/composition.rs) imports public library APIs and
`std` only. It does not load private sample modules. The host starts a relay and
an output application, publishes a percentage command, explicitly dispatches the
relay to publish to the output inbox, then dispatches the output and drains its
single host slot. The host also selects ordinary work, stop and restart.

Expected stdout:

```text
Experimental host composition; not flight-qualified or safety-certified.
No NASA affiliation, demonstrated TRL, operational suitability, or compatibility.
relay -> sink -> host output: [42, 7]
```

## Run a burst without losing queued commands

Use the same two applications with a different host loop.

```text
cargo run --locked --example composition -- --burst
```

The host offers 9, 42, 7 and 100, one before each of the first four turns.
Each row shows how many messages remain in each inbox after one action.
These three turns show why the host needs to check two different places.

```text
turn  2  relay=1  sink=0  staged
turn  3  relay=1  sink=1  forwarded
turn  4  relay=2  sink=1  drained 9
```

On turn 2 the sink writes 9 to the host slot, freeing its inbox. On turn 3
the relay can already forward 42 to that inbox. On turn 4 both inboxes
are full and 9 still occupies the slot. Dispatching either head now
would fail its application. The host takes 9. The queued commands 7 and 100
stay in order behind the accepted 42.

In the example, call `dispatch_ready` with the two IDs returned by
`compose` in their original order. Both functions belong to the example.
Handle the result before the next turn.

| Result | What happened | Host action |
| --- | --- | --- |
| `Staged` | The sink moved its oldest input into the empty output slot. | Leave it for an explicit drain. |
| `Forwarded` | The relay sent one command to the empty inbox of the Running sink. | Keep any earlier host output. |
| `DrainRequired` | The slot is occupied and either the sink inbox is full or both inboxes are empty. Neither queue changed. | Take the output when ready. Rechecking alone makes no progress. |
| `SinkUnavailable(state)` | The relay keeps its command because the sink is not Running. | Start a Registered sink or restart a Stopped one. A Failed sink needs an explicit decision about the remaining input. |
| `Idle` | Both queues and the slot are empty. | End the burst or admit more input. |

The host checks the actual slot borrowed by the sink. It gives queued
sink input priority and checks lifecycle before forwarding. Validation
still happens in the selected callback. A malformed head can wait behind
an occupied slot, then fail normally. The original typed dispatch error
and exact count of additional discarded messages pass through the host.

The fixed run allows twelve turns for four forwards, four sink callbacks
and four drains. The remaining drains produce 42, 7 and 100 on turns 7,
10 and 12. The driver checks the drain count, stops both applications
with empty inboxes and flushes the trace. An unexpected turn or error
ends this run. A writer can accept a prefix before failing, and the host
does not restore a value it already took. Unknown modes and extra arguments
after `--burst` produce a usage error before startup.

This works for one serial host, one distinct output subscriber, one send
per valid command and a one-message sink inbox. The observations reserve
nothing. A later stop can clear accepted input, and a host that never
drains can stall both applications. See [ADR-0066](adr/0066-composition-burst.md).

## Try your own commands

Supply one or more percentages from 0 through 100. Use one to three ASCII
digits per value. Leading zeros are fine.

```text
cargo run --locked --example composition -- --commands 9 42 7 100 53 0
```

Watch the relay count at the end of each turn.

```text
turn  4  relay=2  sink=1  drained 9
turn  5  relay=2  sink=0  staged
turn  6  relay=1  sink=1  forwarded
turn  7  relay=2  sink=1  drained 42
```

Taking 9 frees the output slot. Staging 42 frees the sink inbox.
Forwarding 7 finally frees a relay slot. Only then, at the start of
turn 7, does the host take 53 from the iterator. The last argument, 0,
waits until turn 10. All six values drain in input order over 18 turns.

The same `run_commands` loop drives both modes. It checks
[`is_inbox_full(relay_id)`](INBOX_INSPECTION.md#check-for-a-full-inbox)
before pulling a value. The trace still uses `pending` after each action.
When full, skip intake and still run `dispatch_ready`. Skipping the whole
turn would leave the relay full. Check the publication report even after
observing space. This works because this host alone controls the runtime.
The argument iterator supplies the count for the checked three-turn budget
per command. The host keeps no extra parsed list or retry slot. The process
may already hold all arguments in memory.

**A bad value ends the run when the host reaches it.** Replace 53 with 101
and the trace ends after turn 6 with an error naming command 5. The host
has already drained 9. It abandons 42 in the slot, 7 in the sink inbox
and 100 in the relay, without publishing 101 or parsing 0. There is no
batch rollback or automatic retry. If your source must advance before
space is available, see the [command session](COMMAND_SESSION.md) for
an example that retains a pending command. [ADR-0067](adr/0067-composition-admission.md)
explains the choice for this loop.

## Keep reusable applications separate from mission policy

`Runtime<A>` stores one concrete `A`. Each application struct implements
`Application` and `MessagingApplication` independently. `MissionApplication`
holds either struct and delegates `start`, `work`, `stop`, `restart` and
`handle_message` by matching the active variant. The contained values remain
the same through stop and in-place restart. Borrowed host observations belong
to the caller and outlive the runtime.

The wrapper is mission code: it chooses this application's set, shared topic
enum and one-byte payload bound. Its applications communicate through the
message context, without calling each other. Only message callbacks receive
publication access; ordinary work receives immutable configuration and its
runtime-local identity through `ApplicationWorkContext::application_id()`.

Distinct associated error types need a common mission vocabulary. The
`MissionError` variants wrap each concrete message error, and `Error::source`
returns the underlying cause. Callers can match the typed variant or inspect
the framework wrapper's source chain. No string conversion is needed to retain
the failure's application identity or cause. Lifecycle/work methods in this
recipe are infallible; combining distinct errors for those operations requires
equivalent operation-specific mapping and is outside this demonstrated pair.

The explicit wrapper keeps all five delegation bodies visible. A public sum
adapter might reduce repeated code after more consumers establish common
semantics. [ADR-0027](adr/0027-independent-application-composition.md) compares
that option and trait-object erasure. One working pair does not establish a
general-purpose composition API or application interoperability.

## Resource and failure policy

The mission fixes two runtime records and one inbox per registered application.
The relay inbox holds two commands; the sink inbox holds one output message.
Both reject the newest delivery when full, retaining previously queued values.
Inbox positions follow registration order and attachment precedes start. Each
message has at most one payload byte. The output slot holds at most one byte;
the caller must drain it before another successful output callback. Logical
queue counts do not bound the entire process, callback allocation or duration.
The mission enum occupies inline storage for its largest variant plus overhead;
applications, errors and publication reports may own additional allocations.

The relay inspects the callback publication report. An incomplete publication
is a typed relay failure under this recipe's deliberately strict policy. A
returned callback error enters terminal `Failed` and clears the selected queued
inputs; a healthy peer retains accepted messages and can still dispatch. A full
output slot produces a different concrete output error while retaining the old
slot value. Neither policy retries automatically or reverses earlier effects.
Restart is available from `Stopped`, not `Failed`. Panics, hangs and allocator
exhaustion remain outside cooperative containment.

Choose that strict policy deliberately. The [command outcome guide](COMMAND_OUTCOMES.md)
shows existing consumers that return successful callbacks with negative local
decisions, and separates command acceptance from dispatch and publication.

Setup failures end the one-shot demo. Registration/attachment wrappers are
consumed locally for diagnostics; integrating hosts can recover their owned
values as explained in the quickstart guide. Every successful publication still
needs outcome inspection; a successful call does not guarantee all destinations
accepted a message. In-process output observation does not prove physical I/O.

## Verify the independent package

Use a new directory outside the checkout. These PowerShell commands create an
independent binary with this library as its only direct dependency:

```powershell
$framework = (Get-Location).Path
$consumer = Join-Path (Split-Path $framework -Parent) 'rff-composition-consumer'
cargo new --bin --edition 2024 --vcs none $consumer
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
Copy-Item -LiteralPath "$framework/examples/composition.rs" -Destination "$consumer/src/main.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo run --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo run --manifest-path "$consumer/Cargo.toml" --locked --offline -- --burst
cargo run --manifest-path "$consumer/Cargo.toml" --locked --offline -- --commands 9 42 7 100 53 0
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
Get-FileHash -Algorithm SHA256 "$framework/examples/composition.rs", "$consumer/src/main.rs"
```

Stop after any failed command and inspect the error before continuing. Cargo add
creates the initial independent lockfile. Metadata should show one independent
workspace member, two graph packages and only the library path dependency; the
two source hashes should match. No extra maintained workspace crate is needed.

The [focused review](verification/COMPOSITION_REVIEW.md) records actual commands,
source identity, failure observations and autonomous Codex review for
RFF-LIB-REQ-002. Evidence covers this controlled consumer, not external adoption,
API stability, release readiness or operational use.

# Plan host resources and handle setup failures

Choose capacities for the data your host can retain at the same time. A bounded
inbox limits queued message records; it does not bound application allocations,
retained reports, output, stack usage or callback duration. This guide describes
the current experimental host implementation and its provisional APIs. The
[scope limitations](CHARTER.md#safety-maturity-and-affiliation) still apply.

## Inventory the owners

The table describes framework-owned storage. Mission callbacks, topic equality,
validators, clocks, error values and writers can have their own resource use and
effects. An operation that invokes them is not covered by a whole-operation
allocation or duration guarantee.

| Owner or value | Configured storage | Operation and retention policy |
| --- | --- | --- |
| [LifecycleRegistry](../src/lifecycle.rs) or [Runtime](../src/runtime.rs) | A positive application-record limit, reserved at construction. Runtime records also own application values. | Registration stops at the logical limit. Stop, failure and in-place restart retain records and application values. Callbacks decide any internal resource cleanup; the framework does not remove the application. A standalone registry stores lifecycle records, not applications. |
| [Message](../src/messaging.rs) | One inline payload array of `MAX_PAYLOAD_BYTES`, a used length and a topic. | Construction copies borrowed payload bytes without allocating payload storage. A shorter payload still has the full array. Every queued copy has its own array. Zero payload capacity permits empty payloads. |
| [MessageBus](../src/messaging.rs) and [MessagingRuntime](../src/messaging_runtime.rs) | Setup reserves endpoints, copied topic lists and a positive message limit for each inbox. The messaging owner additionally reserves one dispatch-state entry per registered application and owns the original runtime. | Full inboxes retain older messages and reject the new copy. Registration is frozen after runtime attachment. Dispatch reuses its state storage and can hold one dequeued in-flight message in addition to queued copies, including copies published during the callback. |
| [PublishReport](../src/messaging.rs) | Each broadcast call attempts to reserve an outcomes vector for every matching destination, including full or unavailable destinations. | Report reservation precedes all enqueue attempts. The returned report belongs to the caller; retaining reports adds storage outside inbox limits. `publish_to` creates no report or retry history. |
| [EventQueue](../src/events.rs) | A positive event-record limit, reserved at construction. | Emit/filter/dequeue do not grow queue storage. A full queue rejects the new event and keeps older events. Dequeued events, failure-event wrappers and host retry/output slots are additional caller-owned records. |
| [WorkSchedule](../src/scheduling.rs) | Construction copies the entire finite agenda into reserved storage; an empty agenda is valid. | Inspection, release and explicit head disposal do not grow storage. Consumption advances a cursor; all original entries and the agenda allocation remain until the schedule is dropped. `remaining()` counts unconsumed work, not allocated storage. |
| [PeriodicWork](../src/scheduling/periodic.rs) | One optional next release and a positive interval, inline. | Polling adds no agenda or history storage. Late polling coalesces missed intervals. Released items retained by the host are outside the cursor's bound. |
| [ConfigurationTable](../src/configuration.rs) | At most two retained snapshots, each with an inline `MAX_BYTES` array, plus revision bookkeeping and the validator function. | Replacement can also hold one bounded candidate. The table itself allocates no heap storage; input buffers, snapshot clones, validator effects/errors and compiler temporaries are outside this retention count. Large inline bounds can exhaust stack space. |

These are logical limits, not exact allocator capacities or a byte budget.
Rust's [Vec reservation](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.try_reserve_exact)
and [VecDeque reservation](https://doc.rust-lang.org/std/collections/struct.VecDeque.html#method.try_reserve_exact)
may receive more space than requested. Queue dequeue/clearing reuses reserved
storage. Neither an empty inbox nor a complete agenda means its backing storage
has been released. Copies and caller-owned values need separate accounting.

## Keep the owner when setup fails

Inspect typed errors before converting them to a text diagnostic. Consuming a
wrapper to extract only its cause also drops any preserved owner in that wrapper.

| Failed operation | What the caller still owns | Recovery operation |
| --- | --- | --- |
| `Runtime::new` | No runtime was constructed. | Inspect `RuntimeCreateError`; choose a valid, supportable record count before a new attempt. |
| `Runtime::with_configuration` | The unchanged validated table is inside `RuntimeConfigurationCreateError`, including its revision and rollback lineage. | Inspect `kind()` and `configuration()`; consume `into_configuration()` for a deliberate new construction attempt. |
| `Runtime::register` at capacity | The caller retains the runtime separately; `RuntimeRegistrationError` owns the rejected application. | Inspect `capacity()` and recover with `into_application()`. Existing records are unchanged; this runtime cannot grow its configured limit. |
| `MessagingRuntime::new` | `MessagingRuntimeCreateError` owns the unchanged original runtime. No partial messaging owner is returned. | Inspect `kind()` and `runtime()`, then use `into_runtime()` for corrected attachment while every application is still Registered. |

The [quickstart recovery recipe](GETTING_STARTED.md#correct-a-rejected-inbox-before-startup)
demonstrates correction with an application borrowing a host output slot.
Keeping the concrete wrapper avoids erasing that recovery path. Standalone bus,
event-queue and schedule constructors return typed configuration/reservation
errors; their borrowed configuration/agenda inputs remain caller-owned.
An application that has already started cannot return to Registered through
stop/restart; that attachment error requires composing a fresh runtime.

An oversized `Message::try_new` payload returns only the length error. Its
payload input was borrowed, but its topic argument was passed by value and is
not returned. Configuration validation likewise borrows its input. Rejected
replacement preserves retained table state; `ConfigurationError::Rejected`
contains the validator's concrete error. Oversized input skips validation.

## Select publication and failure policy

For broadcast, `Err(PublishError::ReportAllocationFailed)` means no inbox was
changed by that call. `Ok(PublishReport)` still requires inspecting destination
outcomes: it can describe partial acceptance, all destinations unavailable/full,
or no subscribers. The borrowed message remains with the caller. For selective
retry, keep a bounded acceptance ledger and re-offer only rejected destinations;
[targeted publication](SELECTIVE_PUBLICATION.md) does not allocate that ledger
for you. Repeated attempts can enqueue duplicates.

An inbox limit counts queued copies. A dispatch removes one copy before calling
the application. On a returned message error, the selected application becomes
Failed and its remaining inbox is cleared; the discard count excludes the
in-flight copy. Accepted peer copies and application-owned pending output can
remain. Successful stop also clears the selected inbox. None of these operations
promises cleanup of application resources. Use explicit
[output gates](OWNED_OUTPUT.md) before dispatch/work when an older result must
survive until the host drains it.

An event queue similarly does not retain a rejected event on your behalf. Keep
the returned failure-event attempt or a bounded host slot if retry is required;
retry the original event explicitly after space opens. A dequeued event being
written still occupies host output state. The [periodic peer](PERIODIC_PEER.md)
and [event output](EVENT_OUTPUT.md) recipes show distinct retry and writer bounds.
Enqueue acceptance establishes neither processing nor physical/durable delivery.

## Count an existing composition

The [two-application example](../examples/composition.rs) configures:

- Two runtime records and two messaging endpoints, with two dispatch-state
  entries and two copied subscription entries.
- Three queued-message slots: two commands for the relay and one output for the
  sink. Each message has an inline one-byte payload array plus topic/metadata.
- One caller-owned `Cell<Option<u8>>` output slot and the applications' borrowed
  lifecycle/work observations. There is no configuration table, event queue or
  schedule in this recipe.

Each of its topics matches one destination, so each publication report contains
one destination outcome. The temporary caller message, a dispatch's in-flight
message and live publication reports are separate from those three queue slots.
The example consumes reports locally and drains output explicitly. This inventory
counts logical records; it does not measure memory bytes or peak stack use.

For your composition, choose inbox/event/agenda limits first, then count the
extra simultaneously retained inputs, reports, released work, errors, output and
retry slots. Define what happens when each slot is occupied and gate the next
producer turn accordingly. Review your callback, validator, clock and writer
implementations for their own allocations and termination behavior. Synchronous
host control supplies no deadline, panic/hang containment or real-time guarantee.

## Evidence boundary

The [focused review](verification/RESOURCE_BOUNDS_REVIEW.md) maps these statements
to existing source and regression tests. Impossible-capacity constructor tests
exercise capacity overflow, not an exhausted heap or injected allocator failure.
Broadcast reservation-before-enqueue and retained agenda storage are reviewed
code structure, not allocation-instrumentation results. No whole-process memory,
stack, callback-time or general allocation-absence measurement is claimed.

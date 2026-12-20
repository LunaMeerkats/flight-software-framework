# Initial architecture analysis

This document separates observed upstream responsibilities from proposed local
design. Source details and adoption notes are in [the source register](research/SOURCES.md).

## Inbox fullness — 2026-12-21

[ADR-0068](adr/0068-inbox-fullness.md) gives both messaging owners
`is_inbox_full(id)`. The bus reads the selected endpoint's queued length
and configured limit through the same predicate as enqueue. One host
can [pause command intake](COMPOSING_APPLICATIONS.md#try-your-own-commands)
while another can [defer a relay](INBOX_INSPECTION.md#keep-relay-input-queued-under-backpressure).
Each decides when to try again. Availability and subscription remain
separate checks. The boolean reserves no space.

## Host inbox inspection — 2026-12-17

[ADR-0064](adr/0064-shared-inbox-head.md) lets a host borrow one inbox head
through either messaging owner. The runtime delegates to the bus, which uses
its existing checked endpoint lookup. The callback context stays unchanged.
Ordinary dispatch still owns removal of runtime deliveries. The
[two-channel recorder](INBOX_INSPECTION.md) uses the payload to select an
output gate and ends the shared borrow before dispatch. A deferred head
keeps its FIFO position and blocks later deliveries in that inbox.

## Returned-start failure events — 2026-12-04

RFF-LIB-REQ-029 / [ADR-0055](adr/0055-returned-start-failure-events.md)
add opt-in start diagnostics to both existing runtime owners. Each delegates
ordinary start exactly once and completes terminal commitment and selected
inbox cleanup before reading the injected clock and attempting one Error event.
RuntimeStartEventError retains the original RuntimeStartError and optional
FailureEventAttempt; messaging preserves its outer discarded-delivery count.
Success and lifecycle rejection neither read time nor report. Registered
endpoints normally have no queued deliveries. Partial-start host policy can
retain this primary diagnostic while separately reverse-cleaning successful
starts. Reporting provides no compensation or automatic cleanup. The existing
startup example, ordinary start and restart retain their contracts.
See the [guide](START_FAILURE_EVENTS.md) and
[focused review](verification/START_FAILURE_EVENTS_REVIEW.md).

## Conditional configuration consumer — 2026-12-03

[ADR-0054](adr/0054-conditional-configuration-consumer.md) composes dispatch-time
observation, one owned request and host configuration inspection in a separate
[public-only consumer](CONDITIONAL_CONFIGURATION.md). Its serial host compares
the saved acceptance revision immediately before ordinary replacement. A
mismatch becomes a retained typed conflict without validation or table mutation.
Rollback to the expected revision deliberately permits activation. This policy
needs no new library API or mutation-history token; the original unconditional
command consumer retains its behavior.

## Host configuration inspection — 2026-12-02

[ADR-0053](adr/0053-host-configuration-inspection.md) adds a shared accessor
through both owners, reusing ApplicationConfigurationView. The host observes
used bytes and the original acceptance revision without invoking a callback or
validator. Host/work/message views share one snapshot mapping. The owner borrow
keeps replacement, rollback and other exclusive operations separate from live
inspection. No table mutation, validator access or activation policy is exposed.

## Command-driven configuration — 2026-12-01

[ADR-0051](adr/0051-command-driven-configuration-handoff.md) composes existing
public APIs in a [runnable consumer](CONFIGURATION_COMMANDS.md). A callback
stages one application-owned request; a later host turn takes it, ends the shared
application borrow and calls exclusive configuration replacement. One retained
host result carries the original correlation byte and exact typed outcome.
Controller dispatch gates on either occupied slot; healthy peers stay selectable.
Activation defers for a nonrunning requester without losing its request. This
adds no mutable callback context, library service or transport guarantee.

## Consumer-owned startup and cleanup — 2026-11-28

RFF-LIB-REQ-023 and [ADR-0048](adr/0048-bounded-startup-cleanup-consumer.md)
compose existing direct Runtime operations in one fixed three-application
host. The [consumer](STARTUP_CLEANUP.md) stops startup at the first error,
then stops the successful prefix in reverse order while retaining every
typed result and continuing after cleanup errors. Complete startup requires
a separate explicit shutdown. The policy adds no library group abstraction
and does not compensate failed-start effects or prove resource cleanup.

## Dispatch-time configuration — 2026-11-30

[ADR-0050](adr/0050-dispatch-time-configuration.md) gives message callbacks
the existing optional immutable ApplicationConfigurationView. A command can
apply the validated policy active when handled, even if it was queued before
replacement. Ordinary work and dispatch share one private split-field borrow
path and the existing running-record lifecycle commitment. Publication remains
available while that view is borrowed. Exclusive configuration operations stay
between callbacks; lifecycle callbacks remain context-free. The
[public consumer](MESSAGE_CONFIGURATION.md) checks current policy and retained
lineage without an application cache or another callback family.

## Finite host configuration input — 2026-11-29

The public-only configuration_input consumer keeps source reading and mission
schema outside the library. A three-byte inline buffer detects overflow of a
two-byte candidate; observed EOF precedes one runtime replacement attempt.
Existing validation and rollback contracts govern activation between callbacks.
Work is a later explicit host action, and application lookup observes its
owned result. No file service, serialization dependency or core wire format
is introduced. [ADR-0049](adr/0049-bounded-host-configuration-input.md) records
the alternatives, finite-call policy and source-snapshot limitations.

## Host elapsed-clock integration — 2026-11-27

RFF-LIB-REQ-022 and [ADR-0047](adr/0047-host-elapsed-clock.md) add HostClock
behind the existing Clock boundary. One private Instant origin maps each
host sample to a saturating elapsed duration. The host still owns polling,
waiting, work selection and shutdown; ManualClock remains the controlled
test source. The [finite consumer](HOST_CLOCK.md) demonstrates that split.
No cached history or clock-fault recovery policy is introduced.

## Returned-stop failure events — 2026-11-26

RFF-LIB-REQ-021 and [ADR-0046](adr/0046-returned-stop-failure-events.md)
add opt-in shutdown diagnostics to both runtime owners. Each operation
finishes ordinary stop and selected cleanup before one timestamp and event
attempt. The distinct stop-event error preserves RuntimeStopError; messaging
retains its clear count and MessagingStopOutcome success shape. The
[consumer guide](STOP_FAILURE_EVENTS.md) explains no-event paths, saturation
and explicit retry. Ordinary lifecycle operations remain unchanged.

## Runnable command-failure diagnostics — 2026-11-25

RFF-LIB-REQ-014 revision 7 composes message-failure reporting with the
existing command consumer and bounded writer. The
[ADR follow-up](adr/0039-runnable-command-session.md#message-failure-diagnostic-follow-up)
selects an optional diagnosed producer turn, a capacity-one event FIFO,
one rejected terminal producer event and one output slot. Explicit retry,
staging and writing preserve event timestamps, FIFO admission and partial
output ownership while subscribers remain selectable. This demonstrates
public-API composition without adding a library presenter or transport.

## Returned message-callback failure events — 2026-11-24

RFF-LIB-REQ-020 and [ADR-0045](adr/0045-message-dispatch-failure-events.md)
add an opt-in dispatch wrapper that completes the existing messaging-owner
operation before reading time and attempting one error event. A distinct
message error wrapper preserves callback identity, the concrete error and
event outcome; the outer messaging error preserves exact selected clearing.
The [consumer guide](MESSAGE_FAILURE_EVENTS.md) explains no-event paths,
peer retention and explicit retry. Ordinary work shares only private event
construction policy; its public error and callback semantics remain intact.

## Application-owned output handoff — 2026-11-23

RFF-LIB-REQ-019 and [ADR-0044](adr/0044-application-owned-output-handoff.md)
compose shared lookup with an application-defined take method. One private
Cell slot owns a non-Copy record; one host slot retains taken output through
definite sink rejection. Production, take and offer remain separate turns.
This [consumer policy](OWNED_OUTPUT.md) adds no library output service,
mutable owner access or external delivery guarantee.

## Shared application inspection — 2026-11-22

RFF-LIB-REQ-018 and [ADR-0043](adr/0043-shared-application-inspection.md)
add shared lookup of an owned application through either runtime owner.
All retained lifecycle states remain inspectable without invoking callbacks
or touching inboxes. The borrow ties observations to the owner, while
application-defined interior mutation remains possible. No mutable owner
access or output-transfer policy is added. The
[consumer guide](APPLICATION_INSPECTION.md) shows the ownership boundary.

## Bounded periodic failure retry — 2026-11-19

Revision 3 (2026-11-20) adds an optional host admission gate: enabled
samplers defer before polling while retained failures await admission.
Heartbeat work stays selectable; retry/dequeue remain separate turns.
Admission clears the gate even while the FIFO holds the older event.
This mission-role policy remains in the public-only example; the original
unguarded turn remains available. The
[ADR follow-up](adr/0042-periodic-peer-work-after-failure.md#retained-admission-priority--2026-11-20)
records alternatives and revisit conditions.

RFF-LIB-REQ-017 revision 2 extends the [periodic peer consumer](PERIODIC_PEER.md)
with two terminally failing samplers and a healthy heartbeat. Two inline
retry slots retain queue-rejected failure events in observation order.
Separate retry turns offer only the oldest to the capacity-one event FIFO.
Accepted events leave retention once, while healthy work remains selectable.
This fixed mission policy uses existing public APIs and adds no library
supervisor or retry service. [ADR-0042](adr/0042-periodic-peer-work-after-failure.md#two-retained-failure-events--2026-11-19)
records the bound and acceptance-order limitation.

## Runnable command session — 2026-11-05

RFF-LIB-REQ-014 and [ADR-0039](adr/0039-runnable-command-session.md) compose
validated ingress, correlated pending replies, local command feedback and two
subscriber output slots in a standalone public-only executable. Explicit host
turns gate each selected dispatch on its corresponding output capacity; host
draining remains separate. The [guide](COMMAND_SESSION.md) explains the finite
scenario, resource/error policy and independent Cargo recipe. This consumer
adds no framework service or API; existing test consumers retain their evidence.

Revision 5 composes the retained command slot with one private finite reader.
The example keeps one two-byte frame and its progress alongside the reader.
A complete valid request uses the existing issuer to stage one typed command.
Input pauses while that slot is occupied. The host independently selects
admission and dispatch.

## Correlated operation cancellation — 2026-11-03

RFF-LIB-REQ-012 and
[ADR-0037](adr/0037-correlated-operation-cancellation.md) select a separate
public-only consumer using session-local operation IDs. Matching Cancel/Retry
commands affect only the retained operation, preserving newer work from stale
controls. A single host issuer rejects finite exhaustion rather than wrapping;
it must survive producer restart. One reply/two flags and existing selective
publication suffice. The [guide](CORRELATED_COMMANDS.md) explains ID reuse,
busy admission and enqueue-versus-processing limits. Original consumer semantics,
framework APIs, lifecycle policy and routing remain unchanged.

## Explicit callback reply cancellation — 2026-11-02

RFF-LIB-REQ-011 and
[ADR-0036](adr/0036-explicit-callback-reply-cancellation.md) add an explicit Cancel
command to the existing public-only reply consumer. Dispatch clears only the
application-owned pending reply and flags; accepted destination copies and
older FIFO values remain intact. Idle cancellation and retry with no pending
reply do nothing. The same bounded inbox controls admission and ordering, with
no priority or processing acknowledgement. Producer stop/restart retains reply
state while stop clears queued commands. Cancel targets the reply current at
dispatch, without an operation ID. This is mission policy using existing public
APIs, with no library service or lifecycle change. The
[consumer guide](CALLBACK_PUBLICATION.md#cancel-future-attempts) explains host
resubmission duties and why cancellation cannot retract accepted effects.

## Callback-selected subscriber publication — 2026-11-01

RFF-LIB-REQ-010 and
[ADR-0035](adr/0035-callback-owned-selective-publication.md) extend the
publish-only message context with one selected subscribed attempt. It delegates
the existing bounded routing primitive using the same immutable pre-callback
lifecycle snapshot as broadcast. The application can retain its own reply and
acceptance ledger across explicit retry commands, without exporting pending
state to the host. No new queue owner, lifecycle authority or retry service.
The [consumer guide](CALLBACK_PUBLICATION.md) explains immediate peer effects,
selected failure cleanup and enqueue-versus-processing limits.

## Host-selected subscriber publication — 2026-10-31

RFF-LIB-REQ-009 and
[ADR-0034](adr/0034-subscription-respecting-selective-publication.md) extend the
existing message owners with one selected subscribed destination. The host can
retain a partial fan-out acceptance ledger and retry only rejected destinations.
Membership and subscription validation precede current lifecycle/capacity checks;
the same bounded enqueue preserves FIFO and peers. No report allocation, retry
owner, callback-context expansion or direct-address subscription bypass is added.
The [consumer guide](SELECTIVE_PUBLICATION.md) separates inbox acceptance from
processing and later lifecycle clearing. APIs remain provisional.

## Observed responsibility boundaries

The following observations use the official NASA cFS v7.0.1 public release:

- The public cFS bundle contains cFE, OSAL, PSP, tools, and common/example
  applications. NASA distinguishes that bundle from a flight distribution,
  which selects applications for particular mission requirements, and describes
  the bundle as a starting point rather than a fully verified operational
  system. (`SRC-NASA-CFS`)
- cFE provides Executive, Software Bus, Event, Table, and Time services, plus a
  File Service API. (`SRC-NASA-CFE`)
- OSAL is a collection of operating-system abstraction APIs. (`SRC-NASA-OSAL`)
- PSP abstracts platform-specific functionality. (`SRC-NASA-PSP`)
- cFE guidance treats application identity and lifecycle as executive concerns;
  communication normally uses published message interfaces rather than direct
  calls into another application. (`SRC-NASA-CFE`)
- cFE software-bus pipes have explicit depths, and table loading distinguishes
  staged validation from activation. These are useful responsibility examples,
  not local API requirements. (`SRC-NASA-CFE`)

These facts do not make similarly named local components equivalent or
compatible. This analysis adapts problem boundaries; it does not establish or
claim implementation equivalence.

## Proposed Rust-native shape

The first host implementation should be a small composition, not a set of
one-to-one cFS component clones:

1. **Caller-driven runtime:** owns application registry, identity, lifecycle,
   deterministic ordering, and supervisory policy.
2. **Application boundary:** conforming application behavior accesses framework-
   managed effects through an explicit context and returns typed outcomes.
3. **Framework services:** bounded routing, structured events, clock access, and
   validated configuration are added only as vertical slices require them.
4. **Host adapters:** wall-clock, file, terminal, and future network access stay
   behind narrow interfaces; simulated adapters drive tests.
5. **Mission composition:** a sample selects applications, capacities, policies,
   schedules, and adapters without changing framework internals.
6. **External boundaries:** command ingestion, telemetry output, and any future
   protocol codecs validate external data outside core application logic.

Applications should not call one another directly. The runtime owns framework-
managed lifecycle, queue, and adapter resources; applications may own internal
state. Iteration order that affects observable behavior must be stable. The
initial runtime will not spawn hidden work.

## Chosen first execution model

[ADR-0001](adr/0001-caller-driven-host-runtime.md) selects a serial,
caller-driven host runtime for the first v0.1 slices. The current host explicitly
selects one application work call, one message dispatch, or at most the next due
item in a finite one-shot work agenda. Callers can also emit to and dequeue from
the standalone event queue. An injected `Clock` exposes elapsed
`FrameworkInstant` readings, and its manual implementation advances only on
explicit caller requests. The schedule borrows that clock and never advances it.
This keeps work, event, and transition ordering testable without adopting an
async runtime or thread lifecycle early.

Here, **deterministic** means that conforming, terminating applications with
controlled external effects produce the same framework-observable ordering from
the same initial state, simulated time, and ordered inputs. It does not mean
hard real-time execution, bounded wall-clock latency, freedom from OS jitter, or
fault tolerance.

## Approved service policies

- [ADR-0003](adr/0003-stop-gated-lifecycle-and-runtime-local-identity.md)
  defines the LC1 stop-gated lifecycle and bounded runtime-local identity.
- [ADR-0004](adr/0004-bounded-application-inboxes.md) defines one bounded inbox
  per application, reject-newest overflow without waiting for inbox capacity or
  subscriber progress, explicit partial fan-out reporting, and lifecycle-aware
  clearing and reconnection. ADR-0010 through ADR-0012 implement its routing,
  lifecycle ownership, and caller-selected dispatch boundaries; their combined
  evidence verifies RFF-REQ-003.
- [ADR-0005](adr/0005-configuration-revisions-and-rollback.md) defines immutable
  snapshots, monotonic revision assignment, and one consume-once rollback slot.
  ADR-0017 implements the bounded table, and ADR-0018 integrates constructor
  ownership plus read-only visibility through the ordinary-work context. Their
  combined evidence verifies RFF-REQ-006.
- [ADR-0006](adr/0006-static-application-ownership-for-initial-runtime.md)
  selects a finite-capacity generic runtime, explicit static mission
  composition, and concrete returned start errors for the first owned slice.
- [ADR-0007](adr/0007-operation-specific-owned-stop-boundary.md) extends that
  pre-v0.1 boundary with synchronous stop and a distinct concrete stop error.
- [ADR-0008](adr/0008-distinct-in-place-owned-restart.md) completes the owned
  LC1 transition surface with a distinct in-place restart callback and concrete
  restart error.
- [ADR-0009](adr/0009-caller-driven-owned-work.md) adds one explicit
  caller-selected work operation for `Running` applications without defining
  automatic dispatch, scheduling, or a service context.
- [ADR-0010](adr/0010-bounded-message-routing-core.md) selects inline
  const-bounded payloads, mission-defined copied topics, immutable configured
  inbox topology, and one ordered publication report for the first ADR-0004
  slice.
- [ADR-0011](adr/0011-runtime-owned-message-availability.md) couples a fresh
  complete inbox topology to a still-registered runtime, makes only `Running`
  endpoints available, and returns exact queue-clearing counts on stop and
  returned callback errors.
- [ADR-0012](adr/0012-application-message-dispatch.md) adds caller-selected
  one-message dispatch through a separate application callback and a
  publish-only context backed by a refreshed lifecycle-state snapshot.
- [ADR-0013](adr/0013-bounded-structured-event-queue.md) selects structured
  source, severity, mission identifier, and elapsed timestamp values plus a
  positive pre-reserved FIFO queue with caller-visible reject-newest saturation.
- [ADR-0014](adr/0014-injected-manual-framework-clock.md) selects a general
  elapsed instant, an object-safe injected clock read, checked manual
  advancement, and explicit conversion into the event timestamp field.
- [ADR-0015](adr/0015-caller-driven-scheduled-work.md) selects a finite
  nondecreasing one-shot work agenda, stable equal-time order, final consumption
  after each due attempt, and at most one attempted item per caller request.
- [ADR-0016](adr/0016-returned-work-failure-events.md) composes direct work,
  injected time, and bounded event storage for one returned-error event attempt
  that never replaces the original application error.
- [ADR-0017](adr/0017-bounded-configuration-snapshots.md) implements immutable
  byte-bounded configuration snapshots, one retained validator, revision
  assignment, and consume-once rollback.
- [ADR-0018](adr/0018-configuration-aware-work-context.md) integrates one
  optional table owned at runtime construction with immutable configuration
  visibility through every existing ordinary-work path.
- [ADR-0019](adr/0019-host-command-telemetry-boundary.md) implements the private
  mission-local host adapter pair: a validated two-byte echo command, matching
  telemetry, and a borrowed capacity-one host mailbox drained outside dispatch.
  The executable example and integration tests use the same mission source.
- [ADR-0020](adr/0020-messaging-work-failure-events.md) adds opt-in failure
  reporting after messaging-owned ordinary work finishes lifecycle commitment
  and selected-inbox clearing, retaining the exact error and discard count.
- [ADR-0021](adr/0021-messaging-owned-scheduled-work.md) shares the finite
  clock/consumption decision across direct and messaging-owned work, retaining
  the scheduled item, observed instant, exact error, and inbox discard count.

## Current implementation boundary

The bounded `LifecycleRegistry` remains the standalone logical LC1 state model:
it allocates opaque identities in registration order and enforces
`Registered -> Running -> Stopped -> Running` without owning application
objects. `Runtime<A, E, MAX_CONFIGURATION_BYTES>` separately owns
finite-capacity application records and optionally one bounded configuration
table. A mission-selected concrete representation, such as an enum, implements
synchronous `Application::start`, `Application::work`, `Application::stop`, and
`Application::restart` boundaries with distinct concrete error types.

Runtime start, work, stop, and restart validate identity and state before
invocation. Lifecycle success commits `Running`, `Stopped`, or `Running`, while
work success retains `Running`. Restart and work mutably borrow the retained
application value. A returned error is preserved in the caller-visible
operation-specific result and commits terminal `Failed`. Public-API tests
suppress callbacks for rejected operations and show that a returned work error
does not mutate peer records or prevent subsequent peer work. A complete
two-application lifecycle integration test now verifies RFF-REQ-002. The
runtime has no automatic dispatch or general service context. The private host
sample composes its existing caller-selected operations as described below.
The runtime emits no automatic events during ordinary lifecycle/work;
applications can perform injected mission effects. The opt-in returned-work
operations below provide framework failure reporting.

`MessageBus<Topic, MAX_PAYLOAD_BYTES>` remains a standalone available-endpoint
routing core. It copies a caller-supplied contiguous-prefix application
topology, reserves each positive-capacity inbox and unique topic set, routes in
registration order, preserves FIFO across topics, rejects the newest delivery
at saturation, and reports every matching destination in order. Inline payload
storage enforces the selected maximum for each bus type.

`MessagingRuntime` consumes a fully composed runtime whose records are still
`Registered`, assigns one fresh inbox to each record internally, and freezes
both owners behind one API. Publication
derives availability from runtime state: only `Running` accepts delivery;
`Registered`, `Stopped`, and terminal `Failed` remain known but unavailable.
Successful stop and returned callback errors clear only the selected inbox
before returning the exact discarded-delivery count. Successful restart from
`Stopped` reconnects the already-empty inbox. Public tests preserve the
operation-specific concrete error and leave peer queues and work operable.

Applications implementing `MessagingApplication` can now receive one oldest
message through caller-selected `dispatch_one`. The message remains outside its
inbox only during that synchronous callback. A narrow
`ApplicationMessageContext` uses lifecycle states refreshed immediately before
each dispatch, borrows optional active configuration, permits true
self-publication into the freed slot, and exposes no
dequeue, nested dispatch, lifecycle operation, or raw bus access. Success keeps
`Running`. A returned message error commits only the selected application to
terminal `Failed`, drops the attempted in-flight record, clears its remaining
queue exactly, and does not roll back peer deliveries already accepted.

`EventQueue<EventId>` is a separate positive-capacity FIFO for structured
`Event` records. Each record has a framework or application source, one of three
local severities, a mission-defined copied identifier, and an explicit elapsed
`EventTimestamp`. Construction reserves the full record limit. Emission accepts
through that exact limit; saturation retains older records and returns a
must-use `QueueFull` outcome without recursive diagnostics. Dequeue frees one
slot. The queue neither creates timestamps nor attaches to an application or
runtime.

`Clock` separately exposes read-only elapsed `FrameworkInstant` values. The
`ManualClock` implementation starts at zero or one explicit controlled instant,
moves only through checked nonnegative duration advances, and returns a typed
non-mutating error on overflow. `EventTimestamp` can capture this injected
reading, while callers can still construct explicit timestamps.

`Runtime::work_with_failure_event` delegates first to the existing direct work
operation. Success and lifecycle rejection read no clock and attempt no event.
After a returned application error commits only the selected record to
`Failed`, the integration captures one injected reading, constructs one
application-sourced error event with a mission-supplied identifier, and calls
the existing bounded queue once. `RuntimeWorkEventError` retains the complete
work error and an optional `FailureEventAttempt` containing the exact event and
`Enqueued` or `QueueFull` result. Saturation preserves older records and returns
the rejected event for explicit caller handling; it neither retries nor
prevents later peer work once the operation returns. The runtime borrows rather
than permanently owns the clock and queue.

`MessagingRuntime::work_with_failure_event` first delegates through its own
`work` operation. A returned application error commits `Failed` and clears the
selected inbox before event reporting reads the clock. The existing
`MessagingOperationError<RuntimeWorkEventError<...>>` preserves the exact
discard count, original work error, and optional event attempt. A shared private
constructor keeps direct and messaging-owned event fields and saturation
semantics identical; it does not own lifecycle or queue cleanup. Successful
work and lifecycle rejection produce no event or clock read. Configuration
and peer queues retain ordinary messaging-work behavior. The clock and event
queue remain caller-owned, and neither inner runtime nor bus gains mutable
public access.

`WorkSchedule` separately owns a fixed finite sequence of one-shot
`ScheduledWork` items. Construction requires nondecreasing elapsed instants, so
equal-time items retain configuration order. `Runtime::run_next_scheduled_work`
reads an injected clock once while an item remains, returns without mutation
before that instant, and consumes at most one due or overdue item before
delegating to `Runtime::work`. Success includes the resulting lifecycle state;
an error includes the exact lifecycle or application work error. Identical
manual scenarios reproduce work order, lifecycle outcomes, and clock-captured
event timestamps, verifying RFF-REQ-004 at this finite boundary.

Under [ADR-0056](adr/0056-finite-schedule-inspection.md),
`WorkSchedule::next_scheduled_work` copies the next unconsumed item without
time observation or consumption. A serial host can inspect the release time
and gate selected output before execution. Deferral keeps the head and all
later items; the observation neither reserves work nor checks due time,
lifecycle or identity origin. Empty/exhausted agendas return None.

Under [ADR-0057](adr/0057-finite-work-release.md), WorkSchedule::poll releases
one due item without invoking an owner. Complete reads no clock; a pending item
reads once, waits without mutation before its instant and consumes exactly one
item when due. Both existing execution methods share this decision. The host
can select work_with_failure_event explicitly, retaining release context beside
the exact reporting result. Release time and the later post-cleanup event time
remain separate observations. Release is final even without later invocation;
bounded retention and retry remain explicit host policy. The
[finite release guide](FINITE_WORK_RELEASE.md) records this composition.

Under [ADR-0060](adr/0060-finite-head-disposal.md), discard_next consumes one
pending head without reading time or invoking an owner. A host can immediately
abandon a disabled application's future item while retaining later peer order
and due times. Disposal shares the existing cursor with polling/execution and
is final; it cannot retract already released work or application effects.
Allocated agenda storage remains until drop. The
[disposal guide](FINITE_WORK_DISPOSAL.md) demonstrates one head per host turn.

`MessagingRuntime::run_next_scheduled_work` uses the same private schedule
decision, then delegates to `MessagingRuntime::work`. A returned work error
commits terminal failure and clears only the selected inbox. The existing
`MessagingOperationError<ScheduledWorkError<...>>` preserves the discard count
alongside the consumed item, observed instant, and exact work error. Success
does not dispatch queued messages; lifecycle rejection clears no inbox. All
attempted items are consumed once, so a due peer remains reachable on the next
caller request. Configuration follows the same ordinary-work visibility and
retention rules. This execution method adds no mutable owner access or automatic
event reporting; explicit release can be composed with the existing reporting
operation instead.

This combined routing, lifecycle-availability, and application-dispatch
evidence verifies RFF-REQ-003. The positional configuration limitation remains:
mission composition must associate each capacity and topic set with the intended
registration position. The runtime-event integration plus existing bounded
queue evidence verifies RFF-REQ-005 and RFF-REQ-008 for opt-in direct and
messaging-owned cooperative ordinary-work errors. There is still no automatic
or batch message dispatch,
runtime-owned periodic or dynamic work generation, multi-application fairness policy,
application-authored event API, other callback
event path, or host event drain adapter.

`ConfigurationTable<E, MAX_BYTES>` separately owns an active immutable byte
snapshot, at most one rollback snapshot, a revision high-water mark, and a
retained mission validation function. Length rejection precedes validation;
validation precedes revision exhaustion; all complete before retained state
changes. Successful replacement assigns a fresh revision and replaces old
history. Rollback consumes the slot and restores its original revision without
revalidation or revision reuse. It performs no heap allocation itself, but
candidate storage, caller-owned copies, and validator effects need their own
resource budgets. A large inline bound is not a stack-usage guarantee.

This core does not select a schema or typed decoded application value.
ADR-0018 adds a private optional table to `Runtime` only at construction.
`Application::work` receives one `ApplicationWorkContext` whose optional view
exposes the active revision and used bytes but not the validator error type,
inline bound, or mutation. Replacement and rollback remain caller-selected
safe-point operations. Direct, scheduled, failure-event, and messaging-owned
work all delegate through `Runtime::work`; message and lifecycle callbacks
remain outside the access boundary. Tests prove absent and configured contexts,
construction ownership recovery, activation/rejection/rollback visibility,
revision non-reuse, restart retention, no automatic error rollback, peer
progress, event behavior, and inbox cleanup. This combined evidence verifies
RFF-REQ-006. The borrowing probes remain language-shape evidence rather than
runtime integration evidence.

The private `examples/host-echo` mission composes two independently defined
message applications through a static enum, with one capacity-one inbox for
each. Its codec rejects host length, identifier, then percentage before
publication; both application boundaries revalidate topic, used payload length,
then value. Only a privately constructed validated percentage reaches the pure
echo function. Ingress returns the original ordered publication report without
dispatch. The echo callback attempts one telemetry publication and returns its
original allocation error or incomplete report on failure.

The telemetry application borrows a host-owned mailbox containing at most one
validated percentage. Host drain returns one two-byte array outside callbacks.
Full output retains the older record, returns a concrete rejected-value error,
and causes terminal selected-app failure with zero remaining queued discards
in the selected one-slot topology. Stop/restart and failure retain host output;
drain cannot recover a failed application. The example has no callback I/O,
automatic retry or additional library surface.

[ADR-0022](adr/0022-combined-host-sample.md) now composes the complete host
scenario in that same example. Its runtime owns one validated configuration
byte; actual ordinary-work callbacks copy revision/value observations into
two host-owned slots that are consumed between phases. The explicit driver
uses manual time, two equal-time work items, both applications' lifecycle,
configuration activation/rejection/rollback, and a separate cooperative echo
work failure with a structured event. The failed inbox is cleared while the
peer later works and dispatches its retained telemetry. The binary and tests
execute the same source and retain a fixed report. The
[hosted CI baseline](verification/CI_BASELINE.md) now passes at its recorded
revision; the [2026-10-09 host review](verification/HOST_V0_1_REVIEW.md)
accepts the entry points and architecture under
[ADR-0024](adr/0024-autonomous-host-review-authority.md). This composition
introduces no library API or new service owner.

## Host v0.1 architecture acceptance

Codex reviewed the exact input `ba42f800d0b74637b28c833a55192fc541912fe5`
and accepted this experimental serial host architecture. The review records
resource/failure/API findings, requirement and execution evidence, scope and
dependency inventory, and explicit dispositions of the risks below. Caller
discipline for identity/time, logical storage bounds, cooperative-only failure,
and separate contexts are acceptable for this controlled host milestone.
Acceptance is not a public API freeze, human review, operational suitability,
or approval for consequential platform/runtime/security scope changes.

## Ordinary-work producer integration

[ADR-0028](adr/0028-host-mediated-work-output.md) demonstrates ordinary-work
production through a caller-owned capacity-one pending slot. The host publishes
after work and clears the slot only on verified acceptance by its sole
subscriber. This uses existing configuration, schedule and lifecycle APIs.
Retained retry is explicit mission policy; partial fan-out could duplicate
deliveries and is outside this recipe. Immediate callback feedback remains a
concrete trigger for reconsidering a narrow work service capability.

[ADR-0029](adr/0029-ordinary-work-identity.md) supplies the selected runtime-local
identity through the existing ordinary-work context. A diagnostic producer can
attribute its own event without post-registration identity wiring. The
[public-only consumer](APPLICATION_WORK_IDENTITY.md) borrows mission-owned
services, checks event acceptance before its demonstrated effect, and uses
separate application and framework failure-report queues. This is explicit
serial mission policy; the context grants no event service, source
authentication, cross-runtime identity provenance or event/effect transaction.

## Host-owned recurring releases

PeriodicWork under [ADR-0030](adr/0030-host-owned-periodic-releases.md) is a
standalone inline cursor, separate from the finite one-shot agenda. It retains
one optional ScheduledWork and a positive interval, returning at most one item
per injected-clock poll. Late polls coalesce without backlog and re-arm from
the observed instant. Checked addition overflow releases the valid final item
with explicit exhaustion. It allocates no storage and invokes no application.

The host delegates selected releases to Runtime::work or MessagingRuntime::work,
preserving their existing identity/configuration and cleanup boundaries. Release
and execution are separate: dropping an item, disposing a timer after error,
polling order and output drain remain host policy. No periodic execution wrapper,
automatic retry, fixed phase, fairness or deadline guarantee is added. The
[consumer guide](PERIODIC_WORK.md) and
[focused review](verification/PERIODIC_WORK_REVIEW.md) record actual evidence.

## Explicit optional-event filtering

Under [ADR-0031](adr/0031-explicit-event-severity-filtering.md), a copied
EventFilter selects a minimum severity for one EventQueue::emit_filtered call.
Filtering precedes capacity inspection and returns a distinct FilteredOut result.
Admitted events delegate to existing unfiltered emission; FIFO, reject-newest,
event ownership and runtime failure-event wrappers retain their contracts.
The queue stores no policy or filter history. This lets optional recurring
diagnostics leave capacity available without reserving it for errors. The
[consumer guide](EVENT_FILTERING.md) distinguishes optional suppression from
recording and explains admitted saturation. There is no priority or eviction.

## Bounded host event presentation

Under [ADR-0032](adr/0032-bounded-host-event-presentation.md), the public-only
event_output consumer owns a writer, one pending event, a fixed rendered line
and a byte cursor. Each host turn dequeues at most one record and makes at most
one sink write. Short writes advance only the accepted prefix; rendering and
write errors retain the pending record. No next FIFO event is removed until
that line is accepted. Queue capacity plus one pending event bounds record
retention, while writer blocking and allocation remain outside that bound.
The [guide](EVENT_OUTPUT.md) explains mission-owned source naming, stream
continuity, concrete errors and separate explicit flush. This composition adds
no library service, protocol, physical delivery or durability guarantee.

The [sample progress consumer](HOST_PROGRESS.md#hand-off-queued-diagnostics-to-a-fallible-sink)
applies pending ownership at the whole-event boundary. A separate turn offers
one record to a host-owned typed sink and retains it on definite rejection.
The event queue can refill while output waits. Work and warnings continue
to expose their own queue outcomes.

## Backpressure-aware recurring host coordination

The [backpressure-aware host coordination decision](adr/0033-backpressure-aware-host-coordination.md)
extends the existing work-output consumer without a library runner. A bounded
turn dispatches only into an empty observation slot, transfers older pending
output, then polls/invokes recurring work only when that pending slot is empty.
The caller drains separately. Backpressure leaves the cursor unpolled; resuming
coalesces overdue releases through existing PeriodicWork behavior. Earlier turn
effects remain committed if a later stage fails. This policy is serial mission
composition, not a new scheduling, transactional or synchronization contract.

## Alternatives kept open

[ADR-0025](adr/0025-practical-library-development.md) establishes the practical
library goal and autonomous progression beyond the reviewed host baseline.
Evaluate API/service composition against downstream consumer needs; the initial
sample and separate contexts are revisable choices, not a permanent scope limit.

- One OS thread per application may later help isolate blocking work, but it
  introduces shutdown, joining, scheduling, and queue semantics that need
  explicit evidence first.
- An async runtime may later suit many concurrent I/O sources, but no current
  workload justifies its dependency, executor, cancellation, or timing model.
- A concrete embedded, `no_std` or RTOS need may justify a bounded portability
  experiment and a proposal comparing in-repository support with a separate
  target project. Neither placement is predetermined. A target commitment still
  needs its separate authorization; speculative adapter scaffolding adds no
  evidence of portability.
- Standard-library bounded channels are a future option, but publish/subscribe
  fan-out and overflow policy still require framework behavior; selecting a
  primitive is not the same as designing the bus. (`SRC-RUST-CHANNEL`)

## Major technical risks

- The provisional application surface has separate narrow contexts: ordinary
  work sees runtime-local identity and optional configuration, while message
  dispatch sees runtime-local identity, optional configuration and publication.
  Lifecycle callbacks remain context-free. The opt-in failure-event methods
  borrow services for one ordinary work operation but provide no general
  application service-context shape. A later shared context could still cause
  API churn.
- A returned application callback error may follow partial application-internal
  cleanup or mutation; the runtime records `Failed` but provides no rollback or
  cleanup guarantee.
- “Deterministic” may be overstated unless every input and ordering source is
  controlled and the claim remains limited to repeatability.
- The event queue bounds only retained records. Rejected or dequeued events,
  future telemetry, and any caller bypass diagnostic path remain outside that
  bound.
- Reject-newest event saturation can omit a later high-severity record. The
  must-use outcome is explicit but does not provide guaranteed delivery.
- Explicit event timestamps and readings from unrelated clock origins can still
  be non-monotonic when combined. The direct failure path captures one supplied
  clock, but explicit standalone events can still use arbitrary timestamps;
  FIFO remains emission order rather than timestamp sorting.
- Failure-event reporting is opt-in for returned ordinary-work, message and
  stop callback errors. Its timestamp is captured after `Failed` commitment,
  represents framework observation rather than an application-internal fault
  instant, and leaves a caller-owned copy outside the queue's record bound.
  Messaging owners finish selected-inbox clearing before that observation.
  Ordinary operations and one-shot scheduled execution do not emit these events.
  A host may explicitly select a reporting operation after a finite release.
- The finite WorkSchedule cannot detect an identity from another same-shaped
  runtime or an instant from another clock origin. It retains consumed items until
  drop and has no recurrence or reconfiguration policy. Its execution methods
  select ordinary work; polling releases an item for explicit host composition.
  Each owner retains its own work behavior; the messaging owner preserves exact
  selected-inbox clearing.
- Direct standalone routing-core construction can still be paired with a
  same-shaped foreign identity issuer or incomplete runtime topology; lifecycle
  guarantees apply only to `MessagingRuntime`.
- Runtime-owned inbox configurations are positional. The integration proves
  identity order and count, but cannot recognize two valid configurations that
  mission composition accidentally swaps.
- Message dispatch copies lifecycle states into preallocated storage before
  every callback. Serial execution and the narrow context keep that view
  stable, but concurrency would require a different availability design.
- Callback publications are immediate and non-transactional. Peer deliveries
  remain even when the publishing callback subsequently returns an error.
- Mission-defined topic equality and per-publication report allocation are
  bounded by configured route count but are not a general non-blocking claim.
- A returned application error is not equivalent to containing a panic, hang,
  process failure, memory exhaustion, or hardware fault.
- Platform seams created without a second backend may become decorative layers.
- Borrowed cFS terminology may cause compatibility or NASA-affiliation drift.
- Dependencies may silently define concurrency, allocation, or failure policy.

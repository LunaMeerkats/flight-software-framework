# v0.1 requirements

Status: **Provisional; verified and reviewed within the recorded host boundaries**
Last reviewed: **2026-10-09**

These requirements define host-observable behavior. They do not specify cFS
compatibility, flight readiness, real-time performance, or certification.

This version records the reviewed v0.1 baseline, not the complete scope of the
practical library. [ADR-0025](adr/0025-practical-library-development.md) authorizes
later requirements and milestones. Define and trace new behavior before treating
it as implemented or verified; preserve the exact scope of existing evidence.

## Terms

- **Explicit error:** a typed or otherwise programmatically distinguishable
  result; expected failure does not require parsing text and does not panic.
- **Bounded:** a finite configured maximum enforced by behavior, not merely an
  initial allocation capacity.
- **Repeatable:** identical initial state, simulated time, and ordered inputs
  produce the same defined observable trace in a test. A trace includes ordered
  application work, lifecycle outcomes, and structured event timestamps, but
  excludes unspecified host diagnostics. This is not a real-time determinism
  claim.

## Behavioral requirements

### RFF-REQ-001 — Scope truth

Top-level, sample, and generated project documentation shall identify the
framework as experimental host software and shall not describe it as
flight-qualified, safety-certified, NASA-endorsed, operationally suitable,
TRL-proven, or automatically compatible with cFS, cFE, OSAL, PSP, CCSDS, or an
RTOS.

Acceptance: a documented entry-point review checks every user-facing entry point
and records the reviewed commit, actual reviewer, findings, and disposition.
[ADR-0024](adr/0024-autonomous-host-review-authority.md) permits autonomous
review; delegation alone does not complete it.

### RFF-REQ-002 — Explicit application lifecycle

A host scenario shall register at least two independently defined applications
and expose ordered registration, start, stop, and restart transitions. Expected
invalid transitions shall return explicit errors and leave the affected
application in a documented state.

Acceptance: state-machine tests cover every allowed and rejected transition;
an integration test observes both applications completing the scenario.

### RFF-REQ-003 — Bounded publish/subscribe

Publish/subscribe storage shall enforce configured finite capacity. Routing,
FIFO ordering, successful delivery, saturation, and known-but-unavailable
subscriber outcomes shall be explicit. The chosen backpressure or overflow
policy shall not silently depend on a library default. One caller-selected
dispatch shall present at most the oldest queued delivery to a running
application. The framework-supplied callback context shall expose message
publication only through the same bounded, lifecycle-aware mechanism.

Acceptance: tests fill each relevant queue to its exact limit and assert the
publisher-visible result and unaffected-subscriber behavior. Dispatch tests
assert oldest-only consumption, capacity-one self-publication, refreshed peer
availability, and explicit empty, lifecycle-rejected, and returned-error
outcomes.

### RFF-REQ-004 — Injected time and repeatable scheduling

Framework time shall be supplied through an injected clock. Under a simulated
clock, identical ordered inputs shall produce repeatable scheduled-work and
timestamp ordering without wall-clock sleeps.

Acceptance: tests advance time manually, cover equal-deadline ordering, and
replay the same scenario with an identical defined observable trace.

### RFF-REQ-005 — Structured events

The host scenario shall emit machine-inspectable events containing source,
severity, event identifier, and framework timestamp. Tests shall not need to
parse free-form log text to assert those fields.

Acceptance: tests assert structured values and the finite storage or delivery
policy for events.

### RFF-REQ-006 — Validated configuration lifecycle

At least one versioned runtime configuration shall support validation and
activation. Rejecting an invalid replacement shall leave the active value
unchanged. Rollback shall restore the previous accepted value.

Acceptance: state-machine and integration tests cover accepted activation,
rejection without mutation, version behavior, and rollback.

### RFF-REQ-007 — Command and telemetry boundary

The sample mission shall accept at least one validated host command and emit
observable telemetry through explicit boundary adapters. Malformed input shall
be rejected explicitly before reaching application business logic.

Acceptance: integration tests cover one valid command/telemetry path and
representative malformed inputs defined by the chosen adapter, including
length, identifier, or payload constraints when that boundary exposes them.

### RFF-REQ-008 — Defined application-error containment

When one application returns a defined runtime error, the runtime shall produce
a documented lifecycle outcome while another application remains operable.
This requirement does not claim containment of arbitrary panics, hangs, process
termination, memory exhaustion, or hardware faults.

Acceptance: a fault-injection integration test observes the failed
application's state/event and successful subsequent work by the other
application.

## Approved parameters and remaining refinement

These provisional requirements define behavior without freezing unnecessary
public APIs. Accepted project decisions now settle:

- RFF-REQ-002 lifecycle and identity in
  [ADR-0003](adr/0003-stop-gated-lifecycle-and-runtime-local-identity.md);
- RFF-REQ-003 capacity, FIFO, saturation, fan-out, unavailable endpoints, and
  caller-selected one-message dispatch in
  [ADR-0004](adr/0004-bounded-application-inboxes.md) and
  [ADR-0012](adr/0012-application-message-dispatch.md);
- the RFF-REQ-004 elapsed-instant, injected-read, and manual-advance boundary in
  [ADR-0014](adr/0014-injected-manual-framework-clock.md), plus the finite
  one-shot scheduled-work, equal-time ordering, and replay boundary in
  [ADR-0015](adr/0015-caller-driven-scheduled-work.md), extended through the
  messaging owner with exact inbox cleanup in
  [ADR-0021](adr/0021-messaging-owned-scheduled-work.md);
- the RFF-REQ-005 and RFF-REQ-008 direct cooperative returned-work failure-event
  boundary in [ADR-0016](adr/0016-returned-work-failure-events.md), extended to
  messaging-owned ordinary work with exact inbox cleanup in
  [ADR-0020](adr/0020-messaging-work-failure-events.md); and
- RFF-REQ-006 revision and rollback behavior in
  [ADR-0005](adr/0005-configuration-revisions-and-rollback.md), with its
  standalone bounded snapshot core in
  [ADR-0017](adr/0017-bounded-configuration-snapshots.md) and runtime ownership,
  safe-point application visibility, restart retention, and no automatic error
  rollback implemented by
  [ADR-0018](adr/0018-configuration-aware-work-context.md).

[ADR-0019](adr/0019-host-command-telemetry-boundary.md) now selects the
RFF-REQ-007 demonstration grammar: exactly two command bytes, identifier `0x01`
and percentage `0..=100`, checked in length/identifier/value order before
publication or business logic. Matching telemetry uses identifier `0x81` and
the same percentage. A capacity-one host mailbox separates application
dispatch from host drain/encoding. Its returned full error uses existing
terminal failure semantics. The private `host-echo` example now implements
these adapters with shared-source integration evidence for RFF-REQ-007 at the
selected local slice/returned-array boundary. The full v0.1 sample gate remains
unchanged. [ADR-0022](adr/0022-combined-host-sample.md) now demonstrates the
required services in one executable with a shared, tested scenario driver.
The [recorded hosted CI run](verification/CI_BASELINE.md) now passes. The
documented [autonomous host review](verification/HOST_V0_1_REVIEW.md) now
accepts the current entry points and architecture under
[ADR-0024](adr/0024-autonomous-host-review-authority.md). This closes the host
milestone gates with actual Codex provenance; requirements and APIs remain
provisional. Routine human acceptance is not required for continued host work.
The original ownership probe alone does not establish adapter correctness.

Do not use an implementation's accidental behavior to settle these parameters
after the fact.

## v0.1 release gates

These gates support the requirements but are not additional system behaviors:

- a documented executable host sample demonstrates RFF-REQ-002 through
  RFF-REQ-008 and carries the RFF-REQ-001 safety notice;
- RFF-REQ-001 is reviewed separately across all user-facing entry points;
- formatting, selected source-quality lints, warning-free checks, unit and
  integration tests, and documentation checks pass in CI;
- important requirements map to exact evidence in the traceability register;
- dependency licences and enabled features are reviewed;
- unsupported claims and known limitations receive a recorded architecture
  review, performed autonomously under ADR-0024 with actual reviewer provenance.

These are host milestone evidence gates, not authorization to tag, release,
publish a crate, or deploy. The separate consequential gates remain unchanged.

Changes to requirement meaning or scope must update this file, the roadmap,
traceability, and project state in the same coherent increment.

## Stage 5 integration requirements — revision 1 (2026-10-20)

These requirements extend the practical-library programme without changing the
v0.1 contracts above.

### RFF-LIB-REQ-001 — Public-API getting started

A documented host consumer shall build and run as an independent Cargo package
using the unpublished library as a path dependency. Its source shall use only
public library APIs and the standard library, without loading private sample
modules or modifying framework source. The recipe shall explain setup, explicit
lifecycle and dispatch, typed failure handling, and configured resource bounds.

Acceptance: the exact runnable quickstart source shall also compile and run in
an independent consumer package. Tests shall observe successful command handling,
reject-newest ingress saturation retaining the older command, and explicit
stop/restart. The workspace baseline shall execute its regression tests. Review
shall distinguish this controlled composition from external adoption, API
stability, flight suitability, and release or publication readiness.

Borrowed setup acceptance supplement (2026-11-07). The quickstart shall document
and test how a caller recovers a still-registered runtime from a rejected inbox
attachment. The test shall check the typed rejection for the original ID, then
attach a corrected inbox and observe a dispatched command in the same borrowed
host slot using that ID. Run the same test in the independent package and retain
the original runnable scenario and transcript.

### RFF-LIB-REQ-002 — Independently implemented application composition

Revision 1 (2026-10-21). A documented public-API consumer shall compose two
distinct application types that each independently implement `Application` and
`MessagingApplication`. A mission-owned enum shall delegate lifecycle, ordinary
work and message callbacks, preserving each application's concrete message
failure through a typed mission error and its `Error::source` chain.

Acceptance: a bounded command-to-peer-output scenario shall run both as a tested
workspace example and as the identical source in an independent path-dependent
Cargo package. Tests shall observe delegated lifecycle/work behavior, distinct
application error attribution, selected failure/queued-inbox cleanup and retained
healthy peer progress. Guidance shall explain error unification, ownership,
resource limits and report handling. This verifies this composition only; it
does not establish external adoption, dynamic registration, API stability or
general application interoperability.

Revision 2 (2026-12-19) adds an optional four-command burst to this
composition. Keep the default transcript, both strict callbacks and all
four revision 1 tests. In each serial turn the host shall dispatch at most
one message or drain one output. Prefer the queued sink when its output
slot is free. When both are occupied, request a host drain without
consuming either inbox. With an empty sink inbox, allow one queued command
to advance to the Running sink even while the host holds an older output.
Report a nonrunning destination's state without consuming that command.

Acceptance requires filling both inboxes and the slot, repeated deferral,
ordered resume with no replay, and a final drain before idle. Check sink
availability changes, ordinary typed failure and exact queue cleanup.
Run the same source in the workspace and an independent binary. Verify the
default and burst transcripts and reject unsupported arguments. This policy
assumes one fixed subscriber and adds no retry storage or automatic recovery.

Revision 3 (2026-12-20) adds a finite sequence of caller-supplied percentages
to the same serial host. Keep both existing transcripts and all ten tests.
With `--commands`, require at least one argument. Accept one to three ASCII
digits per command, including leading zeros, in the range 0 through 100.
Before each action, take and validate at most one argument, only when
the relay has space. A full relay shall leave the iterator untouched
while the host continues to dispatch or drain under revision 2.

Acceptance requires observing the fifth command wait through two full
turns, repeated stalls and ordered output including duplicate values.
Use a checked budget of three actions per command. End a successful run
with all outputs collected, zero stop discards and an explicit flush.
Reject malformed input before publishing that command. Report its position,
stop pulling input and preserve prior observable effects. Errors may
abandon queued work. Verify both binaries and keep the callback failure
contracts, queue limits and absence of a separate retry slot.

### RFF-LIB-REQ-003 — Ordinary-work output with explicit host transfer

Revision 1 (2026-10-22). A public-only consumer shall produce an output value
from caller-selected and finite scheduled ordinary work using immutable validated
configuration. It shall stage at most one pending value without silently
overwriting it. Ordinary work shall not publish; the host shall explicitly
transfer the value to exactly one bounded subscriber and clear the pending slot
only after verifying that destination accepted it.

Acceptance: the identical source shall pass as a tested workspace example and
an independent path-dependent Cargo package. Tests shall observe staging before
publication, full/unavailable destination retention and explicit retry without
failing the producer, lifecycle-rejected work without callback effects,
stop/restart retention, and typed full-slot work failure preserving the older
value and healthy peer progress. Scheduled attempts shall retain the existing
one-shot consumption contract. Guidance shall distinguish this frozen
single-subscriber retry policy from general fan-out, transactional delivery,
automatic recovery, external adoption and physical I/O.

### RFF-LIB-REQ-004 — Runtime-issued ordinary-work identity

Revision 1 (2026-10-23). Every invoked ordinary-work callback shall receive the
selected runtime-local `ApplicationId` through `ApplicationWorkContext`, alongside
the existing optional immutable configuration view. Applications shall not need
post-registration identity injection to attribute their own structured events.
Direct work, messaging-owned work, their failure-event wrappers and both finite
scheduled-work paths shall expose the same selected identity. Rejected work shall
invoke no callback. In-place stop/restart shall retain that identity.

Acceptance: public-API tests shall use the context identity as an event source,
distinguish two applications, retain configuration visibility, and cover each work
entry path. A producer shall observe caller-owned event-queue saturation inside
its callback before committing its demonstrated effect; typed failure shall
retain older events and allow peer progress. Verify the identical consumer tests
in an independent path-dependent Cargo package. Identity remains runtime-local,
not authenticated or globally unique; event ownership, clock origin and saturation
policy remain explicit mission responsibilities.

### RFF-LIB-REQ-005 — Bounded recurring work releases

Revision 1 (2026-10-25). A host-owned periodic release cursor shall retain one
application, a positive interval and at most one next release without agenda
allocation or growth. Each caller poll shall observe the injected clock once
when active, return Waiting without mutation before the release, or consume one
due release and re-arm at observed time plus interval. Delayed polls shall
coalesce missed intervals rather than accumulate a catch-up backlog. Overflow
shall still release the valid due item and explicitly exhaust the cursor.
Exhausted polls shall not read the clock.

Acceptance: public-API tests shall cover zero-interval rejection, exact and
overdue release, subsecond arithmetic, repeated same-time polls, final release
at arithmetic exhaustion and repeatable manual-time replay. A public-only
consumer shall explicitly delegate released work through the existing direct
and messaging owners, retaining identity/configuration, lifecycle rejection,
typed work failure, exact selected-inbox clearing and healthy peer progress.
The identical tests shall pass in an independent path-dependent Cargo package.
Guidance shall distinguish release from callback execution, host-selected error
and timer-disposal policy, observation-based delay from phase/completion timing,
and logical storage from process-memory or real-time guarantees. Existing
one-shot scheduling requirements and APIs retain their meaning.

### RFF-LIB-REQ-006 — Explicit event severity filtering

Revision 1 (2026-10-27). A caller-selected immutable EventFilter shall allow
events at or above its minimum in the local order Informational < Warning <
Error, without adding a general ordering contract to EventSeverity. The filter
shall retain one copied severity with no allocation, history or growth. It shall
expose its minimum and allow callers to inspect the severity decision directly.

EventQueue::emit_filtered shall apply the supplied filter before capacity
checking. An excluded event shall return FilteredOut without queue mutation,
including when the queue is full. An allowed event shall delegate to existing
unfiltered emission and return Emitted with its exact Recorded or QueueFull
outcome. The caller shall retain the borrowed event after every outcome. Existing
unfiltered emission, FIFO retention and runtime failure-event behavior shall
retain their meaning; the queue shall not retain a filter between attempts.

Acceptance: public-API tests shall cover all nine minimum/severity combinations,
suppression in empty, partially occupied and full queues, allowed saturation,
unchanged complete records/FIFO and explicit retry after dequeue. A public-only
ordinary-work consumer shall distinguish optional diagnostic suppression from
actual recording and capacity rejection, preserve selected runtime identity and
show that suppression leaves capacity for a later allowed error. It shall also
show that a queue full of allowed records can still reject an error. The identical
tests shall pass in an independent path-dependent Cargo package. Guidance shall
explain per-attempt policy, host drain and the difference between suppression,
acceptance and physical delivery. This adds no reserved capacity, priority,
automatic retry, source authentication, external adoption or stability claim.

### RFF-LIB-REQ-007 — Bounded host event presentation

Revision 1 (2026-10-28). A public-only consumer shall transfer structured events
from EventQueue to an owned standard Write sink through explicit host turns.
It shall retain at most one dequeued event, one fixed-capacity rendered line and
one byte cursor. Each turn shall attempt at most one sink write; positive short
writes shall advance only the accepted prefix. Write errors and zero progress
shall preserve the event and unwritten suffix. The next queued event shall not
be removed until the pending line is completely accepted by that writer.

Acceptance: the identical source shall pass as a tested workspace example and
an independent path-dependent Cargo package. Tests shall observe exact FIFO bytes
across partial writes, Interrupted/WouldBlock and other errors; zero progress;
idle turns without sink calls; retained events on rendering rejection; maximum
timestamp precision and fixed storage; and explicit filtering before presentation.
Guidance shall explain queue-plus-pending storage, caller-scoped source naming,
writer continuity, explicit flush/failure policy and the absence of physical,
durable or record-atomic delivery guarantees. This is mission composition, not
a new library sink service, queue policy or wire-format commitment.

### RFF-LIB-REQ-008 — Backpressure-aware recurring host coordination

Revision 1 (2026-10-29). The public-only work-output consumer shall compose
recurring work, sole-subscriber transfer and deferred host observation through
bounded host turns. A turn shall dispatch at most one sink message only when
its output slot is empty and the sink is Running, attempt at most one pending
transfer, then poll at most one periodic release and invoke at most one work
callback only if the pending slot is empty. Newly produced output shall remain
pending until a later turn. Host observation/draining shall remain separate.

Acceptance: tests shall fill output, inbox and pending storage without failing
either application; blocked turns shall retain FIFO values, pending revision,
next release and zero clock reads. Draining shall permit bounded progress;
resumed overdue work shall coalesce and re-arm from observed time. Configuration
replacement during blockage shall affect resumed work without rewriting older
output. Unavailable sinks shall preserve pending output; work errors shall retain
their concrete source and disable the selected timer. Verify the identical
source in an independent Cargo package. Existing direct-work/full-output failure
contracts remain unchanged. This mission policy adds no framework runner,
automatic drain/retry, fairness, timing or physical-delivery guarantee.

### RFF-LIB-REQ-009 — Subscription-respecting selective publication

Revision 1 (2026-10-31). MessageBus and the host-facing MessagingRuntime shall
offer publish_to for one caller-selected destination and a borrowed message.
Unknown destinations and known destinations not subscribed to the message topic
shall return distinct typed errors before availability or capacity is inspected,
without changing any inbox. A subscribed destination shall reuse existing
Delivered/InboxFull/Unavailable behavior and touch no peer inbox. The standalone
bus treats configured endpoints as available; the runtime shall use current
lifecycle state. The operation shall allocate no publication report or retry
history. Ordinary publication and callback contexts shall retain their contracts.

Acceptance: public-API tests shall cover selected delivery, peer exclusion,
unknown and unsubscribed rejection, full-inbox retention/FIFO, current lifecycle
availability, selected stop clearing and restart. A public-only two-subscriber
consumer shall retain one message and a fixed acceptance ledger, retry only
rejected destinations after partial fan-out and preserve older FIFO without
duplicating an accepted copy. Repeated rejection shall retain pending ownership;
new records shall wait for completion. Verify identical tests in an independent
Cargo package. Guidance shall distinguish inbox acceptance from processing,
later lifecycle clearing, physical delivery, authentication and exactly-once
guarantees. Retry order, storage limits and termination remain caller policy.

### RFF-LIB-REQ-010 — Callback-owned selective reply retry

Revision 1 (2026-11-01). ApplicationMessageContext shall offer publish_to for
one selected destination and borrowed message, returning the existing
DeliveryStatus or PublishToError. It shall reuse membership/subscription checks
and bounded enqueue, with the same pre-callback lifecycle snapshot as publish.
It shall allocate no report or retry history and expose no lifecycle mutation,
dequeue or nested dispatch. Existing host publication and failure cleanup retain
their contracts; accepted peer copies are not rolled back on callback failure.

Acceptance: a public-only message-driven consumer shall retain one reply and
two acceptance flags inside its application. Explicit later commands shall retry
only rejected subscribers, retain pending ownership on repeated full/unavailable
outcomes and gate new replies until completion. Tests shall observe exact FIFO,
peer exclusion, refreshed lifecycle availability between callbacks, unknown and
unsubscribed errors, capacity-one self-publication and selected clearing after
a returned callback error while accepted peer copies survive. Verify identical
tests in an independent Cargo package. Guidance shall distinguish acceptance
from processing, host-triggered retry from automatic retry, and committed effects
from transactions. Existing origin, resource and qualification limits remain.

### RFF-LIB-REQ-011 — Explicit callback reply cancellation

Revision 1 (2026-11-02). The public-only callback consumer shall accept an
explicit Cancel command through its ordinary bounded inbox. When dispatched,
it shall clear the current application-owned pending reply and acceptance flags,
if any, without publishing or changing destination queues. Repeated or idle
cancellation shall succeed. A later retry with no pending reply shall do nothing;
a new reply may then be admitted. Accepted copies remain accepted and cannot be
retracted by cancellation. Existing selective publication and lifecycle contracts
retain their meanings; stop/restart alone shall retain this consumer's reply.

Acceptance: public-only tests shall verify cancellation after partial acceptance,
unchanged accepted copies and rejected destination FIFO, retry after cancellation,
new-reply progress, repeated/idle cancellation, a permanently Failed subscriber,
ordinary command inbox saturation/FIFO and producer stop/restart retention.
Verify identical tests in an independent path-dependent Cargo package. Guidance
shall explain dispatch-time targeting, absence of operation IDs, host command
ordering, command rejection/clearing and the distinction between cancelling
future attempts and retracting accepted effects. No automatic cancellation,
priority command lane, acknowledgement, authentication or library retry service
is introduced. RFF-LIB-REQ-010 revision 1 evidence retains its original domain.

### RFF-LIB-REQ-012 — Correlated cancellation of one pending operation

Revision 1 (2026-11-03). A separate public-only consumer shall retain one reply
with a mission-owned operation ID and two destination acceptance flags. Cancel
and Retry commands shall carry that ID and affect only a matching pending
operation. Stale or idle controls, including repeated cancellation after clearing,
shall leave pending state and destination queues unchanged. New while busy shall be
consumed without replacing the retained operation and require host resubmission.
The host shall issue nonreused IDs within one session using a finite checked
allocator that explicitly rejects exhaustion without wrapping. Retransmissions
of the same operation shall retain its ID; creating another issuer while old
commands or replies survive is outside this consumer's session contract.

Acceptance: public-only tests shall observe delayed cancellation queued after a
newer operation, matching/idle/repeated cancellation, unchanged accepted copies
and older rejected FIFO, correlated rejected-only retry, busy-command retention,
ordinary command saturation and producer stop/restart retaining pending state
while clearing queued commands. Exercise the entire finite ID domain and repeated
exhaustion. Verify identical source in an independent path-dependent Cargo
package. Guidance shall distinguish correlation from acknowledgement,
authentication, duplicate suppression and durable identity across sessions.
Existing RFF-LIB-REQ-010/011 consumers and requirement meanings remain unchanged.

### RFF-LIB-REQ-013 — Bounded host command-result feedback

Revision 1 (2026-11-04). The correlated-command consumer shall expose one
capacity-one typed result slot shared by the serial host and producer. Each
successfully handled command shall record the exact command and distinguish
reply acceptance flags, busy rejection with the retained operation ID, matching
cancellation and no matching pending operation. Reply flags shall describe inbox
acceptance after this command, including completion; they shall not acknowledge
destination processing. The host shall explicitly take each result before
dispatching another producer command. An occupied slot shall cause a host turn to
skip dispatch without changing the slot, producer state or queued commands.

Acceptance: preserve the seven RFF-LIB-REQ-012 test histories. Public-only tests
shall observe busy feedback followed by same-ID resubmission, matching/stale/idle
controls, partial and completed reply flags, blocked host turns with exact FIFO
and inbox saturation, and explicit result draining. A direct dispatch bypass
shall return a typed occupied-slot callback error before command or publication
effects, preserving the old result and ordinary selected-inbox failure cleanup.
Malformed or routing failures shall return the existing runtime error without a
new result; previously accepted peer effects shall survive. Stop/restart shall
retain a recorded result and pending operation while queued undispatched commands
are cleared without results. Verify identical source in an independent
path-dependent Cargo package. Guidance shall state that results are local
callback observations, remain snapshots after later lifecycle clearing, and
provide neither reliable transport nor duplicate-command suppression. This adds
no library result service, concurrency, persistence or wire-format promise.

### RFF-LIB-REQ-014 — Runnable bounded command session

Revision 1 (2026-11-05). A standalone public-only executable consumer shall join
validated command ingress, a finite nonwrapping session issuer, one producer's
correlated pending reply/two acceptance flags, typed local command feedback and
two subscriber output slots. One explicit producer turn shall dispatch at most
one command and pause while its capacity-one result is occupied. One selected
subscriber turn shall dispatch at most one reply and pause while its output is
occupied. The serial host shall drain each slot explicitly and retain rejected
ingress for its own resubmission policy. Printing shall occur outside callbacks.

Acceptance: the identical source shall run and pass behavioral tests as a Cargo
example and independent path-dependent binary. Observe a finite session with
partial acceptance, busy feedback, gated results, rejected-only retry and same-ID
resubmission. Verify ingress and output saturation/FIFO, malformed input without
false success results, matching/stale controls, stop/restart retention and checked
issuer exhaustion. Preserve existing callback/correlated consumers unchanged.
Document setup, errors, finite storage, local-result versus subscriber-processing
boundaries, explicit host policy and independent verification. This demonstrates
one controlled composition, not a new library service, protocol, acknowledgement
transport, persistence or delivery guarantee.

Revision 2 supplement (2026-11-08). The host shall retain the typed command
result in its existing slot until a single writer accepts the complete bounded
diagnostic line. One result write turn shall attempt at most one write. Short
writes shall advance only the accepted prefix. An I/O error or invalid progress
shall preserve the record and its retry position. The producer gate shall stay
occupied until full acceptance, then permit the next queued command to dispatch.
The host shall resume with the same presenter and writer without resubmitting
the command. Subscriber output and other script diagnostics retain their
one-shot policy.

Acceptance: inject a short write, a writer error, zero progress and an
overreported byte count before a successful suffix write. Verify exact
accepted bytes, the retained result and queued command, and dispatch after
acceptance. Preserve the existing successful transcript and verify the
identical independent binary. Writer acceptance is a local observation.

Revision 3 supplement (2026-11-09). Apply the revision 2 write-turn and retry
policy to each subscriber's diagnostic line. Keep the selected typed reply in
its original slot until full acceptance, and release only its dispatch gate
on completion. Use one active bounded line and the same exclusively borrowed
writer across turns. The peer may dispatch into its own slot while the first
line is pending. Its line may start after the active line completes. Other
script diagnostics retain their one-shot policy.

Acceptance: inject short progress and a returned writer error, observe peer
dispatch and a queued selected reply during recovery, then resume the exact
suffix. Verify that only the selected gate opens, the peer retains its record,
and both lines appear in order on the same writer without interleaving.
Preserve the result retry regression and successful independent transcript.

Revision 4 supplement (2026-11-10). A serial host may retain one validated
command outside the inbox for explicit admission. Each turn shall attempt
admission at most once and clear the host slot only after `Delivered`.
`InboxFull`, `Unavailable` and typed errors shall retain the same command
and ID. An empty turn shall leave the inbox alone. Admission shall neither
dispatch nor issue an ID. The host chooses when to attempt another turn.

Acceptance: extend the executable with a full command inbox while a result
gates dispatch. After one older command dispatches, admit the retained command
behind the remaining older entry. Observe both FIFO order and the exact
retained command's separate callback result. Test retention when stopped and
an empty turn after admission. Preserve the previous transcript as an exact
prefix and verify the extended transcript in the identical independent binary.

Revision 5 supplement (2026-11-11). The example shall stage fixed two-byte
New requests from one caller-owned reader. A read turn shall call
that reader at most once, request only the unfilled suffix and retain a
partial prefix across returned I/O errors. A valid record shall use the
session issuer to fill the existing command slot or report exhaustion.
A malformed record shall consume no ID. The occupied slot shall suppress
all reads until admission clears it or the host abandons it. Admission
and dispatch stay separate.
Zero bytes shall end this finite input, reporting a truncation error if
a prefix was pending. An overreported count shall end input with an error.

Acceptance: use the reader in the full-inbox recovery scenario and keep its
exact transcript. Test a short read and returned error, rejected framing
and issuer exhaustion, clean and truncated end of input, invalid progress,
and a later record that stays unread through inbox rejection. Verify the
identical independent binary.

Revision 6 supplement (2026-11-12). The serial example shall distinguish a
command with a recorded callback result from known admissions cleared by a
successful producer stop. Start from an empty command inbox and result slot.
After one successful dispatch, keep its result staged while the host admits
exactly two commands and confirms that the producer turn is gated. Identify
those commands as cleared only after the stop count matches both admissions.
Restart the producer, observe the earlier result and confirm that dispatch
reports an empty inbox.

Acceptance: extend the exact transcript, preserve the previous output as a
byte-identical prefix and verify the identical independent binary. Reject
unexpected starting backlog before attributing any commands. Attribution
depends on the host knowing every admission to the selected inbox.

Revision 7 supplement (2026-11-25). The example shall offer an opt-in
producer turn using structured message-failure reporting, preserving the
occupied-result gate and exact original error, selected clear count and
event outcome. A finite fault scenario shall distinguish the consumed
malformed head from its cleared tail and retain previously accepted peer
replies without inventing a successful command result.

The host shall own a capacity-one event FIFO, at most one queue-rejected
producer failure and one diagnostic output slot. The single terminal
producer failure bounds retention. Explicit retry shall preserve the
original timestamp and clear retention only after admission. Dequeue shall
pause while output is occupied. One bounded rendered line and accepted-byte
cursor shall preserve the exact diagnostic through partial writes/errors.
Healthy subscribers shall remain selectable while that line is pending.

Acceptance: preserve every previous history and the exact transcript prefix.
Verify admitted failure/cleanup, full-queue retention and repeated retry,
no duplicate admission, occupied-result callback/clock suppression, output
suffix recovery, no dequeue while occupied and independent peer progress.
Verify compact rendering at its supported field bounds and the identical
independent binary. Runtime errors, event admission, subscriber handling
and writer acceptance remain separate observations.

Revision 8 supplement (2026-12-09). An optional single host file path shall
select a serial driver using the existing two-byte New reader and saved command.
No argument shall preserve the fixed scenario. Extra arguments shall fail before
opening input. Each staged command shall be admitted and dispatched separately;
its result and both subscriber outputs shall finish before the next record read.
Empty input shall succeed. Normal EOF shall stop all applications and flush.
The first invalid/truncated record, exhaustion, I/O error returned to the driver
or unexpected turn shall terminate without host retries or undoing earlier
effects. Incidental formatted diagnostics retain standard Write::write_fmt
behavior, including its default internal Interrupted retry.

Acceptance: preserve all existing histories/default output, test short reads and
writes, ordered records, empty input, malformed/truncated tails, original errors,
invalid progress, flush failure and the rejected 256th operation without ID wrap.
Checked issuance and fail-fast framing shall bound reader calls to 512 assuming
calls return. Run actual files through both identical independent and repository
binaries, inspecting metadata, exact bytes/SHA256 and outputs. This adds no
transport, total-memory/deadline guarantee, recovery or delivery claim.

### RFF-LIB-REQ-015 — Read-only subscription inspection

Revision 1 (2026-11-06). A host shall be able to query whether a configured
inbox subscribes to a borrowed topic through either messaging owner. A known
endpoint shall return its configured membership independently of lifecycle
state, queued deliveries and available capacity. An unknown endpoint shall
return the existing typed inbox-access error. The owner shall query the copied
topology without allocating storage, enqueueing or invoking application callbacks.

Acceptance: verify membership, absence and unknown identities through public
APIs, including an occupied inbox and lifecycle changes. The command-session
consumer shall check all required routes before starting any application. A
structurally valid swap of producer and subscriber inboxes shall report the
missing required subscription while all applications remain registered. The
identical independent binary shall preserve the existing successful transcript
and behavioral cases. Application IDs remain scoped to their issuing runtime.

### RFF-LIB-REQ-016 — Observe application progress on host turns

Revision 1 (2026-11-13). A serial public-API consumer shall check for a fresh
application sample after each successful selected work callback. The host
shall start one elapsed-time window after successful startup and reset it
when it receives a fresh sample. The host shall attempt one warning on the
first completed callback without a sample observed at or after the threshold.
A fresh sample at that instant shall reset the window. Each window permits
one warning attempt, including a queue rejection. The host shall retain the
attempted record and queue outcome in its turn result. The application shall
remain Running after a warning.

A returned callback error shall preserve the runtime's typed error, Failed
state and failure-event attempt. That turn shall skip the progress check,
including when the threshold is due. A lifecycle rejection shall produce
neither diagnostic. The host shall use one injected clock and a finite
event queue. This observes completed serial turns.

Acceptance: verify the exact threshold, warning suppression and rearming,
fresh progress at the threshold, queue saturation, typed callback failure
at the threshold, and a later lifecycle rejection. Run the identical
public-API test source in an independent package.

Revision 2 (2026-11-14) retains revision 1 for directly selected work and adds
a periodic consumer with one downstream sample slot. A turn with that slot
occupied shall report deferral before polling or invoking work. It shall
retain the staged sample and the next release. The progress window shall
exclude the interval from the first turn that observes the occupied slot to
the first later turn that observes space. Pre-deferral elapsed time and the
warning-attempt state shall be preserved.

On resumption the host shall poll once using the same clock and invoke only
a released item. A waiting or exhausted cursor shall produce no progress
observation. The first successful empty work turn at the adjusted threshold
shall follow the revision 1 warning rule. A returned work error shall retain
the typed failure path and disable this host's cursor.

Acceptance: verify retained output, release and input across repeated deferred
turns, one late release with observation-based re-arming, no warning on an
early or waiting turn, a warning at the adjusted threshold, and returned
failure at that threshold with no further release. Re-run revision 1 and
the periodic cases in the same independent public-API package.

Revision 3 (2026-11-15) adds a downstream congestion warning to the periodic
host. While the downstream slot remains occupied, the first turn at or after
the congestion threshold shall return the exact warning and its queue outcome.
Measure elapsed time from the first observed deferral on the same clock.
Attempt the warning once per observed deferral, including a queue rejection.
The first turn observing room shall end the deferral and re-arm the warning.
The warning shall preserve the staged sample, next release, input, sample
window and application state.

Acceptance: verify the turns immediately before and at the congestion
threshold, suppression after a recorded or rejected warning, FIFO preservation
on rejection, a late warning after re-arming, and draining at equality.
Preserve both prior sample-window policies and the typed work failure path.
Run the identical public-API tests in an independent package.

Revision 4 (2026-11-16) adds a separate diagnostic output turn to the serial
consumer. The handoff shall own one sink and retain at most one pending event
from the existing FIFO. An output turn shall use the pending event first or
dequeue the oldest event when the slot is empty. It shall offer at most one
whole event to the sink. Acceptance shall clear the pending slot and return
that event. Rejection shall return the typed sink error and keep the exact
pending event for a later turn. An empty turn shall leave the sink untouched.

While a sink rejection is pending, the host shall remain free to select work
turns under the existing rules. Queue saturation shall keep its exact event
and outcome visible in the existing turn result or work error. Only events
accepted by the FIFO shall enter the handoff. A sink used for explicit retry
shall accept the entire event or reject it without accepting any part.

Verify repeated sink rejection, queue refill while the head is
pending, exact retry in FIFO order, idle output, and typed work failure with
both a queued event and a saturated queue in separate histories. Run the
identical public-API tests in an independent package.

Revision 5 (2026-11-17) adds explicit queue retry for a returned work failure
in the periodic consumer. The caller shall save the exact event in one retry
slot only when the typed work error reports `QueueFull`. A recorded event or
a lifecycle rejection shall leave an empty retry slot. A retry turn shall
offer the saved event to the same FIFO at most once, keep it on `QueueFull`,
and clear it on `Recorded`. An empty retry turn shall leave the FIFO alone.
The original work error and attempt remain available as history.

To verify revision 5, fill the FIFO while an older record is pending at the sink,
preserve the rejected failure through a full retry, and admit it when a later
output turn frees the FIFO entry. Keep both older records ahead of the failure
at the sink, and preserve its original timestamp and the Failed application
and disabled cursor. Verify that recorded or absent original attempts and
repeated empty retries produce no duplicate. Run the identical public-API
tests in an independent package.

### RFF-LIB-REQ-017 — Continue periodic peer work after a returned failure

Revision 1 (2026-11-18). A runnable public-API consumer shall pair two
running applications in one direct runtime with one periodic cursor each,
one manual clock and a shared capacity-one event queue. One caller-selected
turn shall poll at most one cursor and invoke work only after its release.
When work returns an application error, the host shall discard the selected
cursor and expose the exact typed work error and failure-event attempt.
Selecting the disabled cursor again shall perform no poll or work.

The peer shall keep its next release and run on later selected turns while
the diagnostic queue is full and after it drains. An occupied queue shall
preserve its older record if it rejects the failure event. The host shall
select diagnostic dequeue separately from work.

Acceptance: execute the sample with an admitted failure event and verify
the typed error, event identity, timestamp, selected Failed state, preserved
peer release, and repeated healthy callbacks. Verify the initial queue-full
path in a separate test. Build, lint, test and run identical source as an
independent Cargo binary.

Revision 2 (2026-11-19) adds a second independently registered failing sampler
and two inline event retry slots to the runnable consumer. Only queue-rejected
application failure events shall enter these slots, in host observation order.
Each failing cursor shall remain disabled, bounding this mission at two
terminal failure events. Original typed errors shall remain available.

One explicit retry turn shall offer only the oldest retained event to the
shared FIFO. QueueFull shall preserve both slots. Recorded shall remove only
that oldest record, retaining the other for a later turn. An empty retry turn
shall leave the FIFO unchanged. Healthy peer work shall remain selectable
while both slots and the FIFO are occupied. Retry shall preserve the original
source, severity, identifier and timestamp. Ordering among retained events
is observation order; the shared FIFO still orders successful acceptance.

Acceptance: preserve revision 1 histories, test both sampler failure orders,
repeated full retries, exact two-event recovery over separate turns and no
duplicates after draining. Verify that recorded events and lifecycle
rejections add no retry record. Run the identical source in an independent
binary, retaining the original runnable trace as an exact prefix.

Revision 3 (2026-11-20) adds an optional diagnostic-priority work turn.
While a rejected failure remains retained, selecting an enabled sampler
shall return `DeferredForDiagnostics` before polling or invoking work.
Its next release and lifecycle state shall remain unchanged. Heartbeat
turns shall remain selectable; a disabled sampler shall return `Disabled`.
Retry and dequeue shall remain separate explicit turns. Admission of the
last retained event shall remove the gate even while that event occupies
the FIFO. The original unguarded work policy shall remain available.

Acceptance: preserve earlier histories and the 14-line executable prefix.
Test both sampler orders, repeated deferral before/after freeing FIFO space,
full retry, healthy work, disabled selection, and the exact retained release.
After admission, verify the overdue sampler's typed failure and later
timestamp, retaining its new rejected event behind the older queued event.
Verify empty-backlog waiting/lifecycle paths and the runnable priority
trace. Run identical source in an independent binary. The policy depends
on this mission's healthy heartbeat and terminally disabled failing roles;
it supplies no global ordering, fairness or output-delivery guarantee.

### RFF-LIB-REQ-018 — Shared inspection of owned applications

Revision 1 (2026-11-22). Both runtime owners shall expose
`application(&self, ApplicationId) -> Result<&A, LifecycleError>` so a host
can inspect application-owned observations between callbacks without a
borrowed external observation slot. Every known record shall remain
inspectable in Registered, Running, Stopped and Failed states. Lookup shall
invoke no application callback, change no lifecycle state and consume or
clear no inbox entry. An unrepresented slot shall return the existing
`UnknownApplication` error. Keys retain their runtime-local scope and
cross-runtime equal-slot alias limitation.

The returned shared borrow shall be tied to the owner and shall expose no
mutable application or inner-runtime reference. Application-defined
interior mutation and shared-reference side effects remain possible;
inspection does not establish arbitrary-code isolation or recovery.

Acceptance: a public-only consumer shall observe ordinary owned fields
across lifecycle, work and message dispatch, selected returned failure and
healthy peer progress. Check unknown slots, queue preservation before
dispatch, exact selected clearing on failure and post-failure diagnostics.
Compile-fail probes shall reject mutable application calls and mutable owner
use overlapping a live inspection borrow; positive counterparts shall
compile. Check, lint and test identical consumer source in an independent
Cargo package. Existing consumer histories remain unchanged.

### RFF-LIB-REQ-019 — Application-owned output handoff

Revision 1 (2026-11-23). A public-only runnable consumer shall stage one
non-Copy, non-Clone fixed-size output in application-owned storage. An
application-defined shared-reference method shall move that output to the
host through the existing application lookup, leaving the application slot
empty. A second take shall return None without another callback. Production
shall reject an occupied application slot without replacing its older value.

The host shall retain at most one taken output. An occupied host slot shall
gate new work and further takes. A separate sink turn shall move the record
to a typed sink; definite rejection shall return ownership to that same
host slot. An empty sink turn shall make no sink call. Successful acceptance
shall empty only the host slot. Handoff is application policy, not a new
framework output service or mutable application accessor.

Acceptance: preserve all existing consumers. Verify direct and messaging
owners, empty/repeated takes, sink rejection and later acceptance, no work
while host output is pending, stop/restart retention and post-failure drain.
A defensive full application-slot failure shall preserve the older output,
the exact typed error, selected inbox clearing and healthy peer progress.
Taking output shall not dispatch or clear queued messages or change state.
Build, lint, test and run identical source in an independent path-dependent
binary. Record exact bytes/hash, metadata and output. Typed sink acceptance
is local ownership transfer; no reliable transport, durability, recovery,
concurrency or external-adoption claim follows.

### RFF-LIB-REQ-020 — Returned message-callback failure events

Revision 1 (2026-11-24). MessagingRuntime shall offer an opt-in operation
that delegates exactly once to dispatch_one and reports a returned
application message error after terminal Failed commitment and selected
inbox cleanup. It shall preserve the original MessageDispatchError and
exact discarded-delivery count, excluding the attempted in-flight item
and including accepted self-publications still queued at failure.

Only a returned application error shall read the caller-supplied clock
once and attempt one application-sourced Error event with a caller-supplied
identifier. The typed result shall retain that exact event and Recorded
or QueueFull outcome. Empty, successful and lifecycle-rejected dispatches
shall read no clock and attempt no event. Older queued events and accepted
peer publications shall remain intact. Reporting shall add no implicit
retry, rollback or recovery; explicit retry uses the original event.

Acceptance: verify all no-event paths and lifecycle rejection states,
exact error/source chain and ownership accessors, self/peer effects before
failure, selected clearing, peer progress, one clock read, event fields,
saturation and explicit retry without duplicate reporting on later failed
dispatch. Inspect cleanup-before-clock ordering. Run identical public-only
tests in an independent path-dependent Cargo package, checking source
bytes/SHA256 and metadata. Preserve existing dispatch/work-event tests.

### RFF-LIB-REQ-021 — Returned-stop failure events

Revision 1 (2026-11-26). Runtime and MessagingRuntime shall offer opt-in
stop operations that delegate exactly once through their existing stop path.
Success shall preserve ApplicationState or MessagingStopOutcome, respectively.
A returned application error shall commit terminal Failed and complete selected
inbox cleanup before one injected clock read and one application-sourced Error
event with a caller-supplied identifier. The result shall preserve the original
RuntimeStopError, source chain, optional exact FailureEventAttempt and messaging
discarded-delivery count.

Success and lifecycle rejection shall read no clock and attempt no event.
Saturation shall preserve older events, the stop error and the rejected event
with its original timestamp for explicit caller retry. Reporting shall add no
implicit retry, recovery or rollback; later rejected stops shall not duplicate
reporting. Peer queues and progress shall retain ordinary-stop semantics.

Acceptance: public-only tests cover direct and messaging success/failure,
all non-running states and unknown identities, exact error/source/accessors,
one timestamp, event fields, selected clearing, retained peer FIFO/work,
saturation and explicit retry without duplicate reporting. Inspect owner
cleanup before the clock call. Run identical tests in an independent Cargo
package and compare bytes/SHA256 and metadata. Preserve existing stop, work
and message diagnostic tests and runtime-local identity limitations.

### RFF-LIB-REQ-022 — Host elapsed-clock integration

Revision 1 (2026-11-27). A reusable HostClock shall implement Clock using one
private host Instant origin captured at construction. Each read shall sample
the host once and return its saturating elapsed duration from that origin.
An observation before the origin shall map to zero without duration addition
or panic. Default shall construct a fresh origin. The adapter shall retain
only its origin and perform no waiting, application dispatch or background work.

Existing ManualClock behavior and time consumers shall remain unchanged.
Clock observation does not explicitly advance the source; host time may pass
between reads. Origins are instance-local and untagged. Host readings inherit
platform accuracy, regression and suspend limitations; no clock recovery,
cross-origin ordering, UTC, steady-rate or real-time guarantee is provided.

Acceptance: deterministic private tests check exact nanosecond conversion,
equal observations and pre-origin saturation. A public-only runnable consumer
shall use a finite host-owned polling loop, one periodic cursor and explicit
ordinary work. Controlled tests of that same turn shall use ManualClock for
waiting, equality, overdue coalescing and lifecycle rejection. Live-clock
checks shall require no positive elapsed threshold or wall-time deadline.
Check/lint/test/run identical source in an independent path-dependent binary,
inspect metadata and compare exact source bytes/SHA256. Live output counts
may differ; finite turn bounds and shutdown shall remain observable.

### RFF-LIB-REQ-023 — Bounded startup and cleanup consumer

Revision 1 (2026-11-28). A runnable public-only consumer shall start three
distinct, initially Registered applications in a fixed order. It shall stop
starting at the first error, preserve the original typed RuntimeStartError
and leave the later applications untouched. It shall then stop only the
successfully started prefix in reverse order, continuing after a stop error
and retaining every exact typed result in at most three inline report slots.
Complete startup shall leave all three Running until a separate explicit
reverse shutdown uses the same cleanup policy.

The failed startup application shall remain Failed after a returned callback
error and receive no stop callback. Cleanup shall not claim rollback of its
effects, recovery, or independent proof of application resource cleanup.
The fixed order and distinct same-owner identities are consumer setup
invariants, not a new generic framework group API.

Acceptance: verify all-success order and explicit shutdown, first/middle/last
startup failures, untouched suffix, original non-Copy errors and source
chains, multiple cleanup failures with continued cleanup, and lifecycle
rejection without falsely including that application in the started prefix.
Check exact bounded report ordering and callback observations. Build, lint,
test and run identical source in an independent path-dependent Cargo binary;
inspect metadata, exact bytes/SHA256 and deterministic stdout. Preserve
existing consumers and public API contracts.

### RFF-LIB-REQ-024 — Bounded host configuration input

Revision 1 (2026-11-29). A runnable public-only consumer shall read one finite
input for a mission configuration of exactly two bytes: schema version 1 and
a percent in 0..100. It shall accumulate short reads into three inline bytes,
including one overflow probe, and activate only after observed EOF. It shall
reject oversized input immediately without draining the remainder; any read
error, including Interrupted, shall abandon the candidate with its original
I/O error retained. An impossible reported read count shall be rejected before
indexing or length arithmetic. No read shall receive an empty buffer.

Only a complete bounded candidate shall reach the existing runtime replacement
API and retained mission validator. Input or validation rejection shall leave
active content, rollback availability and revision lineage unchanged. A later
explicit ordinary-work callback shall observe accepted bytes and revision;
activation shall not itself invoke work. Rollback shall retain existing
consume-once and monotonic acceptance-revision semantics.

Acceptance: verify short reads and EOF, empty/truncated/extra/version/range
rejection, prefix followed by I/O error, preserved non-Copy I/O source,
overflow without draining, invalid reader counts, callback separation, rejected
replacement with rollback intact, consume-once rollback and fresh acceptance
revision. Run a real host file through the same loader. Check/lint/test/run
identical source in an independent path-dependent binary; inspect metadata,
exact bytes/SHA256 and deterministic stdout. Calls must return; bounded input
storage and read invocations do not establish a deadline, atomic filesystem
snapshot, authenticity, durability or a new framework wire format.

### RFF-LIB-REQ-025 — Dispatch-time configuration visibility

Revision 1 (2026-11-30). ApplicationMessageContext shall expose the existing
optional immutable ApplicationConfigurationView for the snapshot active when
the synchronous message callback runs. A queued delivery shall not capture
configuration at admission. None shall mean no owned table; a configured empty
table shall produce Some. The view shall contain the original acceptance
revision and used bytes without exposing table mutation, validator type or
storage bound. A view may remain borrowed across context publication.

Replacement and rollback shall remain exclusive owner operations between
callbacks. Successful or failed message handling shall not change configuration
or its retained rollback history. Existing dispatch, failure-event, selected
cleanup and accepted-peer-effect semantics shall remain intact. Start, stop
and restart callbacks shall remain context-free.

Acceptance: a public-only command consumer shall apply the dispatch-time limit
and record the observed revision across queued-before-replacement input,
rejected replacement, rollback, fresh acceptance and restart. Verify absence,
configured empty content, view retention across publication, callback
suppression, original returned errors, exact selected cleanup, accepted peer
effects and opt-in failure events. Check/lint/test identical source in an
independent Cargo package and inspect metadata, exact bytes and SHA256.
Borrowed views shall remain callback-scoped; application-owned copies do not
update after replacement. Revisions do not authenticate configuration origin.

### RFF-LIB-REQ-026 — Command-driven configuration handoff

Revision 2 (2026-12-14; extends revision 1 of 2026-12-01). A runnable public-only
consumer shall stage one owned configuration request during a message callback
and activate it only during a
separate explicit host turn. The fixed request shall contain a caller-provided
correlation byte and exactly two candidate bytes: schema 1 and percent 0..100.
Framing errors shall return a typed callback failure; semantic rejection shall
occur through the existing runtime validator without failing the requester.

The application shall retain at most one non-Copy request. The host shall
retain at most one result containing the original correlation byte and exact
typed replacement result. Controller dispatch shall defer while either slot
is occupied. Activation shall not take a request when the result slot is full
or the requester is not Running. Staged requests shall survive stop and terminal
failure; restart may resume a Stopped requester, while Failed remains terminal.
Taking the application request and host result shall be explicit ownership moves.

Acceptance: verify callback/activation/work separation, subsequent message
visibility, request/result gates preserving queued commands, repeated idle turns,
semantic rejection preserving active/rollback/revision lineage, exact typed
errors and source chains, stop/restart and terminal deferral, malformed framing
and independent healthy-peer progress. Check/lint/test/run identical source in
an independent Cargo binary, inspect metadata, exact bytes/SHA256 and stdout.
No library API, mutable callback context, reliable transport, authentication,
deduplication or automatic recovery is implied by the consumer's local handoff.

An optional file path shall select exactly one three-byte configuration command
instead of the unchanged fixed scenario. A reader with four inline bytes shall
observe EOF before returning the framed request. Empty/truncated input, an extra
byte, any read error and an impossible reported count shall return a typed input
error before admission. No read error shall be retried automatically. The loader
shall perform at most four calls for conforming readers; every call must return.
Reading shall neither enqueue nor dispatch nor activate configuration.

The file driver shall perform admission, dispatch, activation, result taking and
later peer observation explicitly. A complete semantic-invalid command shall
reach the normal typed activation rejection, retain Running applications and
leave the active snapshot unchanged. On successful driver completion, including
semantic rejection, stop both applications and flush the writer. Other errors
shall propagate without automatic retry or guaranteed teardown. Test short reads,
EOF probes, framing/read failures and source chains, normal/rejected driver
output, writer/flush errors and unchanged default output. Execute real accepted,
semantic-rejected and malformed files through both the example and identical
independent binary. Observed EOF is not an atomic filesystem snapshot; result
printing and flush do not establish durable activation or physical delivery.

### RFF-LIB-REQ-027 — Immutable host configuration inspection

Revision 1 (2026-12-02). Runtime and MessagingRuntime shall expose the optional
active configuration through the existing immutable ApplicationConfigurationView
without invoking an application callback or validator. The view shall borrow
only the used bytes and original table-local acceptance revision. None shall
mean no table; a configured empty table shall yield Some. Inspection shall be
available without application trait bounds and regardless of lifecycle state.
Direct-runtime inspection shall also require no application registration.

Inspection shall not change revision allocation, rollback history, lifecycle
or inbox contents. A live view shall prevent exclusive owner operations; copied
observations shall remain unchanged after subsequent mutation. Existing work
and message contexts shall retain their current snapshot behavior. No mutable
table, validator, storage bound or rollback snapshot shall be exposed.

Acceptance: public-only tests shall inspect both owners across absent/empty
configuration, accepted/rejected replacement, consume-once rollback, fresh
acceptance, stop/restart and returned failure. Verify callback/validator counts
and retained queued messages. Compile-fail probes and corrected counterparts
shall check borrowing for both owners. Check/lint/test identical source in an
independent Cargo package; inspect metadata and exact bytes/SHA256. Revisions
remain acceptance identifiers, not origin or intervening-change guarantees.

### RFF-LIB-REQ-028 — Conditional configuration request consumer

Revision 1 (2026-12-03). A separate public-only serial consumer shall capture
the active acceptance revision during command dispatch in one owned non-Copy
controller request with a correlation byte and fixed two-byte candidate.
One explicit host activation turn shall compare that revision with the active
host view and immediately perform ordinary replacement only on equality.
The host shall retain at most one typed result. Mismatch shall move the request
into a conflict result retaining correlation and expected/current revisions,
without invoking validation, replacing content or consuming a revision.
Matching replacement shall retain the exact existing typed success/error.

Both occupied request and result slots shall gate controller dispatch. A full
result slot or nonrunning requester shall prevent taking a pending request.
Stop/restart shall preserve the expectation and recheck it on resumed activation;
terminal failure shall defer retained requests. Healthy peer work shall remain
selectable. A consumed conflict shall require a fresh command rather than
silently retrying with a new expectation.

Acceptance: verify unchanged success, changed-revision conflict, equal-byte
replacement conflict, rejected replacement without conflict, and replacement
followed by rollback to the expected revision deliberately allowing activation.
Verify next acceptance follows the retained high-water mark, rollback history
survives conflict, validation is skipped on mismatch, dispatch-time rather than
enqueue-time capture, exact typed rejection, gates, lifecycle and peer progress.
Check/lint/test identical source in an independent Cargo package; inspect
metadata, exact bytes and SHA256. Preserve the unconditional consumer and all
library behavior. Revision equality means the accepted snapshot is active now;
it does not detect every intervening change, authenticate origin or establish
transactionality, durable activation or remote acknowledgement.

### RFF-LIB-REQ-029 — Returned-start failure events

Revision 1 (2026-12-04). Runtime and MessagingRuntime shall offer opt-in
start operations delegating exactly once through their existing start path.
Success shall preserve ApplicationState. A returned application error shall
commit terminal Failed and finish owner-specific selected inbox cleanup before
one injected clock read and one application-sourced Error event using the
caller-supplied identifier. Preserve the exact RuntimeStartError, Error::source,
optional exact FailureEventAttempt and messaging discarded-delivery count.
Success and lifecycle rejection shall read no clock and attempt no event;
rejection shall preserve inboxes. Saturation shall preserve older events,
the original start error and the rejected record/timestamp for explicit retry.
Reporting shall add no implicit retry, compensation, rollback or recovery.
Later rejected starts shall emit nothing. Peer queues and work shall retain
ordinary-start behavior; ordinary start and restart shall remain unchanged.

Acceptance: public-only tests shall check both owners' success and non-Copy
application error, source/ownership accessors, Running/Stopped/Failed/unknown
rejections, exact event fields and single clock read, peer FIFO/work and full
queue with explicit original-record retry. Review cleanup-before-clock ordering
in source. A partial-start consumer shall retain the primary structured start
failure while separately reverse-cleaning its successful prefix and preserving
cleanup results. Check/lint/test identical source in an independent Cargo
package; inspect metadata, exact bytes and SHA256. Preserve existing lifecycle,
stop/work/message reporting and startup-cleanup tests.

### RFF-LIB-REQ-030 — Finite schedule inspection

Revision 1 (2026-12-05). WorkSchedule shall expose its next unattempted
ScheduledWork as a copied Option without reading a clock, invoking callbacks,
allocating, consuming an item or changing runtime state. Empty and exhausted
agendas shall return None. Repeated inspection shall preserve remaining count
and configured equal-time order. A copied item shall remain unchanged after
later execution advances the agenda.

Acceptance: a public-only serial host shall use the selected application to
defer execution while a bounded output slot is occupied, preserving the item
and zero clock reads until explicit draining. Verify release-time inspection,
waiting, equal-time advancement and exhaustion through both runtime owners.
Lifecycle rejection and returned work failure shall retain existing final
consumption, exact errors and messaging selected cleanup/peer retention.
Check/lint/test identical source in an independent Cargo package; inspect
metadata, exact bytes and SHA256. Inspection supplies no reservation, readiness,
due-time decision, origin validation, skipping or automatic execution policy.

### RFF-LIB-REQ-031 — Finite work release for host composition

Revision 1 (2026-12-06). WorkSchedule shall offer a public poll operation
returning Complete, Waiting or Released without invoking application work.
Complete shall read no clock. A pending item shall read the injected clock
exactly once; a future item shall remain unchanged. At or after its scheduled
instant, exactly one item shall be consumed before returning its copied
ScheduledWork and observed instant. Equal-time items shall retain configured
order. Polling shall allocate no additional storage and perform no lifecycle,
runtime-origin or clock-origin validation.

Release shall be final regardless of subsequent host execution, rejection,
failure or disposal. Hosts shall choose the work operation and any bounded
retention/retry policy. Both existing run_next_scheduled_work operations shall
share this timing/consumption decision and retain their exact success, error
and owner-specific cleanup contracts.

Acceptance: public-only tests shall verify empty/exhausted clock suppression,
waiting, inclusive/overdue release, equal-time order, release without execution,
mixed polling/execution and later lifecycle rejection. Direct and messaging
hosts shall compose released items with existing work_with_failure_event,
retaining exact owned errors, release and event timestamps, selected inbox
cleanup, healthy-peer FIFO/work, event saturation and explicit original-record
retry. Check/lint/test identical source in an independent Cargo package;
inspect metadata, exact bytes and SHA256. Release does not prove invocation,
completion, delivery, fairness, timing guarantees or automatic recovery.

### RFF-LIB-REQ-032 — Declared and verified Rust support floor

Revision 1 (2026-12-10). The unpublished package shall declare Rust 1.98 as
its minimum supported compiler in Cargo metadata. This is a conservative
support boundary, not a claim that older compilers cannot build the source.
Current stable remains recommended. Public functionality, examples and tests
shall retain the same contracts on the supported floor.

Acceptance: independent Windows CI jobs shall test the same event revision.
The 1.98.0 job shall record checkout/compiler/Cargo and run locked all-target,
all-feature checking, workspace tests and warnings-denied rustdoc. The stable
job shall retain the complete existing host baseline. Inspect Cargo metadata
and check/lint/test/run the identical quickstart in an independent package on
the floor, including source bytes/SHA256 and dependency graph inspection.

Future floor changes shall state a concrete need, update manifest/support
guidance and CI together, and pass replacement floor and stable checks.
No automatic rolling floor or support duration is promised. Intermediate
versions are not individually tested; other hosts, compiler bug fixes,
reproducible builds, API stability and qualification remain separate claims.

### RFF-LIB-REQ-033 — Explicit finite agenda head disposal

Revision 1 (2026-12-11). WorkSchedule shall allow the host to discard exactly
the next unconsumed item independently of due time, returning its copied
ScheduledWork. An empty or exhausted agenda shall return None unchanged.
Disposal shall advance the existing cursor once, retain every later item in
configured order and allocate no additional storage. It shall read no clock,
invoke no callback and perform no lifecycle or origin validation.

Disposal shall not mutate application state, inboxes or events, retract any
already released work or restore consumed items. Existing poll and both
run_next_scheduled_work operations shall retain their timing, final consumption,
success/error and owner-specific cleanup contracts when mixed with disposal.

Acceptance: public-only tests shall cover empty/exhausted, future and equal-time
heads, repeated/final disposal, mixed polling/execution and independent copied
results. Direct and messaging hosts shall dispose one failed-application head
per explicit turn while preserving later peer order, due-time waiting, healthy
work and messaging FIFO/selected cleanup. Check/lint/test identical source in
an independent Cargo package, inspecting metadata, exact bytes and SHA256.
Disposal establishes no execution, recovery, memory reclamation or cancellation
of effects outside the pending agenda. Broader cancellation remains undecided.

### RFF-LIB-REQ-034 — Ordinary-work output with selected fan-out retry

Revision 2 (2026-12-22) preserves revision 1 for normal transfers. A separate
explicit host turn may remove an incomplete record only when every target
that has yet to accept is terminally Failed. It shall return the original
record and both unchanged flags once, without publishing or dispatching.
An empty slot returns no record. Any outstanding nonfailed target defers
removal. A lifecycle lookup error shall propagate without consuming state.

Verify either failed subscriber, both failed, full and stopped deferral,
unknown identity, peer cleanup and later production. Retain the revision 1
tests and independent package checks. The host owns each returned result.

Revision 1 (2026-12-13). A public-only consumer shall compose ordinary work,
application-owned output handoff and targeted publication to exactly two fixed
subscribers. Work shall stage one non-Copy record containing the configuration
revision and value observed during that callback. An explicit host turn shall
move that record into one retained fan-out slot with two initially false inbox
acceptance flags. New producer work shall defer while either slot is occupied.

Each selected transfer turn shall attempt at most one unaccepted destination.
Delivered shall set only its acceptance flag; InboxFull, Unavailable and typed
publication errors shall retain the record and flags. Already accepted targets
shall receive no further offer for that record. The host shall clear its slot
only after both inboxes accept. Configuration changes shall affect later work,
not the retained record. Subscriber dispatch and output taking shall be separate
host actions, gated against an occupied subscriber output slot.

Acceptance: verify partial acceptance/full-inbox retry without duplicate peer
enqueue, production and dispatch gates, unchanged captured configuration,
selected unavailable/restart progress, typed publication errors retaining owned
state and stop clearing an accepted copy without resetting its acceptance flag.
Verify final handoff, later production and healthy-peer effects. Check/lint/test
identical source in an independent Cargo package; inspect metadata, exact bytes
and SHA256. This fixed serial consumer supplies enqueue history, not processing
acknowledgements, transactional fan-out, durable delivery or automatic recovery.

### RFF-LIB-REQ-035 — Retained configuration-result output

Revision 1 (2026-12-15). A separate public-only serial consumer shall compose
staged configuration commands, exclusive host activation and bounded result
presentation. One application-owned non-Copy request and one host-owned non-Copy
result shall gate controller dispatch; an occupied result shall also defer
activation before taking a request or invoking the validator. Healthy peer work
shall remain selectable while result output is deferred.

The presenter shall own one writer, the exact typed activation result, one fixed
render buffer and an accepted-byte cursor. One explicit output turn shall make
at most one writer call. Short acceptance shall advance only the accepted prefix;
an I/O error, zero acceptance or impossible reported count shall retain the
result, rendered bytes and prior cursor. Preserve original I/O error ownership.
No error, including Interrupted or WouldBlock, shall be retried automatically.
Only complete byte acceptance shall move the original result to the caller and
free its slot. A later explicit flush shall not restore an accepted result on
failure. Dropping the presenter abandons its state; it provides no durable replay.

Acceptance: verify partial write/error/explicit resume without duplicate bytes,
one-call turns, exact accepted and semantic-rejected typed results, source
identity, zero/invalid counts, request/result gates preserving FIFO and
configuration lineage, peer progress, later activation and separate flush
failure. Check/lint/test identical source in an independent Cargo package and
inspect metadata, exact bytes and SHA256. Preserve the existing configuration
command/file example. This consumer defines local writer acceptance, not remote
acknowledgement, durable activation, reliable transport or automatic recovery.

### RFF-LIB-REQ-036 — Shared inbox head inspection

Revision 1 (2026-12-17). MessageBus and MessagingRuntime shall let the host
borrow the oldest queued Message for a selected inbox. A known empty inbox
shall return Ok(None) in any lifecycle state. An unknown position shall
return the existing InboxAccessError with the supplied identity. Lookup
shall use the same owner-local identity rules as pending.

Inspection shall allocate no storage, copy no message, compare no topics
and invoke no callback. It shall preserve all inboxes, capacity, FIFO order,
lifecycle and existing dispatch and cleanup semantics. The reference shall
borrow the owner. No new callback capability or host dequeue through
MessagingRuntime is granted.

Acceptance requires a public-only host with two independent output slots
selected by payload on one topic. Exercise deferral without skipping a head,
progress on the other channel when first, separate peer progress, explicit
resume and callback publication. Verify repeated observations, full and
empty queues, unknown IDs, standalone dequeue, stop/restart, terminal
failure and exact discards. Check the live borrow against conflicting and
corrected owner mutations. Check, lint and test identical consumer source
independently and inspect metadata, exact bytes and SHA256. Inspection
provides no reservation, dispatch guarantee or validation of ID origin.

Revision 2 (2026-12-18) extends the two-channel host only. Retain revision
1 and its six consumer histories. Before dispatching a queued relay input,
the serial host shall check the relay's fixed, distinct, subscribed recorder.
Report a wait for start, restart or inbox space when the recorder is
Registered, Stopped or Running at capacity respectively. Report a Failed
recorder as a terminal destination error. Leave the input, both lifecycles,
all queued samples and outputs intact on each of these paths.

Recheck on every explicit turn. A Running recorder with room shall allow
one ordinary relay dispatch, even if an older recorder head awaits output.
An empty relay shall retain ordinary empty and lifecycle outcomes. No extra
retry slot, reservation or callback change is required.

Acceptance requires repeated deferral under saturation, rejection of a
second relay input, ordered resume after freeing one slot, start and restart
with selected cleanup, terminal failure and explicit abandonment. Contrast
direct dispatch without the host check. Verify the extended public consumer
independently under the same source and borrowing checks as revision 1.

### RFF-LIB-REQ-037 — Inspect inbox fullness

Revision 1 (2026-12-20). A host shall be able to ask MessageBus or
MessagingRuntime whether one inbox has reached its configured delivery
limit in one checked lookup. Return Ok(true) exactly when all logical
slots are occupied, Ok(false) otherwise, and InboxAccessError with the
supplied ID for an unknown position. Use the same limit as enqueue.

Inspection shall leave every queue and lifecycle state unchanged, allocate
nothing, copy no messages and invoke neither topic comparisons nor callbacks.
It shall reserve no slot and make no claim about subscription, lifecycle
availability or acceptance of a later publication.

Check both owners against their existing independent occupancy histories.
Exercise unknown IDs, stale observations, rejection, refill, callback
publication, stop, restart and terminal failure. Use the query in the
composition driver and recorder relay. Preserve their distinct waits,
failure handling, transcripts and all existing tests. Verify both consumers
in independent packages with identical source.

## Source-quality tooling requirements

### RFF-QUALITY-REQ-001 — Reproducible Rust quality review

Revision 1 (2026-12-01). A repository-owned local tool shall analyze every tracked
handwritten Rust file and export function-level size, token, parameter, branching,
cognitive-estimate and syntactic-nesting observations with source locations.
A Rust AST shall control named-function inventory and parameter counts; syntax
errors, missing function coverage or unexpected tool versions shall fail clearly.
Missing measurements shall not become zero. Tool-specific definitions and known
limitations shall accompany the report.

The report shall include file change counts over an explicit Git revision/window
and a documented local prioritization score, without claiming CodeScene Code
Health. A narrow parser-based confusing-expression review shall distinguish local
Rust candidates from empirically studied C/C++ atoms. Thresholds shall be locally
reviewed indicators; no metric alone shall justify fragmentation or a safety claim.

Acceptance: pin and validate tools on representative Rust fixtures; verify output
schema, syntax/coverage failures, real parameter counts, grouping candidates and
Git counting. Retain before/after measurements for any selected refactor and all
existing behavioral tests. Document exact commands, source/tool versions and
remaining limitations. Keep runtime dependencies and public behavior unchanged.

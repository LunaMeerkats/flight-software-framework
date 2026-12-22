# Roadmap

The 2026-12-23 [command-session guidance](COMMAND_SESSION.md#decide-whether-to-retry-or-cancel)
covers pending replies across subscriber failure and restart. Two new
histories verify the existing RFF-LIB-REQ-014 revision 1 policy.
The [review](verification/COMMAND_SESSION_REVIEW.md#pending-replies--2026-12-23)
records the limits of cancellation and retry.

The 2026-12-22 [two-subscriber host](WORK_OUTPUT_FANOUT.md#end-an-incomplete-fan-out-after-failure)
can return incomplete output once every remaining destination has failed.
RFF-LIB-REQ-034 revision 2 amends [ADR-0061](adr/0061-work-output-fanout.md)
without changing normal transfers. The [review](verification/WORK_OUTPUT_FANOUT_REVIEW.md#terminal-failures--2026-12-22)
covers peer progress, cleanup and subsequent production.

The 2026-12-21 [inbox fullness query](INBOX_INSPECTION.md#check-for-a-full-inbox)
implements RFF-LIB-REQ-037 under [ADR-0068](adr/0068-inbox-fullness.md).
Command intake and relay dispatch share the enqueue limit check. Both
hosts keep their own lifecycle and retry decisions. The
[review](verification/INBOX_INSPECTION_REVIEW.md#inbox-fullness--2026-12-21)
covers stale observations, cleanup and the two independent consumers.

The 2026-12-20 [composition example](COMPOSING_APPLICATIONS.md#try-your-own-commands)
accepts caller-supplied percentages under RFF-LIB-REQ-002 revision 3 and
[ADR-0067](adr/0067-composition-admission.md). When the relay fills,
the host waits before parsing the next value and continues draining work.
The [review](verification/COMPOSITION_REVIEW.md#command-admission--2026-12-20)
covers repeated pauses and the effects of a late input error.

The 2026-12-19 [composition burst](COMPOSING_APPLICATIONS.md#run-a-burst-without-losing-queued-commands)
extends RFF-LIB-REQ-002 to revision 2 under
[ADR-0066](adr/0066-composition-burst.md). The host chooses between
dispatch and output collection as space permits. The
[review](verification/COMPOSITION_REVIEW.md#composition-burst--2026-12-19)
also covers the default run and direct failure cases. No framework scheduling
policy or delivery guarantee is added.

The 2026-12-18 increment extends the [inbox consumer](INBOX_INSPECTION.md#keep-relay-input-queued-under-backpressure)
under RFF-LIB-REQ-036 revision 2 / [ADR-0065](adr/0065-relay-backpressure.md).
The relay keeps its input until the recorder can accept a sample. The host
distinguishes a terminal destination from a temporary wait. The
[review](verification/INBOX_INSPECTION_REVIEW.md#relay-backpressure--2026-12-18)
compares guarded and direct dispatch. The library remains unchanged.

The 2026-12-17 increment adds host inspection of the oldest queued delivery
under RFF-LIB-REQ-036 / [ADR-0064](adr/0064-shared-inbox-head.md). A
[two-channel consumer](INBOX_INSPECTION.md) can defer dispatch when the
selected output is busy while a peer can still append behind that head.
The [focused review](verification/INBOX_INSPECTION_REVIEW.md) records the
shared borrow and independent consumer evidence. Reservation, reordering
and automatic scheduling remain outside the contract.

The 2026-12-16 increment completes the interrupted RFF-LIB-REQ-035 revision 1 /
[ADR-0063](adr/0063-retained-configuration-result-output.md) work item. A separate
public-only serial consumer keeps the typed configuration result, fixed rendered
line and accepted-byte cursor with one writer across explicit output turns.
Occupied requests/results gate controller progress while healthy peer work
remains selectable. The [guide](CONFIGURATION_RESULT_OUTPUT.md) and
[focused review](verification/CONFIGURATION_RESULT_OUTPUT_REVIEW.md) record
actual verification. The original command/file consumer retains its policy;
durable output and generic orchestration remain separate decisions.

The 2026-12-14 increment extends RFF-LIB-REQ-026 to revision 2 under
[ADR-0062](adr/0062-configuration-command-file.md). One optional binary file
connects bounded observed-EOF input to the existing staged command, later
activation, correlated result and peer observation. Semantic rejection remains
a normal result; framing/read errors precede admission. The no-argument
scenario is preserved. The [guide](CONFIGURATION_COMMANDS.md) and
[focused review](verification/CONFIGURATION_COMMANDS_REVIEW.md) record the
actual independent-binary and real-file evidence. No library API or general
input service is added; multiple commands and recoverable output remain
separate consumer needs.

The 2026-12-13 increment composes ordinary-work output and selected fan-out
retry through current public APIs under RFF-LIB-REQ-034 /
[ADR-0061](adr/0061-work-output-fanout.md). One owned configuration-stamped
record and two acceptance flags gate new production while only unaccepted
targets receive explicit offers. Stop-cleared accepted copies are not replayed.
The [guide](WORK_OUTPUT_FANOUT.md) and
[focused review](verification/WORK_OUTPUT_FANOUT_REVIEW.md) record the fixed
consumer, independent package and exact evidence. A generic fan-out service,
processing acknowledgements and dynamic topology need separate contracts.

The 2026-12-12 guidance correction replaces the selective-publication guide's
obsolete callback limitation with the existing application-owned
[reply retry route](CALLBACK_PUBLICATION.md). Host availability is observed per
attempt; callback availability uses the snapshot refreshed before dispatch.
RFF-LIB-REQ-009/010 and executable behavior remain unchanged. The dated
[review supplement](verification/SELECTIVE_PUBLICATION_REVIEW.md#current-callback-guidance-correction--2026-12-12)
records verification of both existing public consumers.

The 2026-12-11 increment selects RFF-LIB-REQ-033 revision 1 /
[ADR-0060](adr/0060-finite-head-disposal.md): explicitly discard one pending
finite head independently of due time. A failed-application host can account for
abandoned future work immediately while preserving later healthy entries and
their due times. Existing polling/execution and cleanup remain unchanged. The
[guide](FINITE_WORK_DISPOSAL.md) and
[focused review](verification/FINITE_WORK_DISPOSAL_REVIEW.md) record the
controlled consumer and actual evidence. Bulk cancellation and dynamic agendas
remain separate needs.

The 2026-12-10 increment selects RFF-LIB-REQ-032 revision 1 /
[ADR-0059](adr/0059-supported-rust-floor.md): declare a conservative Rust 1.98
supported floor and verify it independently of current stable. Keep stable's
full development baseline/name; the additional Windows job checks all targets,
workspace tests and warnings-denied rustdoc on 1.98.0. The
[focused review](verification/RUST_SUPPORT_REVIEW.md) records exact evidence.
This closes a downstream setup prerequisite without changing runtime APIs,
freezing the API or claiming the earliest possible compiler.

The 2026-12-09 increment selects RFF-LIB-REQ-014 revision 8 under
[ADR-0058](adr/0058-command-file-input.md). An optional file path connects the
existing bounded New reader to separate command admission, dispatch and output
turns. Finish one command's result and both replies before the next read; stop
on error, and stop applications/flush on normal EOF. The original no-argument
scenario remains a regression boundary. The
[guide](COMMAND_SESSION.md) and [focused review](verification/COMMAND_FILE_REVIEW.md)
record actual file and identical independent-binary evidence. No library API
or transport is added. Thirty-five focused/identical independent tests and the
418-test locked local baseline pass. Root/independent Codex review accepts the
complete implementation. Published 6f8176557113e1ecf493272ae072fc120ef66969 passes
exact hosted run 48159827879, all twenty configured steps, with unchanged
222-line sample output. Later evidence prose receives separate exact checks.

The 2026-12-08 documentation increment connects existing command outcome and
error policies in a [consumer guide](COMMAND_OUTCOMES.md), under existing
RFF-LIB-REQ-001 / ADR-0025. Enqueue, successful callback, mission decision and
writer acceptance have separate meanings. Entry guides and public dispatch
rustdoc point out that expected negative decisions can return successful
callbacks, while returned callback errors retain terminal cleanup semantics.
Existing consumers supply the evidence; no new error API or duplicate consumer
is needed. The [focused review](verification/COMMAND_OUTCOMES_REVIEW.md) records
actual verification and limits.

The 2026-12-07 documentation increment consolidates existing resource and setup
ownership contracts in a [consumer reference](RESOURCE_BOUNDS.md), supporting
RFF-LIB-REQ-001 under ADR-0025. It inventories reserved queues, per-call reports,
inline values and host-owned retry/output state. The
[focused review](verification/RESOURCE_BOUNDS_REVIEW.md) records evidence and
limits. APIs, requirements and executable behavior remain unchanged; choose
later capability work from concrete consumer friction.

The 2026-12-06 increment selects RFF-LIB-REQ-031 revision 1 under
[ADR-0057](adr/0057-finite-work-release.md). A finite host can release one due
item and select the existing work_with_failure_event operation without mirroring
the agenda cursor or repeating reporting policy. The
[guide](FINITE_WORK_RELEASE.md) separates release observations, later event
timestamps and bounded explicit retry. Existing scheduled execution retains its
ordinary-work behavior; actual verification belongs in the
[focused review](verification/FINITE_WORK_RELEASE_REVIEW.md).

The 2026-12-05 increment selects RFF-LIB-REQ-030 revision 1 under
[ADR-0056](adr/0056-finite-schedule-inspection.md). A copied next-item view lets
a finite host inspect the release time and gate the selected application's
output before execution consumes work. The [guide](FINITE_SCHEDULE.md) and
[focused review](verification/FINITE_SCHEDULE_REVIEW.md) record the consumer,
unchanged owner execution policy and actual verification. ADR-0057 subsequently
addresses finite release for a concrete work-reporting composition.

The 2026-12-04 increment selects RFF-LIB-REQ-029 revision 1 under
[ADR-0055](adr/0055-returned-start-failure-events.md): opt-in returned-start
events through both owners. A partial-start host retains its primary diagnostic
while separate reverse cleanup preserves every stop result. The
[guide](START_FAILURE_EVENTS.md) and
[focused review](verification/START_FAILURE_EVENTS_REVIEW.md) record the
consumer and actual verification. Restart reporting remains deferred until a
concrete consumer establishes its need.

The 2026-12-03 increment selects RFF-LIB-REQ-028 revision 1 under
[ADR-0054](adr/0054-conditional-configuration-consumer.md). A separate
[conditional configuration consumer](CONDITIONAL_CONFIGURATION.md) checks the
snapshot observed during dispatch before a later serial host activation.
Mismatch becomes a retained typed conflict; rollback to the expected revision
deliberately permits activation. Existing APIs express the policy. The
[focused review](verification/CONDITIONAL_CONFIGURATION_REVIEW.md) records nine
focused and identical independent-consumer tests, the 384-test locked local
baseline and complete root/independent source review passing. Implementation
21a813127c3aaf4cfb2fb925f18d9de5ed9ac2ae passes exact hosted run
46951632562, all 20 steps and configured host checks; all 222 sample lines match
input. Later evidence prose receives separate exact checks. Stronger history
tokens remain a separate need.

The 2026-12-02 increment implements RFF-LIB-REQ-027 revision 1 under
[ADR-0053](adr/0053-host-configuration-inspection.md). Both runtime owners
lend the active immutable configuration directly to the host. The
[guide](HOST_CONFIGURATION.md) and [focused review](verification/HOST_CONFIGURATION_REVIEW.md)
cover current bytes/revision, lineage, lifecycle-independent inspection and
owner borrowing. Conditional activation remains a separate consumer policy.

The user's subsequent 2026-12-01 direction adds [measured Rust quality review](CODE_QUALITY.md)
under RFF-QUALITY-REQ-001 / [ADR-0052](adr/0052-measured-rust-source-quality.md).
A pinned local report combines function measurements, Rust AST coverage and Git
activity. The first refactor separates callback publication and retry while
retaining all existing histories. Library runtime metrics are already modest;
continued capability work remains part of Stage 5. The
[focused review](verification/CODE_QUALITY_REVIEW.md) records exact evidence.

The 2026-12-01 increment implements RFF-LIB-REQ-026 revision 1 under
[ADR-0051](adr/0051-command-driven-configuration-handoff.md). The
[command-driven configuration consumer](CONFIGURATION_COMMANDS.md) stages one
request in a callback and retains its exact activation result on a separate
host turn. Both local slots gate controller dispatch; nonrunning requesters
retain pending requests. The [focused review](verification/CONFIGURATION_COMMANDS_REVIEW.md)
records verification. Mutable contexts, generic activation queues and remote
acknowledgement remain separate needs.

The previous RFF-LIB-REQ-025 [dispatch-time configuration](MESSAGE_CONFIGURATION.md)
consumer remains the read-only callback baseline under ADR-0050.

The roadmap is evidence-driven. A later stage may be reordered when repository
evidence changes, but scope changes must be recorded rather than implied.

## Stage 5 — Practical library use and continued development

Status: **Active**

RFF-LIB-REQ-024 and [ADR-0049](adr/0049-bounded-host-configuration-input.md)
select a [bounded configuration-input recipe](CONFIGURATION_INPUT.md).
The host reads one complete finite source, rejects overflow or I/O failure,
and delegates validation/activation through existing public APIs. Subsequent
work observations and rollback lineage stay explicit. The
[focused review](verification/CONFIGURATION_INPUT_REVIEW.md) records actual
verification; live multi-record input and persistent activation remain deferred.

RFF-LIB-REQ-023 and [ADR-0048](adr/0048-bounded-startup-cleanup-consumer.md)
select a [fixed startup/cleanup consumer](STARTUP_CLEANUP.md). It joins
ordered startup, first-error retention and reverse cleanup with every stop
result preserved, using existing public APIs. The
[focused review](verification/STARTUP_CLEANUP_REVIEW.md) records actual
consumer verification. Generic orchestration, compensation and recovery
remain deferred until concrete requirements establish their semantics.

RFF-LIB-REQ-022 and [ADR-0047](adr/0047-host-elapsed-clock.md) select a
reusable HostClock and [finite runnable polling consumer](HOST_CLOCK.md).
The adapter observes one private host origin through the existing Clock
boundary; manual scenarios remain controlled. The
[focused review](verification/HOST_CLOCK_REVIEW.md) records conversion,
consumer and independent-package evidence with platform timing limits.

RFF-LIB-REQ-021 and [ADR-0046](adr/0046-returned-stop-failure-events.md)
select opt-in returned-stop failure events through both runtime owners.
The [shutdown guide](STOP_FAILURE_EVENTS.md) connects typed stop errors,
selected cleanup and bounded event admission. The
[focused review](verification/STOP_FAILURE_EVENTS_REVIEW.md) records actual
public-only and independent-consumer verification. Start reporting is added
under ADR-0055; restart reporting remains deferred until a concrete need.

RFF-LIB-REQ-014 revision 7 integrates the message-failure operation into
the runnable command session. The
[diagnostic recipe](COMMAND_SESSION.md#report-a-returned-command-callback-failure)
joins exact typed errors, bounded event admission/retry and retained host
output while preserving healthy subscriber progress. The
[focused follow-up](verification/COMMAND_SESSION_REVIEW.md#message-failure-diagnostics-follow-up)
records actual verification and its single-terminal-producer bound.

RFF-LIB-REQ-020 and [ADR-0045](adr/0045-message-dispatch-failure-events.md)
select opt-in structured diagnostics for returned message-callback errors.
The operation preserves ordinary dispatch/cleanup, concrete message errors
and explicit event saturation. The [guide](MESSAGE_FAILURE_EVENTS.md) and
[focused review](verification/MESSAGE_FAILURE_EVENTS_REVIEW.md) retain
seven passing public-API/independent-consumer histories and the 311-test
locked local baseline. Publication evidence is recorded separately.

RFF-LIB-REQ-019 and [ADR-0044](adr/0044-application-owned-output-handoff.md)
select a [runnable owned-output recipe](OWNED_OUTPUT.md). An application
method moves a non-Copy record through existing shared lookup into one
host slot. Explicit sink rejection returns ownership; pending output gates
new work. The [focused review](verification/OWNED_OUTPUT_REVIEW.md) records
actual verification. Existing output recipes and library APIs are preserved.

RFF-LIB-REQ-018 and [ADR-0043](adr/0043-shared-application-inspection.md)
select shared application inspection through both runtime owners. A
[public-only consumer](APPLICATION_INSPECTION.md) reads ordinary owned
observations across callbacks and lifecycle changes without external Cell
slots. The [focused review](verification/APPLICATION_INSPECTION_REVIEW.md)
records actual verification; shared-reference effects remain application
policy, and mutable application access is outside this increment.

RFF-LIB-REQ-017 revision 1 and [ADR-0042](adr/0042-periodic-peer-work-after-failure.md)
provide a [runnable direct-runtime example](PERIODIC_PEER.md) with two
independent periodic cursors. The host keeps heartbeat work going while a
sampler failure shares the bounded diagnostic path.
Revision 2 adds a second terminally failing sampler and two inline retry
slots. Explicit turns retry rejected failures in observation order while
the healthy heartbeat continues. The shared FIFO orders accepted events;
the host chooses when to retry.

Revision 3 optionally gates enabled samplers on retained-event admission
while preserving heartbeat selection. Explicit retry/dequeue turns and
the original unguarded work policy remain. The
[admission-priority recipe](PERIODIC_PEER.md#admit-retained-failures-before-fresh-sampler-work)
shows how the consumer prevents fresh sampler failures overtaking retention.

RFF-LIB-REQ-016 and [ADR-0041](adr/0041-host-observed-application-progress.md)
show how a serial host can recognize overdue sample output across completed
work turns while preserving the typed returned-error path. Revision 2
composes that policy with a periodic cursor and a downstream slot. An
observed deferral preserves the pending release and pauses the sample window.
Revision 3 demonstrates one congestion warning per observed deferral,
including the queue outcome and rearming when the host sees space.
Revision 4 retains one dequeued diagnostic across definite sink rejection
and resumes FIFO output on separate host turns.
Revision 5 lets the periodic host explicitly re-offer its one queue-rejected
work failure after space opens, preserving the order of accepted diagnostics.
The [consumer guide](HOST_PROGRESS.md) describes the host policies.
The [focused review](verification/HOST_PROGRESS_REVIEW.md) records the evidence.

RFF-LIB-REQ-014 revision 6 demonstrates attribution of two cleared commands
at a successful producer stop using known serial admissions and the existing
discard count. The [command-session recipe](COMMAND_SESSION.md#account-for-queued-commands-at-stop)
distinguishes those commands from the earlier result retained through restart.

RFF-LIB-REQ-014 revision 5 brings one finite framed reader into the same
command session. The [input recipe](COMMAND_SESSION.md#read-a-new-request-from-finite-input)
explains short-read recovery, local ID issuance and why the next record
waits upstream while the saved command awaits admission.

RFF-LIB-REQ-014 revision 4 adds one host-owned retained ingress slot to the
executable command session. The [ingress recovery recipe](COMMAND_SESSION.md#retain-a-command-when-the-inbox-is-full)
shows explicit admission after capacity returns, ordered behind older
queued work and separate from subsequent callback and output effects.

RFF-LIB-REQ-014 revisions 2 and 3 keep command results and subscriber replies
in their existing slots across short writes and returned writer errors.
One active line borrows the writer until completion while peer callbacks can
stage output. The [subscriber follow-up](verification/COMMAND_SESSION_REVIEW.md#retained-subscriber-output-follow-up)
records independent gate release and exact line ordering. The fixed script
exits on writer error. The guide separates acceptance from delivery effects.

The RFF-LIB-REQ-001 [borrowed setup follow-up](verification/QUICKSTART_REVIEW.md#borrowed-setup-recovery-follow-up)
exercises a corrected attachment using the existing typed error. The
[getting-started guide](GETTING_STARTED.md#correct-a-rejected-inbox-before-startup)
shows how to retain the original runtime, application ID and borrowed host
slot. This provides a consumer recovery path before startup under ADR-0011.

RFF-LIB-REQ-015 and [ADR-0040](adr/0040-read-only-subscription-inspection.md)
add read-only membership queries so a host can check required routes without
publishing a message. The command session uses this check before startup.
The [focused review](verification/COMMAND_SESSION_REVIEW.md#subscription-inspection-follow-up)
records checks for misbound inboxes, lifecycle and queue independence, and the
identical independent binary. Revisit paired setup only if consumer evidence
shows additional assembly errors.

RFF-LIB-REQ-014 and [ADR-0039](adr/0039-runnable-command-session.md) join
validated ingress, correlated reply state, local command feedback and two
subscriber outputs in a standalone public-only executable. This closes the gap
between the existing asserting test fixture and a runnable independent recipe.
The [guide](COMMAND_SESSION.md) explains explicit host turns/drains; the
[focused review](verification/COMMAND_SESSION_REVIEW.md) records ten focused
and identical independent binary tests, exact source/output/metadata and the
253-test locked baseline passing. Complete root/independent source/document/diff
review passes. Published implementation
3d171dc22d9c2661baf4d077871ebc60cad83003 passes exact hosted run 41855764215, all 20 steps and configured host/sample checks.
Later record revisions receive separate checks. Historical callback/correlated
consumers remain unchanged; no framework runner or result transport is introduced.

RFF-LIB-REQ-013 and [ADR-0038](adr/0038-bounded-host-command-results.md)
extend the correlated consumer with one typed result slot and explicit host
dispatch gating. A host can distinguish busy requests, unmatched controls,
matching cancellation and reply acceptance progress without reading test-only
pending state. Bus acknowledgements and a library result service are deferred;
the [focused result record](verification/COMMAND_RESULTS_REVIEW.md) records
14 focused/identical independent tests and the 243-test locked baseline passing.
Complete root/independent review passes. Published implementation
4ee3c5091ff49e85b9c9595958e040c051f8bec5 passes exact hosted run 41641979417,
all 20 steps and configured host/sample checks. Existing correlation histories
and library APIs remain. Later documentation receives separate exact checks.

RFF-LIB-REQ-012 and
[ADR-0037](adr/0037-correlated-operation-cancellation.md) define a separate
[public-only consumer](CORRELATED_COMMANDS.md) to prevent a stale cancellation
from clearing newer pending work. Matching control IDs and a finite nonwrapping
host issuer use existing APIs. Original callback behavior remains unchanged.
The [focused record](verification/CORRELATED_COMMANDS_REVIEW.md) records seven
focused/identical independent consumer tests and the 236-test locked baseline
passing; complete root/independent Codex review passes. Implementation
34514bd98bb671fadb2863f5d12492b54297e37c passes exact hosted run 41450862997,
all 20 steps and configured host/sample checks. Acknowledgements, persistent
identity and multiple issuers remain outside this bounded increment.

RFF-LIB-REQ-011 and
[ADR-0036](adr/0036-explicit-callback-reply-cancellation.md) extend the existing
public consumer with explicit cancellation of its current reply. A permanently
Failed subscriber no longer requires an indefinitely occupied reply slot when
the host chooses to cancel. Accepted destination copies remain intact; ordinary
command admission, FIFO and lifecycle clearing apply. Five new regressions,
12 identical independent consumer tests and the 229-test locked baseline pass.
The [focused record](verification/CALLBACK_CANCELLATION_REVIEW.md) separates
actual review and hosted evidence. Root and independent Codex review accept the
complete diff; implementation 38e1d9ab8c5548ce5cabf2356b5af161ec2e044b passes
exact hosted run 41309924576, all 20 steps and configured host/sample checks.
No new framework service or API is needed. The correlated consumer above addresses
the subsequent stale-command risk without changing this original policy.

The preceding bounded checkpoint, RFF-LIB-REQ-010 and
[ADR-0035](adr/0035-callback-owned-selective-publication.md), extends the
publish-only message context with one selected subscribed attempt. A
[message-driven consumer](CALLBACK_PUBLICATION.md) retains reply/acceptance state
inside its application across explicit retry commands. This closes the observed
callback ownership gap without a new runner or retry service. The
[focused review](verification/CALLBACK_PUBLICATION_REVIEW.md) records actual
verification as it completes. Seven focused/identical independent consumer tests
and the 224-test locked baseline pass; root and independent Codex source review
accept the increment. Implementation e2ad3484530091e9b51e5f61ead43318187e802e
passes exact hosted run 41204737701, all 20 steps and the configured host/sample
checks. Existing host selective publication remains. Reassess concrete consumer
friction before selecting retry cancellation, lifecycle retention or coordination.

The preceding checkpoint adds subscription-respecting host publish_to under
RFF-LIB-REQ-009 and
[ADR-0034](adr/0034-subscription-respecting-selective-publication.md). A
[two-subscriber consumer](SELECTIVE_PUBLICATION.md) retains one message and
acceptance flags so a rejected destination can be retried without resending to
an accepted peer. Existing broadcast, callback and single-subscriber examples
retain their contracts. The [focused review](verification/SELECTIVE_PUBLICATION_REVIEW.md)
records actual verification, controlled consumer limits and publication.
Implementation f57819985c3f0320f992c9b237324edc83874733 passes exact hosted
run 41061628585, all 20 steps and 217 workspace tests. Nine identical independent
consumer tests, metadata/hash and complete root/independent Codex review pass.
Its callback feedback follow-up is the bounded checkpoint above; do not infer
a general retry service from either fixed consumer.

[ADR-0025](adr/0025-practical-library-development.md) records the user's direction
to build a practical library and progress beyond v0.1 autonomously. Stages 0–4
below retain their historical evidence; they do not cap the product programme.

First assess a representative downstream consumer against the public API,
getting-started documentation and current sample. Identify the most consequential
integration friction or missing capability, then select one executable vertical
slice. Establish traceable requirements before extending behavior. Use real
consumer evidence to balance capability development, API simplification,
documentation, fault testing and portability research.

Entry evidence is the reviewed host baseline. Subsequent checkpoints must show
the selected consumer use working through supported public APIs, with explicit
errors/bounds and runnable guidance, or resolve a concrete research uncertainty
blocking that use. Do not report adoption or practical readiness before those
observations exist. Release, publication and consequential decisions keep their
separate gates; routine work beyond v0.1 requires no additional permission.

The first selected increment is the [public-API quickstart](GETTING_STARTED.md):
one bounded command handler, explicit lifecycle and dispatch, ingress saturation
and host observation. [ADR-0026](adr/0026-public-api-quickstart.md) selects a
standard tested example plus actual independent Cargo path-dependency verification,
avoiding a second maintained crate or unsupported service-context expansion.
RFF-LIB-REQ-001 defines the new integration evidence without changing v0.1 meanings.
The [verification record](verification/QUICKSTART_REVIEW.md) carries actual results
and limits. Checkpoint c772dd960fe45b8cbc440dd1101587e101d1244d passes exact
hosted run 39258022861, all 20 steps and 154 workspace tests. Later candidates
should follow concrete consumer friction observed
here, including heterogeneous composition and ordinary-work service access.

The second selected checkpoint is
[independent application composition](COMPOSING_APPLICATIONS.md), under
RFF-LIB-REQ-002 and [ADR-0027](adr/0027-independent-application-composition.md).
It tests two independently implemented applications, explicit mission enum
delegation, typed error-source retention and bounded peer progress after failure,
including actual independent Cargo package execution. The
[focused record](verification/COMPOSITION_REVIEW.md) carries results and limits.
Checkpoint d63d4f88d23a70cfd0fd4badf3efeba88ca3bb8d passes exact hosted
run 39429032917, all 20 steps and 158 workspace tests including its four new
regressions. Complete autonomous source/document/diff and consumer review passes.
Assess further adapter or service capability from concrete consumer friction;
do not infer a generic adapter need from this pair alone.

The third selected checkpoint is
[ordinary-work output](ORDINARY_WORK_OUTPUT.md), under RFF-LIB-REQ-003 and
[ADR-0028](adr/0028-host-mediated-work-output.md). A configured producer stages
one value during ordinary or scheduled work. The host explicitly transfers it
to one subscriber, retaining it on full/unavailable outcomes. This tests the
existing public API before adding a work publication context. The
[focused record](verification/WORK_OUTPUT_REVIEW.md) separates actual consumer,
review and hosted evidence from planned verification. Checkpoint
f354ba2ad0061ce7687855cb8f166f0c543edd08 passes exact hosted run 39605633954,
all 20 steps and 168 workspace tests, including all ten new consumer regressions.
Root and independent Codex source/document/diff and consumer review pass.
Revisit service access
when a consumer needs acceptance feedback inside its work callback or ordering
that explicit host mediation cannot express coherently.

The fourth selected increment supplies
[runtime-issued ordinary-work identity](APPLICATION_WORK_IDENTITY.md), under
RFF-LIB-REQ-004 and [ADR-0029](adr/0029-ordinary-work-identity.md). A public-only
diagnostic consumer uses checked mission-owned services and the selected ID to
attribute events before committing its effect. All work owners retain one
context-construction path. The [focused record](verification/WORK_IDENTITY_REVIEW.md)
separates local and independent-package evidence, autonomous review and hosted
results. Checkpoint b3ebba331e73d2d4b46189accfc75e9ef9a6281b passes exact hosted
run 39959273438, all 20 steps and 176 workspace tests including eight diagnostic
consumer regressions. Local identical-source consumer tests and complete
root/independent Codex review pass. No new framework service, queue owner or
maintained example is needed.

The fifth selected increment is [host-owned periodic releases](PERIODIC_WORK.md)
under RFF-LIB-REQ-005 and [ADR-0030](adr/0030-host-owned-periodic-releases.md).
One inline cursor supplies recurring work without rebuilding agendas. It
coalesces late polls, re-arms from observed time and exposes arithmetic
exhaustion after the final valid release. The host explicitly delegates chosen
items to existing work owners. Public-only consumer tests, independent Cargo
verification and actual autonomous/hosted results are recorded in
[the focused review](verification/PERIODIC_WORK_REVIEW.md). The full locked
baseline passes 186 tests and the identical independent consumer passes all ten
new regressions. Root and independent Codex complete source/document/diff review
accepts with no findings. Checkpoint 53ac9cb7a41af36a6f123be884399562db2ee245
passes exact hosted run 40097187490, all 20 steps and the configured host/sample
evidence. No one-shot contract, work owner or workflow changes. The documentation
evidence follow-up receives separate review and exact hosted inspection.

The sixth selected increment is [explicit event filtering](EVENT_FILTERING.md)
under RFF-LIB-REQ-006 and
[ADR-0031](adr/0031-explicit-event-severity-filtering.md). Optional recurring
diagnostics can leave bounded queue capacity available through per-attempt
minimum-severity admission. The original unfiltered queue and failure-event
outcomes retain their meaning. The
[focused review](verification/EVENT_FILTERING_REVIEW.md) records the actual
consumer, independent package and complete Codex review. Exact hosted evidence
passes at db994e776c68fb5432e646afb2ae5344cb2444e5, run 40329281385 and all
20 steps with 193 workspace tests. The evidence-only documentation completion
receives its own review and exact hosted inspection.
Filtering supplies no reserved capacity, priority or guaranteed error delivery.

The seventh selected increment is [bounded host event presentation](EVENT_OUTPUT.md)
under RFF-LIB-REQ-007 and
[ADR-0032](adr/0032-bounded-host-event-presentation.md). A public-only example
owns one writer and retains a fixed line and cursor across partial writes or
errors. One host turn makes at most one sink write; the host chooses retry and
flush policy. This composes the existing queue without a new library sink API.
Final local checks pass 201 workspace/eight focused tests; the identical
independent package passes check/Clippy/eight tests/run and metadata/hash review.
The [focused record](verification/EVENT_OUTPUT_REVIEW.md) separates actual local,
independent-package, Codex review and hosted results. Complete root/independent
Codex review passes. Published implementation a47c5eafd7d822d53684dfa9f777da0d9f4b39b0
passes exact run 40510502171 and all 20 steps with 201 workspace tests; the
documentation completion receives its own review and exact hosted inspection.
Writer acceptance does not establish physical or durable delivery.

The eighth selected increment extends [ordinary-work output](ORDINARY_WORK_OUTPUT.md)
with bounded recurring host turns under RFF-LIB-REQ-008 and
[ADR-0033](adr/0033-backpressure-aware-host-coordination.md). Dispatch waits for
an empty host output slot; transfer preserves the existing sole-subscriber
policy; recurrence stays unpolled while pending output blocks production.
Resuming coalesces overdue work without losing older FIFO values or turning
ordinary backpressure into a callback failure. The
[focused review](verification/HOST_COORDINATION_REVIEW.md) records actual
verification and limitations. Root/independent complete review and identical
consumer verification pass; exact implementation beb1d1294aebac190956b6d9ba7bdc2080c123d3
passes hosted run 40694345405, all 20 steps and 208 workspace tests. Existing
direct-call failure semantics remain. Evidence completion receives its own
review and exact hosted inspection.

## Stage 0 — Foundation and responsibility checkpoint

Status: **Complete (2026-08-05)**

- Record charter, limitations, provenance, v0.1 behavior, and traceability.
- Decide the first execution model and its revisit conditions.
- Defer Cargo structure until the first vertical slice defines a real boundary.

Exit evidence: internally consistent documents, resolving relative links, clean
diff checks, and a local commit on `codex/nightly`.

## Stage 1 — One lifecycle vertical slice

Status: **Complete (2026-08-23)**

- Create the smallest stable-Rust crate structure needed for one runtime and
  independently defined test applications.
- Implement explicit identity and lifecycle states for registration and start.
- Extend through stop/restart only when transition semantics are tested.
- Use no external runtime or framework dependency unless a recorded need arises.

Completed slices: the single unpublished library provides a bounded logical
lifecycle registry with exhaustive LC1 transition evidence, plus a
finite-capacity generic runtime that owns statically composed applications. The
runtime executes start, caller-selected work, stop, and in-place restart
synchronously, preserves distinct concrete operation errors, commits terminal
`Failed` on any returned error, suppresses callbacks for rejected operations,
and leaves peer records unchanged. Tests observe retained application state,
successful subsequent peer work after a returned work error, and two
independently defined applications completing registration, start, work, stop,
restart, and work.

Exit evidence: applicable Cargo checks and complete transition tests for the
implemented slice plus the complete two-application host scenario. RFF-REQ-002
is verified by the exhaustive logical transition matrix and public integration
evidence. No dependency, thread, executor, service context, or automatic
dispatch was added.

### Source-quality checkpoint before Stage 2

Status: **Complete (2026-08-23)**

The first whole-tree source-form audit found no handwritten Rust line over 100
columns, eight comment-only lines over the 80-column review default, and five
cohesive chronological integration tests over the proposed 60-line Clippy
threshold. Tracked stable rustfmt and Clippy configuration now enforce the
100-column format and individual function-size lint. The comments were
reflowed, and the five initial test findings received narrow reasoned
expectations instead of count-driven fragmentation. A follow-up source-order
cleanup split two independently meaningful behaviors and simplified one
identity fixture, retiring two expectations; three cohesive chronological
scenarios remain explicitly justified.

The contributor policy now records progressive source ordering, module and
naming conventions, waiver retirement, manual review boundaries, exact tool
versions, and a warning-free baseline. Official Rust, JPL, NASA, ECSS, JAXA,
and Australian public-source decisions are recorded without claiming agency
applicability or compliance. Other lints, a strict physical-line checker,
complexity tooling, dependency policy, CI, and toolchain pinning remain
separate measured increments.

## Stage 2 — Bounded interaction under controlled time

Status: **Complete (2026-08-30)**

- Add publish/subscribe fan-out with an explicit finite capacity and overflow
  contract.
- Add structured events without creating an unbounded side channel.
- Add injected and simulated time, then caller-driven scheduled work.

Completed messaging slices: the standalone routing core uses inline const-bounded
payloads, immutable unique topic sets, pre-reserved positive-capacity inboxes,
cross-topic FIFO, reject-newest saturation, continued partial fan-out, and
ordered publisher-visible classifications. The owning integration constructs
one fresh inbox per still-registered runtime application, makes only `Running`
endpoints available, returns exact clearing counts after stop or returned
callback error, and reconnects an empty inbox after successful restart from
`Stopped`. Caller-selected dispatch now removes at most one oldest message for
a running application and supplies a publish-only context. Tests prove bounded
self-publication, refreshed lifecycle availability, explicit empty and rejected
dispatch, and non-transactional peer delivery when a callback later fails.
RFF-REQ-003 is verified by the combined evidence.

Completed event slices: machine-inspectable records enter a standalone positive-
capacity FIFO queue with direct reject-newest saturation reporting. An opt-in
direct runtime work operation now constructs one clock-captured application
error event after a cooperative returned work error, preserves the complete
original error and exact event attempt under saturation, and leaves a peer able
to complete later work. Ordinary work, lifecycle rejection, and other callback
paths emit no event.

Completed time and scheduling slices: a general `FrameworkInstant` and injected
`Clock` boundary have one manually advanced implementation. Reads never move
time; checked overflow is typed and non-mutating; and `EventTimestamp` can
capture the injected reading. A finite `WorkSchedule` now preserves configured
order for equal elapsed instants, and one caller request attempts at most one
due or overdue item through the running-only work boundary. Identical manual
scenarios reproduce scheduled outcomes, application work order, lifecycle
states, and clock-captured event timestamps. RFF-REQ-004 is verified. RFF-REQ-005
is verified at the direct cooperative returned-work failure boundary. The same
failed-state, event, original-error, saturation, and peer-progress scenario
verifies RFF-REQ-008 at that narrow boundary.

Exit evidence: exact-boundary, ordering, saturation, and unavailable/clearing
tests for RFF-REQ-003; structured-event and simulated-time integration tests
for RFF-REQ-004 and RFF-REQ-005; and direct cooperative fault-injection evidence
for RFF-REQ-008. No application-authored events, other callback event path,
panic or hang containment, guaranteed event delivery, thread, or executor was
added.

## Stage 3 — Configuration and mission boundaries

Status: **Complete (2026-09-12)**

- Add validated, versioned configuration activation and rollback.
- Add one command-ingest and telemetry-output host adapter pair.
- Integrate and re-demonstrate the already verified direct cooperative
  application-error behavior in the sample mission.

The configuration core validates const-bounded byte snapshots, preserves state
on rejection, assigns never-reused revisions, and restores one consume-once
rollback snapshot. ADR-0018 now integrates that table as optional
constructor-owned runtime state. One immutable ordinary-work context exposes
the active revision and bytes through direct, scheduled, failure-event, and
messaging-owned work. Tests cover construction ownership recovery, absence,
safe-point activation/rejection/rollback visibility, restart retention, no
automatic error rollback, peer progress, event behavior, and inbox cleanup.
Together with the standalone transition and exhaustion tests, this verifies
RFF-REQ-006. No schema, host loading adapter, or wire format has been selected.

ADR-0019 now implements the command-ingest and telemetry-output host adapter
pair in the private `host-echo` example. The codec and two applications share
source with integration tests covering malformed records, explicit dispatch,
publication diagnostics, bounded host output, terminal saturation failure,
lifecycle retention, and replay. The host-owned borrowed mailbox is drained
outside callbacks. RFF-REQ-007 has adapter-boundary evidence; the original
ownership probe remains separate. ADR-0022 now composes and documents the
complete service sample, including the narrow returned-work failure/event
scenario, using that same private mission source.

ADR-0020 adds the prerequisite opt-in failure-event operation through the
messaging owner. It completes ordinary-work lifecycle commitment and exact
selected-inbox clearing before reading the borrowed clock and attempting one
event, retaining the existing nested error types.

ADR-0021 adds messaging-owned one-shot scheduling through ordinary work. Both
owners share the private clock/consumption decision; messaging errors retain
the consumed item, observed instant, original error, and exact selected-inbox
discard count. Later due peers retain their queues and can progress. This
completes the recorded scheduling prerequisite without adding scheduled events.

ADR-0022 completes the combined host scenario: two-application lifecycle,
command/telemetry exchange, finite scheduling under manual time, fresh work
configuration observations through activation/rejection/rollback, and a
cooperative work failure with exact inbox cleanup, event, and peer progress.
Five shared-driver integration tests and the executed binary establish the
sample behavior. CI and recorded host milestone reviews remain in Stage 4.

Exit evidence: hostile-input and rollback tests for RFF-REQ-006,
command/telemetry adapter tests for RFF-REQ-007, and sample-mission
re-demonstration of the narrow RFF-REQ-008 behavior.

## Stage 4 — v0.1 integration and review

Status: **Complete for the experimental serial host milestone (2026-10-09)**

ADR-0023 configures one Windows GitHub Actions job for the existing baseline
and sample. Local command replay and workflow validation are a configuration
checkpoint; the first [hosted run](verification/CI_BASELINE.md) subsequently
passes the baseline and sample at `abb1293790136128d5f27d8c48c1e3d98a355540`.
The user's 2026-09-12 approval now authorizes verified source pushes without
per-push human review under AGENTS.md. Hosted results must be recorded
separately; source publication does not complete v0.1 release review.

- Run the complete sample mission and verification suite in CI.
- Audit all resource bounds, failure paths, dependency licences, public APIs,
  provenance, and unsupported claims.
- Record a v0.1 architecture review before widening scope.

The user's 2026-10-08 [delegation](adr/0024-autonomous-host-review-authority.md)
allows Codex to complete routine host entry-point and architecture acceptance
without asking for human acceptance. The
[completed review](verification/HOST_V0_1_REVIEW.md) now records its exact
revision, Codex reviewers, requirement/resource/failure/API evidence, findings,
and accepted limits. Delegation alone did not complete Stage 4; the actual
review and verification do. Consequential scope changes, tags, releases,
crate publication, and deployment retain their separate authorization gates.

The 2026-09-13 [dependency and scope checkpoint](verification/DEPENDENCY_SCOPE_REVIEW.md)
records an empty external Cargo dependency/feature graph, unchanged approved
licences, separate host/CI tool dependencies, and an autonomous entry-point
scope inventory. Crate notice omissions and stale sample CI wording are
corrected. This completes the bounded dependency/features review and prepares
scope evidence. The 2026-09-14
[messaging construction review](verification/MESSAGING_CONSTRUCTION_REVIEW.md)
adds exact later-inbox reservation-overflow and returned-runtime reuse evidence.
This closes one constructor boundary. The 2026-09-15
[returned-message failure review](verification/MESSAGE_FAILURE_REVIEW.md)
examines immediate peer publication, selected cleanup, complete retained FIFO,
and post-failure callback availability. The 2026-09-16
[schedule construction review](verification/SCHEDULE_CONSTRUCTION_REVIEW.md)
adds first-descent diagnostics and copied-agenda ownership observations.
The 2026-09-20 [event-queue review](verification/EVENT_QUEUE_REVIEW.md) adds
exact capacity-overflow rejection and repeated saturation/reuse observations
at logical capacities one and three without changing the queue policy.
The 2026-09-21
[lifecycle construction review](verification/LIFECYCLE_CONSTRUCTION_REVIEW.md)
adds exact reservation-overflow diagnostics through both the standalone
registry and unconfigured owned runtime constructors. Existing zero-capacity,
logical saturation, returned-application ownership, and configured-runtime
table-lineage evidence remains unchanged. The 2026-09-22
[application identity scope review](verification/APPLICATION_ID_SCOPE_REVIEW.md)
executes ADR-0003's caller-scoped key consequence through both owners:
equal-position foreign keys select local records because issuer provenance is
not encoded. The 2026-09-23
[detached-message identity review](verification/MESSAGE_IDENTITY_SCOPE_REVIEW.md)
executes the corresponding ADR-0010 service boundary: positional topology
validation accepts a same-position key from another issuer, and equal keys
address the same configured inbox. The 2026-09-24
[scheduled-work identity review](verification/SCHEDULE_IDENTITY_SCOPE_REVIEW.md)
executes the ADR-0015/0021 consequence through both scheduling owners: a due
foreign same-position key selects the receiving owner's local application,
while the foreign owner remains unchanged. The 2026-09-25
[clock-origin scope review](verification/CLOCK_IDENTITY_SCOPE_REVIEW.md)
executes the companion ADR-0014/0015/0021 limitation: both scheduling owners
accept an instant from one manual clock and release it using an unrelated
clock's equal elapsed value because no provenance is encoded. The 2026-09-26
[configured attachment review](verification/CONFIGURATION_ATTACHMENT_REVIEW.md)
executes the previously open composition boundary: a failed inbox reservation
returns a configured runtime with active revision, rollback history, revision
high-water, and application ownership intact. The 2026-09-27
[failure-event identity review](verification/FAILURE_EVENT_IDENTITY_SCOPE_REVIEW.md)
executes the ADR-0016/0020 attribution limitation through both event-producing
owners: a foreign same-position key fails the receiving local application and
is copied into its event while the foreign owner remains unchanged. The
2026-09-28
[scheduled-failure diagnostics review](verification/SCHEDULE_FAILURE_DIAGNOSTICS_REVIEW.md)
executes the ADR-0015 direct standard-error chains for lifecycle rejection and
a cooperative returned application error while preserving final item
consumption and later peer progress. The 2026-09-29
[messaging-construction diagnostics review](verification/MESSAGING_CONSTRUCTION_DIAGNOSTICS_REVIEW.md)
executes the existing attachment wrapper's standard source chain through the
exact message-bus capacity-overflow cause while retaining the corrected
attachment recovery path. The 2026-09-30
[configured-runtime construction diagnostics review](verification/CONFIGURATION_CONSTRUCTION_DIAGNOSTICS_REVIEW.md)
executes the ADR-0018 ownership wrapper's standard source chain for zero
capacity and deterministic record-capacity overflow while retaining the full
active, rollback, and revision-allocation lineage. The 2026-10-01
[configuration-operation diagnostics review](verification/CONFIGURATION_OPERATION_DIAGNOSTICS_REVIEW.md)
executes selected runtime-wrapper source shapes for unconfigured
operations, semantic validation rejection, and exhausted consume-once rollback
while retaining the same lineage behavior. The 2026-10-03
[returned-stop failure review](verification/STOP_FAILURE_REVIEW.md)
adds a full selected-inbox stop failure followed by exact retained peer FIFO
dispatch, later publication, and terminal callback suppression. It retains
the existing cooperative stop policy. The 2026-10-04
[copied message-topology review](verification/MESSAGE_TOPOLOGY_OWNERSHIP_REVIEW.md)
executes original capacity, routing, and standalone FIFO after caller
configuration/topic mutation and destruction, plus runtime availability,
saturation, stop clearing, and restart reconnection under the copied topology.
The 2026-10-05
[inline payload review](verification/MESSAGE_PAYLOAD_OWNERSHIP_REVIEW.md)
executes constructor-owned bytes after source-vector reuse/destruction and
standalone per-destination copies after publisher binding replacement, scope
exit, and independent consumption. It retains the existing ADR-0010 contract.
The 2026-10-06
[event-record ownership review](verification/EVENT_RECORD_OWNERSHIP_REVIEW.md)
adds explicit producer binding replacement and caller-retained full metadata
after slot reuse and destruction of a nonempty queue. Earlier scheduled replay
already covers loop-local producer scope exit and an emptied queue's
destruction; the new standalone observations retain ADR-0013's contract.
The 2026-10-07
[configuration-view refresh review](verification/CONFIGURATION_VIEW_REFRESH_REVIEW.md)
extends the existing ordinary-work prefix regression through exact-capacity,
shorter, empty, and rolled-back content, then checks the complete copied log
after runtime destruction. Earlier tests cover standalone length changes,
fixed-length runtime transitions, and retained host scalar observations;
borrowing probes already reject callback-byte escape. Focused and full locked
checks and source/document/diff review pass. Checkpoint `16fb457` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/37468611582)
for the exact checkout, 141 workspace tests, and configured host/sample evidence.
The 2026-10-08
[dispatch availability review](verification/DISPATCH_AVAILABILITY_REFRESH_REVIEW.md)
extends the existing callback-publication regression through peer restart
after an intervening stopped-peer dispatch. It checks delivered/unavailable/
delivered outcomes and exact new-only reply consumption without changing the
per-dispatch lifecycle snapshot contract. Focused/full locked checks and
source/document/diff review pass. Checkpoint `4470987` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/37626284281)
for the exact checkout, 141 workspace tests, and configured host/sample evidence.
The 2026-10-09 [host milestone review](verification/HOST_V0_1_REVIEW.md)
consolidates the existing lifecycle/service resource, failure, ownership,
diagnostic, dependency, and public-API evidence. Fresh locked checks pass
141 workspace tests, focused host targets and the executable; the reviewed
input has exact hosted CI. Codex accepts RFF-REQ-001 and the routine entry-point
and architecture gates with explicit limits. Stage 4 is complete for this host
target; the package remains unpublished and APIs remain provisional.

After v0.1, select hardening, new capabilities, public-API simplification,
integration guidance and measured experiments by their contribution to practical
consumer use. Property/fault tests and fuzzing should close identified risks;
feature growth should satisfy recorded needs. ADR-0025 supersedes any reading of
the original hardening preference as an indefinite restriction on useful growth.

The 2026-10-10 [finite message-sequence checkpoint](verification/MESSAGE_SEQUENCE_REVIEW.md)
adds independent accepted-history/cursor evidence for standalone publication
and dequeue. It explores every sequence of up to six operations over one fixed
three-inbox topology: 55,987 traces and 324,726 generated operations, plus final
drains. The finite-domain result supplements RFF-REQ-003 without changing its
contract, lifecycle integration, runtime behavior, or APIs.

The 2026-10-11 [runtime lifecycle sequence checkpoint](verification/RUNTIME_MESSAGE_SEQUENCE_REVIEW.md)
adds the separate reduced model: two initially running successful applications,
capacities [1,2], one shared topic and publication/stop/restart sequences of
length zero through six. It checks 19,531 traces and 112,305 generated operations
against independent lifecycle states, accepted histories and discard watermarks.
Passive final dispatch observes retained FIFO records separately from generated
operations. This supplements RFF-REQ-002/003; it changes no production behavior.

The 2026-10-12 [ordinary-work failure sequence checkpoint](verification/RUNTIME_WORK_FAILURE_SEQUENCE_REVIEW.md)
adds the separately frozen fault domain: both fault roles, two initially Running
applications, capacities [1,2], one topic, and publication/work/selected-stop/
selected-restart histories through length six. It checks 39,062 traces and
224,610 generated operations, plus final healthy work and passive FIFO observers.
Terminal availability, exact selected clearing, concrete errors, rejected callback
suppression and retained peer progress supplement RFF-REQ-002/003 and the
peer-operability aspect of RFF-REQ-008. Existing event evidence remains separate.

The 2026-10-13 [message-callback failure checkpoint](verification/RUNTIME_MESSAGE_FAILURE_SEQUENCE_REVIEW.md)
freezes a separate reduced model: two initially Running applications, capacities
[1,2], one shared topic, both fault roles and publication/selected-dispatch/peer-
dispatch through length six. The fixed fault callback publishes one tagged reply
before returning its error. The independent history/cursor oracle checks
2,186 traces and 12,030 generated operations, with passive final peer drains.
Focused/full locked checks pass one/145 tests. Exact queued discard counts
exclude in-flight input; peer replies, callback reports and terminal suppression
match the reference. Production and requirement meanings are unchanged.

The 2026-10-14 [schedule sequence checkpoint](verification/MESSAGING_SCHEDULE_SEQUENCE_REVIEW.md)
freezes a separate messaging-owned model: two initially Running applications,
capacities [1,2], both fault positions, agenda [(0,1s),(1,1s),(0,2s),(1,2s)] and
Publish/Advance1s/Attempt sequences through length eight. The 19,682 traces and
147,624 generated operations join timing, final item consumption and returned
work failure with publication saturation and retained peer queues. Supplemental
healthy work and passive FIFO drains remain distinct from generated operations.
Focused/full locked local checks pass one/146 workspace tests. Independent
source/oracle review accepts the model; selected compiling fault copies fail
behavioral assertions. Production and requirement meanings are unchanged.

The 2026-10-15 [configuration sequence checkpoint](verification/CONFIGURATION_SEQUENCE_REVIEW.md)
addresses the identified standalone history-composition gap. One table with
bound two and initial [1] explores ReplaceA=[1], ReplaceB=[2,3], Reject=[0],
Oversize=[0,0,0] and Rollback through length six. An independent append-only
acceptance/predecessor and movement history predicts original revisions,
active bytes, exact errors, history eviction and consume-once restoration.
Supplemental rollback/replacement/rollback probes expose retained history and
revision allocation after trailing rejected operations. Runtime composition
and revision exhaustion remain separate existing evidence.
Focused/full locked checks pass one/147 workspace tests; independent source/
oracle/document/diff review accepts the frozen scope. Six selected compiling
fault copies fail behavioral assertions. Published checkpoint
`56a68a0c7c860dee02ac42e441f9857421aad164` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38569938802)
at its exact checkout, including all 20 steps and configured host/sample checks.
Production and requirement meanings are unchanged.

The 2026-10-16 [runtime configuration sequence checkpoint](verification/RUNTIME_CONFIGURATION_SEQUENCE_REVIEW.md)
addresses the integration gap with a separate direct-runtime model. It composes
accepted/rejected replacement and rollback with selected/peer work and selected
stop/restart through length five for both selected application indices. The
selected application fails on its second work callback, allowing the generated
work/stop/change/restart/work path to observe new configuration and retained
application state at failure. The frozen 74,898 traces/363,792 generated operations
and separate 524,286 terminal probes preserve the distinction between direct
runtime, standalone table and alternate service-owner evidence. Production and
requirement meanings remain unchanged. Focused/full locked checks pass one/148
workspace tests; independent source/oracle review and six selected compiling
fault trials accept their defined expectations. The focused review records limits.
Published checkpoint `283b07c280746dd6ac7c26b60bdaf0ab14e5bad3` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38739984030)
for its exact logged checkout, all 20 steps and configured host/sample checks.
The next selected checkpoint assesses standalone event history composition.

The 2026-10-17 [event sequence checkpoint](verification/EVENT_QUEUE_SEQUENCE_REVIEW.md)
supplements the existing capacity, FIFO, saturation/retry, reuse and ownership
scenarios with every mixed Emit(A)/Emit(B)/Dequeue history through length eight
at capacities one, two and three. An independent accepted-record ledger and
consumed ordinal predicts 29,523 traces and 221,436 generated operations;
terminal FIFO drains remain separate observations. Repeated equal records and
opposing timestamp order exercise acceptance order without deduplication or
priority. Focused/full locked checks pass one/149 workspace tests; independent
oracle/source review accepts the frozen domain. Production and requirement
meanings remain unchanged. Whole-tree/rendered-document/complete-diff review and
six compiling fault trials pass their defined expectations. Publication and
exact-revision hosted evidence are recorded in the focused checkpoint.
Published checkpoint `7137e924819b8cc35f0c4f3464f80c3d8df1b149` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38905783350)
at its exact logged checkout, all 20 steps and configured host/sample checks.
The 1.99.1 hosted toolchain and updated image receive the required configuration/
whole-tree policy re-audit. The following checkpoint assesses mixed direct-runtime
returned-work failure-event histories beyond existing saturation scenarios.

The 2026-10-18 [runtime event history checkpoint](verification/RUNTIME_EVENT_SEQUENCE_REVIEW.md)
selects direct Runtime composition: two distinct first-work failures and a healthy
peer, shared event capacities one/two with an older diagnostic, and generated
WorkA/WorkB/PeerWork/Advance1s/Dequeue/RetryA/RetryB histories through length five.
Independent symbolic acceptance, failure, invocation and time histories predict
39,216 traces/189,546 generated operations. Separate terminal peer work and FIFO
drains remain supplemental observations. Source/oracle review, full locked local
checks (150 workspace tests), whole-tree/rendered-document review and six selected
compiling fault trials accept their defined expectations. Complete source/document/
diff review accepts the checkpoint. Published revision
`9fc7e0240b36f7eca76f81c5b48030ff8904a338` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39035017652)
at its exact logged checkout, all 20 steps and configured host/sample checks.
Production and requirement meanings remain unchanged. Next, assess messaging-owned
event histories only if they add
meaningful evidence beyond this model and existing cleanup/event scenarios.

The 2026-10-19 [messaging event history checkpoint](verification/MESSAGING_EVENT_SEQUENCE_REVIEW.md)
addresses that gap with two initially Running applications, inbox capacities
[1,2], both fault roles and event capacities one/two. Seven actions through
length five join publication, selected failure, peer work/dispatch, advancing
time, event dequeue and explicit rejected-event retry. Independent message and
event acceptance histories predict 78,432 traces/379,092 generated operations;
terminal peer work and FIFO drains remain separate observations. This checks
owner cleanup and peer retention amid event saturation, without changing
production behavior or requirement meanings. Focused/full locked checks pass
one/151 workspace tests; independent oracle/source review accepts the domain.
Six selected ownership faults compile then fail behavioral assertions. Whole-tree,
rendered-document and complete-diff review pass with root and independent Codex
records_review acceptance. Published checkpoint
`27194287b8670b75efac05f3a3f0a7de38a312d5` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39130580285)
at its exact logged checkout, all 20 steps and configured host/sample evidence.

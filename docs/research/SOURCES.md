# Research sources and provenance

## SRC-RFF-PENDING-REPLIES

- Rust Flight Framework, `982d756de8301c3d80b8445c3de97dc22eebca1d`,
  inspected 2026-12-22. The [producer](../../examples/command_session.rs)
  retains acceptance flags and the operation ID. [Callback publication](../../src/application_messaging.rs)
  requires Running. Only Stopped can [restart](../../src/lifecycle.rs).
  Retain the [correlated cancellation decision](../adr/0037-correlated-operation-cancellation.md)
  in the [session](../adr/0039-runnable-command-session.md). Automatic
  abandonment on Unavailable would discard a restartable operation.
  These are local contracts. No upstream behavior is assumed.

## SRC-RFF-FANOUT-FAILURE

- Rust Flight Framework, `7955b66c740e14ae0166f9a947487cbfcfa7f008`,
  inspected 2026-12-21. The [consumer](../../tests/work_fanout.rs)
  gates producer work until both subscribers accept. The
  [messaging owner](../../src/messaging_runtime.rs) reports Unavailable
  for stopped and failed subscribers. Only the former can restart under
  the [lifecycle transitions](../../src/lifecycle.rs). The
  [ADR-0061 amendment](../adr/0061-work-output-fanout.md) uses that
  distinction in an optional host turn and preserves enqueue history.
  This decision relies entirely on local contracts.

## SRC-RFF-INBOX-FULLNESS

- Rust Flight Framework at `0c520d4f90f35f4eabc823ced604441de0109d86`,
  inspected 2026-12-20. The [recorder relay](../../tests/inbox_inspection.rs)
  and [command driver](../../examples/composition.rs) compare pending
  deliveries and logical capacity. The [bus](../../src/messaging.rs)
  checks availability before that same limit. [ADR-0068](../adr/0068-inbox-fullness.md)
  shares just the limit check. The [runtime](../../src/messaging_runtime.rs)
  retains its lifecycle, dispatch and selected cleanup rules.
- The Rust Project, standard library [VecDeque::len](https://doc.rust-lang.org/std/collections/struct.VecDeque.html#method.len)
  and [VecDeque::try_reserve_exact](https://doc.rust-lang.org/std/collections/struct.VecDeque.html#method.try_reserve_exact),
  accessed 2026-12-20. Use the stored element count. Reservation can
  provide more storage than requested, so allocator capacity cannot
  define a mission's slot limit. No external implementation was copied.

## SRC-RFF-COMPOSITION-ADMISSION

- Rust Flight Framework at `98001adfe6929fb1fa915a738d83698706c71ff8`,
  inspected 2026-12-20. The [composition](../../examples/composition.rs)
  publishes before dispatch. The [messaging owner](../../src/messaging_runtime.rs)
  exposes pending count and logical capacity separately. The
  [bus](../../src/messaging.rs) keeps older entries on rejection.
  [ADR-0067](../adr/0067-composition-admission.md) checks both counts
  before requesting a value. The [command session](../../examples/command_session.rs)
  needs a saved request for separate read and admission turns. Keep that
  design local to its framed input.
- The Rust Project, standard library 1.100.1, accessed 2026-12-20.
  [ArgsOs](https://doc.rust-lang.org/std/env/struct.ArgsOs.html) supports
  [exact remaining length](https://doc.rust-lang.org/std/iter/trait.ExactSizeIterator.html).
  Use [checked multiplication](https://doc.rust-lang.org/std/primitive.usize.html#method.checked_mul)
  for the finite turn budget. Use [lazy mapping](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.map)
  to defer parsing and [OsStr::to_str](https://doc.rust-lang.org/std/ffi/struct.OsStr.html#method.to_str)
  to reject invalid text without lossy conversion. These contracts govern
  iterator consumption. They do not establish lazy process argument storage.
  No upstream source code was copied.

## SRC-RFF-COMPOSITION-BURST

- Rust Flight Framework, [two-application example](../../examples/composition.rs),
  [dispatch owner](../../src/messaging_runtime.rs), [callback publication](../../src/application_messaging.rs)
  and [routing](../../src/messaging.rs). Inspected at
  `9373cee203b7222ef7827039116a54c1b382dd6f` on 2026-12-19.
- The two direct saturation tests reproduce terminal errors. Dispatch
  consumes the selected head before calling the application. Broadcast
  reserves report storage, then tests each subscriber's availability and
  capacity. Here the only output subscriber has one slot. Sink dispatch
  removes that input before the callback writes the separate host slot.
- [ADR-0066](../adr/0066-composition-burst.md) uses these contracts to
  select at most one callback or a host drain. It retains the original
  report checks and avoids a second queue. The question concerns local
  mission policy and uses no external design or code.
- The Rust Project, [Write](https://doc.rust-lang.org/std/io/trait.Write.html)
  and [format_args!](https://doc.rust-lang.org/std/macro.format_args.html),
  online standard library accessed 2026-12-19. Use the borrowed turn label
  within its local scope. Formatted output can make several writes and
  return an error after accepting a prefix. Use a short mutable slice to
  test `WriteZero`. Do not treat the turn count as a bound on I/O calls or
  retry a partly written row.

## SRC-RFF-RELAY — Deferring a single forward

- Sources from Rust Flight Framework, revision
  `1588c9ffd2f009c6f84b5138f6a0f143b9378204`, inspected 2026-12-18.
  [Consumer and relay callback](../../tests/inbox_inspection.rs),
  [lifecycle and dispatch order](../../src/messaging_runtime.rs),
  [callback publication](../../src/application_messaging.rs) and
  [endpoint enqueue](../../src/messaging.rs).
- Question — can a serial host avoid consuming a relay input on destination
  saturation or unavailability? A probe against this revision reproduced
  both terminal rejections. Dispatch refreshes lifecycle state and removes
  the input before the callback. The fixed peer's logical capacity and
  pending count are observable separately from its output slots.
- Decision — [ADR-0065](../adr/0065-relay-backpressure.md) uses these local
  contracts to check the distinct recorder before a single forward. Keep
  the callback's actual publication checks. A retry buffer or framework
  reservation adds ownership this consumer does not need. This policy
  uses existing public interfaces and no external design or source code.

## SRC-RFF-INBOX-FRONT — Borrowing the oldest queued delivery

- Titles and organisations — Rust Flight Framework, lifecycle-owned
  [inboxes](../adr/0011-runtime-owned-message-availability.md),
  [dispatch](../adr/0012-application-message-dispatch.md) and
  [retained output gates](../../tests/configuration_result_output.rs).
  The Rust Project, [VecDeque::front](https://doc.rust-lang.org/std/collections/struct.VecDeque.html#method.front)
  and [References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html).
- Versions — local input f7bf4a6a167204b40927e054f73ec4aa7e741b0f.
  Standard library 1.100.1 (20ddd0171) and online Rust book accessed
  2026-12-17. Local compiler 1.98.0.
- Question — can the host check a payload-selected output gate without
  consuming an input or duplicating the queue? Dispatch removes the oldest
  message before invoking application code. The deque already supports
  borrowing that element and distinguishes an empty queue. A later use
  of the shared reference conflicts with intervening exclusive owner access.
- Decision — [ADR-0064](../adr/0064-shared-inbox-head.md) adopts a shared
  reference with the existing typed endpoint lookup. The host checks one
  head before ordinary dispatch. Leave indexing, reservations and callback
  access out of scope. These are local API decisions informed by Rust
  semantics. No external implementation or upstream flight behavior is reused.

## SRC-RFF-CONFIGURATION-RESULT-OUTPUT — Retained output progress

- Titles: Configuration-command handoff; event-output presenter; Rust standard
  library Write and Cursor documentation
- Organisations: Rust Flight Framework; The Rust Project
- Sources: [command consumer](../../examples/configuration_commands.rs),
  [event presenter](../../examples/event_output.rs),
  [ADR-0063](../adr/0063-retained-configuration-result-output.md),
  <https://doc.rust-lang.org/std/io/trait.Write.html#tymethod.write> and
  <https://doc.rust-lang.org/std/io/struct.Cursor.html>
- Version: repository input 94076b7175f5a6800bdd54d46a58ec6192ca4a3a;
  official stable documentation displays Rust 1.100.1 (20ddd0171, 2026-11-25),
  accessed 2026-12-16. Local execution uses Rust 1.98.0.
- Informed: successful writes may accept a short prefix; the returned count
  must not exceed the supplied slice. An error accepts none of that call.
  write_all loops and retries Interrupted internally; flush is separate.
  Cursor over a fixed array provides bounded rendering storage.
- Local treatment: compose existing public APIs in one separate consumer,
  preserving the original file driver's terminal output policy. Retain the
  exact typed result and accepted-byte cursor with the owned writer. Use one
  write call per explicit turn, detect zero/impossible counts before advancing,
  and retain every error without automatic retry. Compare whole-line replay,
  borrowed writers, changing the original driver and a framework output service
  in ADR-0063. This is local host policy, not an upstream cFS behavior. No
  external source code is reused, dependency added or durability inferred.

## SRC-RFF-CONFIGURATION-COMMAND-FILE — Actual staged configuration input

- Titles: Command-driven configuration handoff; bounded configuration input;
  Rust standard-library Read and Write documentation
- Organisations: Rust Flight Framework; The Rust Project
- Sources: [command consumer](../../examples/configuration_commands.rs),
  [direct input consumer](../../examples/configuration_input.rs),
  [ADR-0051](../adr/0051-command-driven-configuration-handoff.md),
  <https://doc.rust-lang.org/std/io/trait.Read.html> and
  <https://doc.rust-lang.org/std/io/trait.Write.html#tymethod.flush>
- Version: repository input dbbdee0d269d78a1dd4f45c623544c397e83dd55;
  official documentation displays Rust 1.100.1, accessed 2026-12-14.
  Local execution uses Rust 1.98.0 and remains separate evidence.
- Informed: existing command ownership/result gates already express activation;
  the direct input loader bypasses that path. Reads can be short; a zero read
  with a nonempty buffer observes EOF, but a file can later grow. Safe readers
  may misreport counts. Flush has a separate error boundary.
- Local treatment: adopt four inline bytes for exactly one three-byte command,
  count checks before indexing and observed EOF before admission. Preserve I/O
  sources and propagate all errors, including Interrupted, without automatic
  reader retry. This bounded local policy adapts the standard library's usual
  Interrupted retry advice. Compare direct activation, exact-prefix reads,
  unbounded whole-file loading and a generic service; select the local reader
  and explicit driver under ADR-0062. No external source code is reused and
  no dependency is added. File observations and output flush prove no snapshot,
  authentication, durable activation or physical delivery.

## SRC-RFF-WORK-FANOUT — Joining work output and selected acceptance

- Titles: ordinary-work output; application-owned output; selective publication;
  runtime work/configuration and targeted message publication contracts
- Organisation: Rust Flight Framework, Daniel Smith; Codex implementation
- Sources: [work output](../../examples/work_output.rs),
  [owned output](../../examples/owned_output.rs),
  [selected consumer](../../tests/selective_publication.rs),
  [messaging owner](../../src/messaging_runtime.rs),
  [ADR-0033](../adr/0033-backpressure-aware-host-coordination.md) and
  [ADR-0044](../adr/0044-application-owned-output-handoff.md)
- Version: input a51af6d801d9fd480abe9b6410169232e6d800a4, inspected
  2026-12-13. Current repository contracts govern this local integration.
- Informed: the work-output bridge fixes one subscriber; partial fan-out replay
  can duplicate an accepted copy. Shared application methods can transfer an
  owned record; targeted publication distinguishes full/unavailable from typed
  topology errors. Selected stop can clear accepted queued copies.
- Local treatment: compose those responsibilities independently in the public
  consumer under RFF-LIB-REQ-034 / ADR-0061. Compare broadcast replay, a framework
  fan-out service and a separate fixed consumer. Select the last with two flags
  and production/output gates. No new uncertain Rust/tool fact or upstream cFS
  behavior is imported, no external source code is reused and no dependency is
  added. File-driven configuration remains an independent input candidate.

## SRC-RFF-SELECTIVE-GUIDANCE — Existing callback retry capability

- Titles: Selective publication and callback reply guides; ADR-0034/0035;
  ApplicationMessageContext and MessagingRuntime source; both public consumers
- Organisation: Rust Flight Framework, Daniel Smith; Codex implementation
- Sources: [host guide](../SELECTIVE_PUBLICATION.md),
  [callback guide](../CALLBACK_PUBLICATION.md),
  [original host decision](../adr/0034-subscription-respecting-selective-publication.md),
  [callback decision](../adr/0035-callback-owned-selective-publication.md),
  [callback context](../../src/application_messaging.rs),
  [runtime owner](../../src/messaging_runtime.rs),
  [host consumer](../../tests/selective_publication.rs) and
  [callback consumer](../../tests/callback_publication.rs)
- Version: input f02e785d2059fb128fae2d713e116384021e7de2, inspected
  2026-12-12. These local recorded and exercised contracts govern the correction.
- Informed: the current host guide incorrectly denies an existing callback
  method. Host attempts inspect current lifecycle; callback attempts use the
  immutable snapshot refreshed before dispatch. Both retain selected routing
  and enqueue-only acceptance semantics.
- Local treatment: correct the current guide and link the maintained callback
  recipe. Reject a duplicate example/API and preserve historical ADR context.
  No external research uncertainty or reused source code is introduced.

## SRC-RFF-FINITE-DISPOSAL — Pending agenda abandonment

- Titles: Finite schedule inspection; finite work release; periodic peer failure
  policy; selected ordinary-work failure containment
- Organisation: Rust Flight Framework, Daniel Smith; Codex implementation
- Sources: [ADR-0056](../adr/0056-finite-schedule-inspection.md),
  [ADR-0057](../adr/0057-finite-work-release.md),
  [finite agenda](../../src/scheduling.rs),
  [periodic peer](../../examples/periodic_peer.rs),
  [finite release consumer](../../tests/schedule_release.rs) and
  [runtime owners](../../src/messaging_runtime.rs)
- Version: input 56e6e7e4b582751fca02d2850e5575b7cde41ef1, inspected
  2026-12-11 Australia/Sydney. Repository contracts govern this extension;
  no new external language, dependency or upstream assumption is needed.
- Informed: periodic hosts can drop a failed application's separate cursor.
  A shared finite agenda permits observing a future head but consumes it only
  when due. Dropping that agenda also abandons healthy peers. Due-time filtering
  remains viable, but retains cancelled entries until their scheduled times.
- Local treatment: adopt explicit one-head disposal under RFF-LIB-REQ-033 /
  ADR-0060, using the existing cursor. Compare due-time filtering, rebuilding,
  bulk/indexed cancellation and mutable agenda access. Preserve later order and
  due times; do not claim faster peer execution, storage reclamation or retraction
  of released work. No external source code is reused.

## SRC-CARGO-RUST-SUPPORT — Declared compiler support and verification

- Titles: The Cargo Book, Rust Version and Continuous Integration; The rustup
  book, Overrides; GitHub Actions, Using jobs in a workflow
- Organisations: The Rust Project; GitHub
- Sources: <https://doc.rust-lang.org/cargo/reference/rust-version.html>,
  <https://doc.rust-lang.org/cargo/guide/continuous-integration.html>,
  <https://rust-lang.github.io/rustup/overrides.html> and
  <https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-jobs>
- Version/access: living official documentation, accessed 2026-12-10 Australia/
  Sydney; package input d6999d1a0891664c5bf844a55b276513befd7e88.
- Informed: rust-version communicates a supported compiler and Cargo diagnostics;
  it is not a proof of compilation. Support needs automated verification across
  package targets. Toolchain shorthand/environment selects actual rustup tools;
  independent jobs can verify the same checkout with different commands.
- Local treatment: adopt a conservative 1.98 supported floor under ADR-0059 and
  RFF-LIB-REQ-032, not the oldest possible compiler or an API freeze. Add a
  separate floor check/test/rustdoc job, retaining stable formatting/Clippy and
  the existing host baseline/name. Reject an automatic moving floor and a
  two-formatter policy. No upstream code, extra action or dependency is reused.

## SRC-RFF-COMMAND-FILE — Actual host command input

- Titles: Existing command reader/session and output contracts; Rust standard
  library File, Read, Write and args_os documentation
- Organisations: Rust Flight Framework; The Rust Project
- Sources: [command consumer](../../examples/command_session.rs),
  [ADR-0039](../adr/0039-runnable-command-session.md),
  <https://doc.rust-lang.org/std/fs/struct.File.html>,
  <https://doc.rust-lang.org/std/io/trait.Read.html>,
  <https://doc.rust-lang.org/std/io/trait.Write.html> and
  <https://doc.rust-lang.org/std/env/fn.args_os.html>
- Version: repository input a6c955f3685d69f074c19619137717efa62ff205;
  official web documentation displays Rust 1.100.1, accessed 2026-12-09.
  Local verification uses 1.98.0; these are distinct executions/sources.
- Informed: file opening is read-only; reads can be short, return zero or fail;
  writes can accept a prefix, and explicit flush has its own error boundary.
  Default write_fmt uses write_all, whose internal Interrupted retry differs
  from the reader and bounded presenter's direct calls.
  OS-string arguments avoid requiring Unicode path conversion. File drop is
  not independent cleanup/durability evidence.
- Local treatment: adopt existing bounded reader/presenter primitives in an
  optional serial file driver under ADR-0058 / RFF-LIB-REQ-014 revision 8.
  Select immediate error return rather than retries, resynchronization or new
  transport APIs. Keep original errors and earlier observable effects. No code
  is reused; finite IDs and reader-call limits are local consumer policies.

## SRC-RFF-COMMAND-OUTCOMES — Command decisions and callback failure

- Sources: [message callback contract](../../src/application_messaging.rs),
  [dispatch ownership](../../src/messaging_runtime.rs),
  [strict quickstart](../../examples/quickstart.rs),
  [configuration-aware decisions](../../tests/message_configuration.rs),
  [bounded command results](../../examples/command_session.rs) and
  [configuration activation results](../../examples/configuration_commands.rs).
- Version: repository input cf7ee373b67484319238ec1908da1c9623d04e4a,
  inspected 2026-12-08 Australia/Sydney. These are current project contracts and
  consumer policies, not external standards or independent adoption evidence.
- Question: how does a consumer distinguish expected command rejection,
  successful dispatch, inbox acceptance, terminal failure and retained feedback?
- Local treatment: consolidate existing behavior in the command outcome guide
  under RFF-LIB-REQ-001 / ADR-0025 and clarify public callback/outcome rustdoc.
  Select source-linked existing consumers over another duplicate consumer or a
  new recoverable-error API. No implementation or requirement semantics change.
- Language source: [The Rust Programming Language, Recoverable Errors with Result](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#propagating-errors),
  official Rust project living documentation, accessed 2026-12-08. Adopt its
  description of error propagation with `?`; the framework's terminal callback
  policy is repository-defined. The book title does not establish that an RFF
  application remains running after returning an error. No source code reused.

## SRC-RFF-RESOURCE-GUIDE — Consumer storage and setup ownership

- Titles: Existing runtime, messaging, event, configuration and schedule contracts;
  Rust standard-library Vec and VecDeque reservation documentation
- Organisations: Rust Flight Framework, Daniel Smith; The Rust Project
- Sources: [resource guide](../RESOURCE_BOUNDS.md),
  [runtime](../../src/runtime.rs), [messaging](../../src/messaging.rs),
  [messaging owner](../../src/messaging_runtime.rs),
  [configuration](../../src/configuration.rs), [events](../../src/events.rs),
  [finite schedule](../../src/scheduling.rs),
  [periodic cursor](../../src/scheduling/periodic.rs),
  [Vec::try_reserve_exact](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.try_reserve_exact)
  and [VecDeque::try_reserve_exact](https://doc.rust-lang.org/std/collections/struct.VecDeque.html#method.try_reserve_exact)
- Version: repository input fc3465c1f72e0c8edea5ebe461ca20f350d0784e,
  inspected 2026-12-07. Live Rust documentation identifies 1.100.1
  (20ddd0171 2026-11-25); local executable evidence remains on 1.98.0.
  Versioned 1.98.0 web pages were unavailable through the research tool;
  existing dated reservation entries below remain historical evidence.
- Informed: configured record limits differ from allocator capacity; reservation
  can report overflow or allocator failure. Framework ownership and retention
  differ among inline values, setup-reserved queues and per-call reports.
- Local treatment: adopt a source-linked consumer reference under existing
  RFF-LIB-REQ-001 / ADR-0025. Compare expanding the quickstart, a dedicated guide
  and new allocation-control APIs; select the guide without changing behavior.
  Reject whole-process budgets and allocation-free operation claims from queue
  bounds. No new architecture, external source code or test machinery is adopted.

## SRC-RFF-FINITE-RELEASE — Existing schedule and work-reporting contracts

- Titles: Finite scheduled work; messaging-owned scheduled work; host-owned
  periodic releases; returned-work failure events; finite schedule inspection
- Organisation: Rust Flight Framework, Daniel Smith; Codex implementation
- Sources: [ADR-0015](../adr/0015-caller-driven-scheduled-work.md),
  [ADR-0021](../adr/0021-messaging-owned-scheduled-work.md),
  [ADR-0030](../adr/0030-host-owned-periodic-releases.md),
  [ADR-0056](../adr/0056-finite-schedule-inspection.md),
  [finite schedule](../../src/scheduling.rs),
  [periodic cursor](../../src/scheduling/periodic.rs) and
  [work-event operations](../../src/runtime_events.rs)
- Version: input `c828be19b446c2add1b5193690d7dcded354a09c`, inspected
  2026-12-06. These repository contracts govern the local extension; no new
  external language, upstream or tooling assumption is needed.
- Informed: both finite execution methods select ordinary work internally.
  Hosts can already build events from scheduled errors, but selecting the
  existing work_with_failure_event operation requires an independent release
  decision. PeriodicWork supplies that separation for recurring work. Reporting
  timestamps occur after owner commitment and cleanup, separately from release.
- Local treatment: adopt one-item finite polling under ADR-0057 and share its
  decision with existing execution. Preserve exact owner errors and cleanup.
  Compare host-built events, dedicated scheduled-event wrappers, a public
  executor callback and mirrored agenda accounting. No external code is reused.

## SRC-RFF-FINITE-INSPECTION — Existing scheduling and host output contracts

- Titles: Finite caller-driven scheduled work; messaging-owned scheduled work;
  host-owned periodic releases; backpressure-aware host coordination
- Organisation: Rust Flight Framework, Daniel Smith; Codex implementation
- Sources: [ADR-0015](../adr/0015-caller-driven-scheduled-work.md),
  [ADR-0021](../adr/0021-messaging-owned-scheduled-work.md),
  [ADR-0030](../adr/0030-host-owned-periodic-releases.md),
  [ADR-0033](../adr/0033-backpressure-aware-host-coordination.md),
  [finite schedule](../../src/scheduling.rs),
  [periodic cursor](../../src/scheduling/periodic.rs),
  [messaging owner](../../src/messaging_runtime.rs) and
  [output consumer](../../examples/work_output.rs)
- Version: input `8b30ad48712c4a804cbb9a3b765e8e13c4b63b6b`, inspected
  2026-12-05. These repository contracts govern the local extension; no new
  external language, upstream or tooling assumption is needed.
- Informed: finite execution consumes a due item before owner invocation,
  including lifecycle rejection and returned work failure. Waiting reads time
  without consuming. PeriodicWork already exposes a copied next item. Bounded
  output hosts defer work before consumption when downstream storage is full.
- Local treatment: adopt a copied finite next-item observer under ADR-0056.
  Preserve configured equal-time order, existing owner errors and cleanup.
  Compare duplicated agenda/cursor state, execution as a probe, a remaining
  slice and a broader finite release API. Defer release/cancellation/selection
  policy until a separate concrete need. No external source code is reused.

## SRC-RFF-START-FAILURE — Existing startup and reporting contracts

- Titles: LC1 owned lifecycle; lifecycle-aware messaging; returned-stop events;
  bounded startup and reverse cleanup; runtime event composition
- Organisation: Rust Flight Framework, Daniel Smith; Codex implementation
- Sources: [ADR-0003](../adr/0003-stop-gated-lifecycle-and-runtime-local-identity.md),
  [ADR-0006](../adr/0006-static-application-ownership-for-initial-runtime.md),
  [ADR-0011](../adr/0011-runtime-owned-message-availability.md),
  [ADR-0046](../adr/0046-returned-stop-failure-events.md),
  [ADR-0048](../adr/0048-bounded-startup-cleanup-consumer.md),
  [runtime](../../src/runtime.rs), [messaging owner](../../src/messaging_runtime.rs),
  [event composition](../../src/runtime_events.rs) and
  [startup consumer](../../examples/startup_cleanup.rs)
- Version: input `62f9d61e7e6f69fac849d4d27bbd6caa80853f3a`, inspected
  2026-12-04. Repository contracts govern this extension; no new external
  language, upstream or tool assumption is needed.
- Informed: failed starts are terminal and can retain application effects.
  Registered messaging endpoints are unavailable and normally empty. Existing
  owner start completes selected cleanup before returning its exact error.
  Partial-start cleanup preserves the first start error and separate stop
  results; stop/work/message event reporting already defines injected time,
  Error severity, bounded admission and explicit rejected-record retry.
- Local treatment: adopt that opt-in reporting policy for start under
  ADR-0055, preserving the ordinary operation and startup consumer. Compare
  explicit host construction, always-on reporting, start/restart together and
  a generic lifecycle wrapper. Defer restart reporting without a concrete
  consumer. No external source code or design is reused.

Access date for this initial register: **2026-08-05**.

Access date for the source-quality policy checkpoint: **2026-08-23**.

Access date for the host command/telemetry decision: **2026-09-08**.

Access date for shared example/test source placement: **2026-09-09**.

Only public primary sources are used below. “Adopt” means adopting a problem
boundary or locally designed behavior, not claiming compatibility. This
checkpoint uses factual paraphrases rather than translated NASA implementation
code. Any future source reuse must record provenance and licence obligations.

## SRC-RFF-CONDITIONAL-CONFIGURATION — Snapshot-dependent activation

- Titles/organisation: bounded configuration revisions and rollback; command
  handoff; immutable host views; Rust Flight Framework
- Local sources: [table](../../src/configuration.rs),
  [runtime](../../src/runtime.rs), [messaging owner](../../src/messaging_runtime.rs),
  [ADR-0005](../adr/0005-configuration-revisions-and-rollback.md),
  [ADR-0051](../adr/0051-command-driven-configuration-handoff.md) and
  [ADR-0053](../adr/0053-host-configuration-inspection.md)
- Version: input 2a901778a75ede69071543a0ea3335b75b07ad97, inspected
  2026-12-03. These repository contracts govern local snapshot and ownership
  semantics; no external behavioral uncertainty requires new research.
- Informed: acceptance revisions distinguish identical-byte replacements;
  rollback restores an earlier revision; rejected replacement leaves lineage
  intact. Serial host inspection can precede exclusive replacement without
  another callback or mutable service context.
- Local treatment: adopt an independently authored public-only consumer under
  ADR-0054, capturing expectation at dispatch and reporting typed conflicts on
  mismatch. Preserve unconditional activation. Reject content comparison for
  acceptance identity and defer stronger mutation-history tokens or a library
  conditional API until an actual need exceeds this composition. No external
  source code, dependency or cFS behavior is reused.

## SRC-RFF-HOST-CONFIGURATION — Immutable host inspection

- Titles/organisation: runtime-owned snapshots and callback views; Rust Flight
  Framework
- Local sources: [runtime](../../src/runtime.rs),
  [messaging owner](../../src/messaging_runtime.rs),
  [configuration table](../../src/configuration.rs),
  [configuration-context decision](../adr/0018-configuration-aware-work-context.md)
  and [message-context decision](../adr/0050-dispatch-time-configuration.md)
- Version: input 16cc7fb63ccb701f1fdf7769cbe02d8a25f72f2c, inspected
  2026-12-02. Existing repository ownership and snapshot contracts resolve the
  design question; no external behavioral uncertainty requires new research.
- Informed: moving a table into either runtime leaves host replacement and
  rollback available, while only callbacks can observe its active snapshot.
  The existing immutable view already supplies the needed narrow vocabulary.
- Local treatment: adopt the same view for direct host inspection under
  ADR-0053. Reject table exposure, owned-copy allocation and artificial
  callbacks for this read. Defer conditional activation and generation tokens.
  No upstream source code or dependency is reused.

## SRC-RUST-QUALITY-METRICS — Function reports and review priorities

- Titles/organisations: Lizard (Terry Yin/contributors); Tree-sitter and
  tree-sitter-rust; Mozilla rust-code-analysis; Clang cognitive-complexity check;
  CodeScene Hotspots; Gopstein et al., Prevalence of Confusing Code in Software
  Projects (MSR 2018)
- Public primary sources:
  <https://github.com/terryyin/lizard>;
  <https://github.com/tree-sitter/py-tree-sitter>;
  <https://github.com/tree-sitter/tree-sitter-rust>;
  <https://mozilla.github.io/rust-code-analysis/metrics.html>;
  <https://github.com/mozilla/rust-code-analysis/releases/tag/v0.0.25>;
  <https://clang.llvm.org/extra/clang-tidy/checks/readability/function-cognitive-complexity.html>;
  <https://docs.enterprise.codescene.io/versions/7.0.0/guides/technical/hotspots.html>;
  <https://ssl.engineering.nyu.edu/papers/gopstein_atomswild_msr_2018.pdf>
- Versions/access: Lizard 1.26.1, Tree-sitter Python 0.27.0, Rust grammar
  0.24.2 and Mozilla binary 0.0.25 inspected 2026-12-01. Clang's current page
  describes its C/C++ check against Sonar specification 1.2. Tool probes and
  pinned wheel/license evidence are recorded in the focused quality review.
- Informed: Lizard supplies function NLOC, tokens, parameters and CCN without
  requiring a complete build; its Rust cognitive extension supplies another
  review estimate. Tree-sitter supplies syntax structure. Mozilla supplies
  cognitive/cyclomatic metrics but its old binary does not parse all current
  repository syntax. CodeScene prioritizes complex frequently changed files.
  The Gopstein study/detector addresses C/C++ patterns and uses Eclipse CDT.
- Local treatment: adopt Lizard's explicitly named estimates after Rust probes;
  adapt reporting with current Rust AST parameters, coverage and nesting.
  Reject Lizard ND/NS nesting gates and old Mozilla binary adoption after
  measured failures. Do not run C/C++ tools on Rust or claim Clang/Sonar metric
  equivalence. Implement transparent local Git attention ranking without
  CodeScene Code Health. Adapt one mixed-boolean grouping review candidate;
  do not claim empirically validated Rust atoms or use candidates as defects.
  These developer-only tools add no Cargo dependency or service. ADR-0052
  records decisions and revisit conditions; no upstream source is translated.

## SRC-RFF-CONFIGURATION-COMMANDS — Explicit command-to-host activation

- Titles: shared application inspection and owned output; dispatch-time
  configuration; exclusive configuration replacement and rollback
- Organisation: Rust Flight Framework
- Local sources: [runtime](../../src/runtime.rs),
  [messaging owner](../../src/messaging_runtime.rs),
  [owned-output decision](../adr/0044-application-owned-output-handoff.md),
  [message-configuration decision](../adr/0050-dispatch-time-configuration.md)
  and [configuration-input decision](../adr/0049-bounded-host-configuration-input.md)
- Version: input 5bbb2c40271582d256f1101cf7ccd0d1f75efd9f, inspected
  2026-12-01. These repository contracts are the design authority; no unresolved
  external-tool or upstream behavioral question requires new external research.
- Informed: a shared application method can transfer an owned value; message
  callbacks borrow configuration immutably; host replacement requires exclusive
  access between callbacks and preserves rejected-state lineage.
- Local treatment: adopt that composition in a single public-only consumer under
  ADR-0051. Stage one request, then retain one exact typed activation result.
  Gate controller dispatch on both slots and activation on Running requester
  state. Keep semantic rejection outside callback failure. Defer a mutable
  context, general request service and extra subscriber stage because this
  consumer does not need them. No upstream code or new dependency is reused.

## SRC-RFF-MESSAGE-CONFIGURATION — Current policy during dispatch

- Titles: runtime-owned configuration; application message dispatch; field
  access expressions (borrowing); validating references with lifetimes
- Organisation: Rust Flight Framework; The Rust Project
- Local sources: [runtime](../../src/runtime.rs),
  [message context](../../src/application_messaging.rs),
  [dispatch owner](../../src/messaging_runtime.rs),
  [ADR-0018](../adr/0018-configuration-aware-work-context.md) and
  [ADR-0012](../adr/0012-application-message-dispatch.md)
- Public sources:
  <https://doc.rust-lang.org/reference/expressions/field-expr.html#borrowing>;
  <https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html>
- Version: input f6fca8c949c411817e67ac81dbd1e98149a3b15a, inspected
  2026-11-30; current official Rust documentation accessed the same date.
  Local compiler execution is separately recorded as 1.98.0.
- Informed: the retained table supplies accepted revision/bytes; exclusive
  replacement/rollback establish between-callback safe points. Rust treats
  separate struct fields independently for borrowing, and reference lifetimes
  constrain use. Message configuration was explicitly deferred in ADR-0018.
- Local treatment: reuse ApplicationConfigurationView in the message context
  under ADR-0050, through the same private split-field invocation used by work.
  Prefer current dispatch-time policy over an application cache requiring work
  refresh, a broad common context or implicit admission-bound revisions.
  A public command-limit consumer verifies the chosen semantics. Compile-fail
  and corrected borrowing probes supplement the consumer's positive evidence.
  No upstream source code, dependency or general service framework is reused.

## SRC-RUST-CONFIGURATION-INPUT — Finite host input and activation

- Titles: Read — Rust standard library; existing configuration contracts
- Organisation: The Rust Project; Rust Flight Framework
- Source: <https://doc.rust-lang.org/std/io/trait.Read.html>
- Local sources: [table](../../src/configuration.rs),
  [runtime](../../src/runtime.rs),
  [configuration decision](../adr/0017-bounded-configuration-snapshots.md),
  [work visibility](../adr/0018-configuration-aware-work-context.md) and
  [public consumer](../../examples/work_output.rs)
- Version: stable 1.100.1 documentation accessed 2026-11-29; local execution
  uses Rust 1.98.0. Local input is e656c7896817ef31c41a74a787995ba212ebbc53.
- Informed: reads may be short or block; nonempty-buffer Ok(0) observes EOF
  but does not prove the source cannot later grow. Errors preserve their
  typed I/O information. read_to_end grows a Vec and retries Interrupted.
  The existing table validates before mutation and retains one rollback slot.
- Local treatment: adopt a fixed three-byte buffer for a two-byte mission
  format and overflow detection under ADR-0049. Require observed EOF before
  activation; return all I/O errors including Interrupted without hidden
  retries. Reject impossible counts before arithmetic/indexing. Compare
  unbounded whole-source loading, read_exact/take without overflow detection,
  multi-record framing and a generic library loader. This local finite-input
  policy is not a wire standard or a Rust guarantee about filesystem snapshots.
  No upstream source code is reused.

## SRC-RFF-STARTUP-CLEANUP — Existing lifecycle composition contracts

- Titles: LC1 lifecycle; static owned runtime; operation-specific stop;
  public composition example and guide
- Organisation: Rust Flight Framework, Daniel Smith; Codex implementation
- Sources: [ADR-0003](../adr/0003-stop-gated-lifecycle-and-runtime-local-identity.md),
  [ADR-0006](../adr/0006-static-application-ownership-for-initial-runtime.md),
  [ADR-0007](../adr/0007-operation-specific-owned-stop-boundary.md),
  [runtime](../../src/runtime.rs), [composition](../../examples/composition.rs)
  and [guide](../COMPOSING_APPLICATIONS.md)
- Version: input `82ed58a04aba1bcc0660c3bc386902ff3e0654ac`, inspected
  2026-11-28. These repository contracts govern the local consumer.
- Informed: successful starts enter Running; returned errors enter terminal
  Failed and preserve the concrete cause. Stop only accepts Running and
  does not independently prove application resource cleanup. The existing
  composition recipe uses infallible lifecycle callbacks.
- Local treatment: adopt fixed consumer-owned ordered startup and reverse
  cleanup under ADR-0048. Compare a generic group API, immediate return,
  cleanup fail-fast, messaging ownership and another diagnostic wrapper.
  No external source/code or uncertain tooling assumption is imported.

## SRC-RUST-HOST-CLOCK — Elapsed host observation

- Titles: Instant; thread::sleep — Rust standard library
- Organisation: The Rust Project
- Source: <https://doc.rust-lang.org/std/time/struct.Instant.html>
- Host wait: <https://doc.rust-lang.org/std/thread/fn.sleep.html>
- Version: stable 1.100.0 documentation, accessed 2026-11-27; local execution
  remains on 1.98.0. The versioned 1.98.0 web page was inaccessible.
- Informed: saturating_duration_since maps an earlier observation to zero.
  Native instants are opaque; clock anomalies, rate and suspend accounting
  limit timing interpretation. Sleep blocks the calling thread and may exceed
  its requested duration; it supplies no exact host polling period.
- Local treatment: adopt one private origin and explicit saturating subtraction
  under ADR-0047. Preserve manual time for controlled tests. Reject UTC mapping,
  cached regression recovery and runtime-owned waiting for this consumer need.
  Add no dependency and copy no upstream source code.

## SRC-RFF-COMMAND-DIAGNOSTICS — Runnable failure/output composition

- Titles: Command session; message-dispatch failure events; bounded event
  output; existing public API and consumer tests
- Organisation: Rust Flight Framework, Daniel Smith; Codex implementation
- Sources: [command session](../../examples/command_session.rs),
  [message-error consumer](../../tests/message_dispatch_events.rs),
  [event writer](../../examples/event_output.rs) and
  [ADR-0045](../adr/0045-message-dispatch-failure-events.md)
- Version: input `d252d50d77230de7299ed3ed20d6d4fcda5f0d27`, inspected
  2026-11-25. These are authoritative local contracts and existing evidence.
- Informed: selected cleanup precedes reporting; event saturation preserves
  the exact original attempt; occupied host slots gate corresponding turns;
  a retained writer cursor resumes only the unwritten suffix.
- Local treatment: compose these contracts in an opt-in command producer
  path with one rejected terminal failure and one diagnostic output slot.
  Compare a copied example, generic library presenter, immediate output and
  automatic retry in the [ADR-0039 follow-up](../adr/0039-runnable-command-session.md#message-failure-diagnostic-follow-up).
  No new external fact, upstream code, dependency or compatibility assumption
  is needed. Further roles or recovery require re-evaluating retention.

## SRC-RFF-RETAINED-PRIORITY — Host admission gating

- Rust Flight Framework input `dba77f744f9151d515d7110259f425a64254abb1`,
  inspected 2026-11-20. The [peer host](../../examples/periodic_peer.rs)
  retains rejected records in compacted slots but permits fresh work
  before retry. The [periodic cursor](../../src/scheduling/periodic.rs)
  exposes its next item without consuming it; polling consumes before
  work. The [event queue](../../src/events.rs) preserves FIFO acceptance
  order. Adopt these contracts in an optional mission-owned gate before
  sampler polling. Compare automatic retry/work and global gating in
  [ADR-0042](../adr/0042-periodic-peer-work-after-failure.md#retained-admission-priority--2026-11-20).
  No new upstream fact, dependency or compatibility assumption is needed.

## SRC-RFF-TWO-FAILURE-RETRY — Bounded host retention

- Rust Flight Framework input `c2da285952d99710adb61eb76ca872213e32edbd`,
  inspected 2026-11-19. The [one-failure host](../../tests/host_progress.rs)
  retains one queue-rejected work event. The
  [peer consumer](../../examples/periodic_peer.rs) disables a selected cursor
  on error and keeps healthy peer work selectable. The
  [work error](../../src/runtime_events.rs) retains the exact original attempt;
  [event emission](../../src/events.rs) borrows a record and preserves the
  queue on rejection. Adopt those contracts with two fixed retry slots for
  two terminally failing roles. Retry selection is consumer policy, recorded
  in [ADR-0042](../adr/0042-periodic-peer-work-after-failure.md#two-retained-failure-events--2026-11-19).
  No new upstream behavior, dependency or compatibility assumption is needed.

## SRC-RFF-PERIODIC-PEER — Periodic work after returned failure

- Rust Flight Framework input `ca32a428314055f1b2f4eae5214462c6ab129fdb`,
  inspected 2026-11-18. The [cursor](../../src/scheduling/periodic.rs) consumes
  a release before the caller invokes work. The [work wrapper](../../src/runtime_events.rs)
  preserves the typed error and event outcome after committing failure.
  Adopt both contracts and combine them in a two-cursor serial driver.
- [The try propagation expression](https://doc.rust-lang.org/reference/expressions/operator-expr.html#the-try-propagation-expression)
  and [Result::inspect_err](https://doc.rust-lang.org/std/result/enum.Result.html#method.inspect_err),
  official Rust documentation accessed 2026-11-18. Handle the selected
  application error within the driver and use `inspect_err` to dispose of
  its cursor while returning the original error. [Cargo Targets](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#examples)
  supports testing the same example source as the executable entry point.
  [ADR-0042](../adr/0042-periodic-peer-work-after-failure.md) records the policy.

## SRC-RFF-FAILURE-EVENT-RETRY — Explicit queue retry

- Rust Flight Framework input `d7e50431dfe89d331ef3077dc3baec36b9dc28ae`,
  inspected 2026-11-17. The [typed error](../../src/runtime_events.rs)
  preserves the exact failure event and its initial queue outcome. The
  [event queue](../../src/events.rs) preserves accepted records when full.
  [Direct-runtime tests](../../tests/runtime_events.rs) verify explicit retry
  after dequeue. Adopt that retry boundary in the existing serial handoff.
- [Option::as_ref](https://doc.rust-lang.org/std/option/enum.Option.html#method.as_ref),
  Rust standard library 1.100.0, accessed 2026-11-17. Borrow the saved event
  for an offer while retaining slot ownership. Clear it on acceptance.
  [ADR-0041](../adr/0041-host-observed-application-progress.md#retry-a-queue-rejected-work-failure)
  records the local policy.

## SRC-RFF-DIAGNOSTIC-HANDOFF — Whole-event sink rejection

- Rust Flight Framework input `6a1094d4ef1aa293fe8732246458b0ed177f04e9`,
  inspected 2026-11-16. The [event queue](../../src/events.rs) transfers the
  oldest accepted record on dequeue. The
  [event presenter](../../examples/event_output.rs) retains one dequeued
  record and a byte cursor under [ADR-0032](../adr/0032-bounded-host-event-presentation.md).
  Adapt the pending-record policy at a whole-event sink boundary.
- [FnMut](https://doc.rust-lang.org/std/ops/trait.FnMut.html), Rust standard
  library, accessed 2026-11-16. It supports repeated calls to a closure with
  mutable captured state. Use that interface for one owned sink. The
  consumer supplies its definite-rejection contract and explicit retry.
  [ADR-0041](../adr/0041-host-observed-application-progress.md#hand-off-diagnostics-to-a-fallible-sink)

## SRC-RFF-DOWNSTREAM-CONGESTION — One warning per observed deferral

- Rust Flight Framework input revision
  `3acc1a9deb1ac0d113d96e6bd27908eaaa0878c2`, inspected 2026-11-15.
  The [periodic sample consumer](../../tests/host_progress.rs) retains
  the first occupied-turn timestamp and the next unpolled release.
  The [manual clock](../../src/clock.rs) advances monotonically. The
  [event queue](../../src/events.rs) preserves FIFO order and reports a full
  queue without replacing an accepted record.
- Use the existing deferral timestamp to measure how long the slot stays
  occupied, independently of the sample window. Reuse the queue contract and
  count either outcome toward one attempt per deferral. The threshold and
  application attribution are consumer decisions.
  [ADR-0041](../adr/0041-host-observed-application-progress.md#sustained-downstream-congestion)

## SRC-RFF-PROGRESS-DEFERRAL — Periodic work and sample timing

- Sources: Rust Flight Framework at input revision
  `93118f295cc89c9374e3429f2775939d6213f22b`, inspected 2026-11-14.
  The [periodic cursor](../../src/scheduling/periodic.rs) retains an unpolled
  release and re-arms from the observed instant on a late poll.
  [ADR-0033](../adr/0033-backpressure-aware-host-coordination.md) gates the
  poll on downstream capacity. Reuse those decisions in the sample consumer.
- [Duration subtraction](https://doc.rust-lang.org/std/time/struct.Duration.html#method.checked_sub),
  Rust standard library 1.100.0, accessed 2026-11-14. Subtraction requires a
  nonnegative difference. Rebase the sample window by subtracting the
  pre-deferral elapsed duration from the resume time. The ordering of
  window start, deferral and resume on one manual clock keeps both
  subtractions in range. The choice of which time to count belongs to this
  consumer. [ADR-0041](../adr/0041-host-observed-application-progress.md#periodic-work-under-downstream-backpressure)

## SRC-RFF-HOST-PROGRESS — Completed-turn observation

- Sources: Rust Flight Framework at input revision
  `336ecfa17a22fabe93cd376e84f9194a1eaa8fbe`. The
  [manual clock](../../src/clock.rs) advances explicitly and the
  [work wrapper](../../src/runtime_events.rs) reports after lifecycle
  commitment. A successful callback leaves the selected record Running.
- [Health and Safety Application README](https://github.com/nasa/HS/blob/1500e1f9d608fd63171dd5cfd67dc5510891505a/README.md),
  NASA Goddard, accessed 2026-11-13. Application monitoring, event monitoring,
  optional execution-counter reporting and hardware watchdog servicing are
  distinct upstream responsibilities. Adopt that distinction as context.
  The local serial policy observes mission output through public Rust APIs.
- [Cell::take](https://doc.rust-lang.org/std/cell/struct.Cell.html#method.take)
  and [Duration subtraction](https://doc.rust-lang.org/std/time/struct.Duration.html),
  Rust standard library 1.99.1, accessed 2026-11-13. Adopt a consume-once
  optional sample slot and compare the elapsed difference from the same
  nondecreasing clock. The latter invariant keeps subtraction in range.
  [ADR-0041](../adr/0041-host-observed-application-progress.md) records the
  alternatives and local observation boundary.

## SRC-RFF-STOP-COUNT — Lifecycle discard evidence

- Sources: Rust Flight Framework, input revision
  `e3884ae1ec883178a01ef9c658dbddb439660e21`, inspected 2026-11-12.
  [Messaging runtime source](../../src/messaging_runtime.rs),
  [inbox ownership](../adr/0011-runtime-owned-message-availability.md)
  and [message dispatch](../adr/0012-application-message-dispatch.md).
- Observation: successful stop clears the selected inbox and returns its
  exact queued delivery count. Dispatch consumes the oldest delivery. A
  returned message callback error clears the selected tail and reports
  its count separately from the attempted head.
- Local treatment: combine known admissions and an earlier typed result
  with the existing stop count. The runtime supplies the count, and
  identity attribution is the serial consumer's responsibility.
  See [ADR-0039](../adr/0039-runnable-command-session.md#command-clearing-follow-up).

## SRC-RUST-FRAMED-INPUT — Explicit read progress

- Sources: [`Read::read`](https://doc.rust-lang.org/std/io/trait.Read.html#tymethod.read)
  and [`Read::read_exact`](https://doc.rust-lang.org/std/io/trait.Read.html#method.read_exact).
  Rust standard library, accessed 2026-11-11.
- Observation: a read may report fewer bytes than requested. A returned
  error consumes no bytes, and zero on a nonempty buffer can indicate end of
  input. The reader controls whether a call blocks. `read_exact` loops and
  leaves the consumed count unspecified on error.
- Local treatment: retain the known prefix and issue one explicit read of
  the suffix per turn. Treat zero as final for this finite input. Use an
  example-local two-byte New request and the existing saved-command slot.
  See [ADR-0039](../adr/0039-runnable-command-session.md#framed-input-follow-up).

## SRC-RUST-RETAINED-INGRESS — A single caller-owned command slot

- Source: [`Option<T>`](https://doc.rust-lang.org/std/option/enum.Option.html),
  Rust standard library, 1.99.1, accessed 2026-11-10.
- Observation: `Some` holds one value, `None` expresses the empty state and
  `Option<T>` is `Copy` when `T` is `Copy`.
- Local treatment: copy the saved typed command for one explicit attempt
  through [the existing targeted publication API](../../src/messaging_runtime.rs).
  Keep the original slot until that API reports enqueue acceptance. This
  uses host-owned state without another queue or a returned-message API.
  See [ADR-0039](../adr/0039-runnable-command-session.md#retained-ingress-follow-up).

## SRC-RUST-BORROWED-SETUP — Retain typed setup errors

- Titles: Lifetime elision, The Rust Reference. Result::map_err, Rust standard
  library.
- Organisation: The Rust Project.
- Sources: <https://doc.rust-lang.org/reference/lifetime-elision.html#default-trait-object-lifetimes>
  and <https://doc.rust-lang.org/std/result/enum.Result.html#method.map_err>.
- Version: std 1.99.1 (58cf8f9c3, 2026-10-13), accessed 2026-11-06
  Australia/Sydney. Local execution uses 1.98.0.
- Informed: a boxed trait object with no inferred bound defaults to `'static`
  in a return type. Mapping an error transforms the owned error value.
- Local treatment: preserve the concrete attachment error until the host has
  chosen whether to recover the runtime. The one-shot quickstart maps it to a
  diagnostic cause, and a separate test consumes the wrapper after inspecting
  the cause. The framework's attachment behavior is defined by ADR-0011.

## SRC-RUST-SUBSCRIPTION-INSPECTION — Typed membership query

- Titles: Slice membership, Rust standard library; Result, Rust standard library
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/std/primitive.slice.html#method.contains>
  and <https://doc.rust-lang.org/std/result/enum.Result.html>
- Version: std 1.99.1 (58cf8f9c3, 2026-10-13), accessed 2026-11-06
  Australia/Sydney. Local execution uses 1.98.0.
- Informed: slice membership checks equality against stored values. A Result
  carries a successful membership value or a typed lookup error.
- Local treatment: reuse the routing comparison and inbox lookup for ADR-0040.
  The public query returns a boolean for a known inbox and the existing typed
  error for an unknown endpoint. The mission host checks its required routes.
  No external implementation or dependency is reused.

## SRC-RUST-COMMAND-SESSION — Executable public-API composition

- Titles: Cargo Targets, The Cargo Book; Cell, Rc and u8::checked_add,
  Rust standard library
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/cargo/reference/cargo-targets.html>,
  <https://doc.rust-lang.org/std/cell/struct.Cell.html>,
  <https://doc.rust-lang.org/std/rc/struct.Rc.html> and
  <https://doc.rust-lang.org/std/primitive.u8.html#method.checked_add>
- Version: official live Cargo reference and std 1.99.1
  (58cf8f9c3, 2026-10-13), accessed 2026-11-05 Australia/Sydney.
  Local execution remains Rust/Cargo 1.98.0.
- Informed: examples are executable Cargo targets; test=true includes their
  test functions in cargo test. Cell supports copied optional storage and
  explicit taking; Rc shares single-thread ownership; checked addition exposes
  overflow without wrapping.
- Local treatment: adopt standard tested-example placement and compose bounded
  local borrowed Cell slots with explicit serial host turns under ADR-0039.
  Rc was considered but scoped borrowing suffices without shared-slot heap
  ownership. Independently author mission policy rather than import the
  existing asserting test fixture.
  Reject a new library runner/result service absent a demonstrated API gap.
  Payload grammar, host order, capacities and ID policy are local decisions;
  no upstream implementation, dependency or concurrency system is reused.

## SRC-RUST-COMMAND-RESULTS — Serial shared result storage

- Titles: Cell and Rc, Rust standard library
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/std/cell/struct.Cell.html> and
  <https://doc.rust-lang.org/std/rc/struct.Rc.html>
- Version: official live std 1.99.1 (58cf8f9c3, 2026-10-13), accessed
  2026-11-04 Australia/Sydney; local execution remains Rust 1.98.0.
- Informed: Cell supports copied reads, replacement and taking a value with
  Default left behind; Rc supplies single-thread reference-counted ownership.
- Local treatment: compose one shared optional Copy result with explicit serial
  host dispatch gating under ADR-0038. Capacity, outcomes, failure and lifecycle
  policy are locally chosen. Defer bus acknowledgements and a library result
  service; reject normal overwriting/dropping of full result storage. No upstream
  implementation, dependency or concurrency system is reused or introduced.

## SRC-RUST-CORRELATED-COMMANDS — Checked finite identity allocation

- Titles: u8::checked_add and Option, Rust standard library
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/std/primitive.u8.html#method.checked_add>
  and <https://doc.rust-lang.org/std/option/enum.Option.html>
- Version: official live std 1.99.1 (58cf8f9c3, 2026-10-13), accessed
  2026-11-03 Australia/Sydney. Local execution remains on Rust 1.98.0.
- Informed: checked addition returns None on overflow; Option can represent
  absent state and test a predicate on its present value.
- Local treatment: adopt checked finite session-ID issuance with explicit
  exhaustion and match optional pending identity before control effects under
  ADR-0037. Reject wrapping IDs; defer acknowledgements, persistence and multiple
  issuers. These correlation/session rules are local policy, not Rust or agency
  requirements. No upstream code, dependency or framework API is reused/added.

## SRC-RUST-CALLBACK-CANCELLATION — Optional state and command FIFO

- Titles: Option and VecDeque::pop_front, Rust standard library
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/std/option/enum.Option.html> and
  <https://doc.rust-lang.org/std/collections/struct.VecDeque.html#method.pop_front>
- Version: official live std 1.99.1 (58cf8f9c3, 2026-10-13), accessed
  2026-11-02 Australia/Sydney. Local execution remains on Rust 1.98.0.
- Informed: Option represents a value with Some or absence with None;
  VecDeque::pop_front removes the first element, or returns None when empty.
- Local treatment: adopt an explicit consumer command that replaces the current
  optional reply with None under ADR-0036, using existing bounded FIFO dispatch.
  Cancellation targets dispatch-time application state and leaves accepted
  destination copies intact. Reject implicit lifecycle cancellation and direct
  host mutation; defer acknowledgements and operation IDs until demonstrated
  need. These cancellation and ordering policies are local choices, not Rust or
  agency requirements. No upstream implementation, dependency or library API
  is introduced.

## SRC-RUST-CALLBACK-PUBLICATION — Reuse disjoint service borrows

- Titles: Splitting Borrows, The Rustonomicon; VecDeque, Rust standard library
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/nomicon/borrow-splitting.html> and
  <https://doc.rust-lang.org/std/collections/struct.VecDeque.html>
- Version: official live book and std 1.99.1 (58cf8f9c3, 2026-10-13), accessed
  2026-11-01 Australia/Sydney. Local execution remains on Rust 1.98.0.
- Informed: Rust supports simultaneous borrows of disjoint struct fields;
  ordinary VecDeque queue use appends at the back and removes at the front.
  The growable collection alone does not impose the framework's logical bound.
- Local treatment: reuse the callback's existing exclusive bus borrow,
  immutable dispatch-state slice and bounded selective enqueue under ADR-0035.
  Adopt only the safe field-borrow principle from the book; no unsafe examples
  or source implementation are reused. Reject parallel routing storage and
  defer automatic retry/coordinator policy. Reply ledger and command policy are
  local consumer choices, not Rust or agency requirements. No new dependency.

## SRC-RUST-SELECTIVE-PUBLICATION — Checked selection and existing FIFO enqueue

- Titles: slice::get_mut and VecDeque, Rust standard library
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/std/primitive.slice.html#method.get_mut>
  and <https://doc.rust-lang.org/std/collections/struct.VecDeque.html>
- Version: official std 1.99.1 documentation, commit 58cf8f9c3 (2026-10-13),
  accessed 2026-10-31 Australia/Sydney; local execution remains on 1.98.0.
  Version-prefixed page fetches were unavailable; live official pages succeeded.
- Informed: checked mutable access returns None outside the slice; ordinary
  queue use appends at the back and removes at the front. VecDeque is growable,
  so the existing constructor reservation and logical capacity guard remain
  responsible for the framework bound.
- Local treatment: reuse checked endpoint lookup, subscription validation and
  existing enqueue. ADR-0034 selects one subscribed destination over whole-topic
  retry, separate destination topics and subset APIs. Caller-owned retry flags
  record enqueue acceptance only. These are local semantics, not upstream or
  agency requirements; no source code or dependency is reused.

## SRC-RUST-HOST-COORDINATION — Serial slots and explicit recurrence ownership

- Titles: Cell, std::cell; Option, std::option
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/std/cell/struct.Cell.html> and
  <https://doc.rust-lang.org/std/option/enum.Option.html>
- Version: official standard-library 1.99.1 documentation, commit
  58cf8f9c3 (2026-10-13), accessed 2026-10-29; local execution uses 1.98.0
- Informed: Cell supports shared interior mutation without Sync; Option makes
  retained/disabled timer ownership explicit. These are standard-library
  contracts, not agency guidance or evidence of synchronization.
- Local treatment: retain existing serial caller-owned slots and represent
  disabled recurrence explicitly. Adopt locally designed bounded host ordering,
  comparing paused polling with dropped releases and a library runner in ADR-0033.
  No upstream source is copied, dependency added or general runner API inferred.

## SRC-RUST-EVENT-OUTPUT — Partial byte output and fixed presentation storage

- Titles: Write and ErrorKind, std::io; Cursor, std::io; Write, std::fmt
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/std/io/trait.Write.html>,
  <https://doc.rust-lang.org/std/io/enum.ErrorKind.html>,
  <https://doc.rust-lang.org/std/io/struct.Cursor.html> and
  <https://doc.rust-lang.org/std/fmt/trait.Write.html>
- Version: official standard-library 1.99.1 documentation, commit
  58cf8f9c3 (2026-10-13), accessed 2026-10-28; local execution remains on
  Rust/Cargo 1.98.0.
- Informed: byte writes report accepted prefixes; an error consumes none of
  that call's supplied bytes. Short writes are valid, while write_all may make
  multiple calls before returning an error. Flush is separate from write
  acceptance. ErrorKind can gain variants. Cursor supports fixed array storage;
  fmt::Write reports formatting failure without an underlying error cause.
- Local treatment: adopt one explicit sink write per host turn, a retained
  event/fixed line/offset, exact concrete errors and explicit host flush under
  ADR-0032. Reject whole-line retry after write_all failure and a new library
  sink service for this consumer. The caller chooses retries, presentation
  labels and the line format. Fixed rendering may make multiple in-memory
  writes; it does not make extra sink calls. No source implementation is copied,
  dependency added or physical/durable delivery established.
- Rechecked the official `Write` and `Cursor` documentation at std 1.99.1
  (58cf8f9c3, 2026-10-13) on 2026-11-08 Australia/Sydney. The command session
  adopts the same accepted-byte rule for a scoped writer over an existing
  result slot. Keeping the slot occupied until full acceptance preserves
  producer backpressure. A whole-line retry after `write_all` can repeat a
  prefix accepted by earlier writes. The command-session policy uses only the
  standard library and public framework APIs. See the
  [command-session follow-up](../adr/0039-runnable-command-session.md#retained-command-result-follow-up).

- On 2026-11-09 Australia/Sydney, rechecked std 1.99.1 `Write` and consulted
  [References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html#mutable-references)
  in The Rust Programming Language, published by the Rust project. Adopt the
  exclusive mutable writer borrow for one active subscriber or result line.
  The existing typed slots can still be filled independently by callbacks.
  Defer a stream arbiter and additional staging storage for this serial recipe.
  See the [subscriber decision](../adr/0039-runnable-command-session.md#retained-subscriber-output-follow-up).

## SRC-RUST-EVENT-FILTERING — Explicit admission and unchanged FIFO storage

- Titles: Match expressions, The Rust Reference; VecDeque, Rust standard library
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/reference/expressions/match-expr.html>
  and <https://doc.rust-lang.org/std/collections/struct.VecDeque.html>
- Version: live Reference and std 1.99.1 documentation, accessed 2026-10-27;
  local verification remains on Rust 1.98.0
- Informed: explicit enum pattern branches can express admission policy, while
  push_back/pop_front retain FIFO queue usage. A growable deque alone does not
  impose a logical record bound or severity policy.
- Local treatment: adopt a copied minimum-severity policy evaluated before
  existing bounded emission, under ADR-0031. The ordering and distinct filtered
  result are local choices. Preserve unfiltered enums and failure-event behavior;
  reject discriminant-based ordering, eviction, mutable queue policy and rule
  registries for this need. No upstream implementation is copied. This supports
  optional diagnostic admission, not guaranteed high-severity delivery.

## SRC-RUST-PERIODIC-RELEASE — Checked recurring-release arithmetic

- Titles: Duration, especially checked_add and is_zero
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/std/time/struct.Duration.html#method.checked_add>
  and <https://doc.rust-lang.org/std/time/struct.Duration.html#method.is_zero>
- Version: official standard-library 1.99.1 documentation, accessed 2026-10-25;
  local checks remain on Rust/Cargo 1.98.0.
- Informed: checked addition returns None on overflow; zero duration can be
  tested without floating-point conversion. Duration retains seconds and
  nanoseconds rather than requiring lossy scalar time conversion.
- Local treatment: adopt checked observed-time-plus-interval arithmetic and
  typed zero-interval rejection in PeriodicWork under ADR-0030. Release the valid
  final item before explicit exhaustion. The observed-time re-arm/coalescing
  policy is locally chosen, not prescribed by Rust or an upstream framework.
  Reject saturating addition, hidden catch-up and new dependencies. No upstream
  implementation is copied; no scheduling guarantee follows from these methods.

## SRC-RUST-WORK-IDENTITY — Checked mission-owned diagnostic services

- Titles: RefCell, especially try_borrow_mut; Cell
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/std/cell/struct.RefCell.html#method.try_borrow_mut>
  and <https://doc.rust-lang.org/std/cell/struct.Cell.html>
- Version: official standard-library 1.99.1 documentation, accessed 2026-10-23
  and rechecked 2026-10-24;
  local checks remain on Rust/Cargo 1.98.0.
- Informed: RefCell checks borrowing dynamically; try_borrow_mut returns an error
  on conflicting borrows instead of panicking. Cell permits copied observations
  and controlled clock values through shared references. Neither is Sync.
- Local treatment: use these types only in the public-API identity consumer's
  explicit serial mission policy. A busy or full event queue returns a typed
  work error before the demonstrated effect. The runtime supplies the selected
  identity through its existing work context under ADR-0029. Reject treating
  interior mutability as synchronization, source authentication or atomic
  event/effect delivery. No new dependency or upstream implementation is reused.

## SRC-RUST-WORK-OUTPUT — Bounded caller-owned ordinary-work staging

- Titles: Cell; Cargo targets — Examples
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/std/cell/struct.Cell.html> and
  <https://doc.rust-lang.org/cargo/reference/cargo-targets.html#examples>
- Version: Rust 1.99.1/current Cargo documentation, accessed 2026-10-22;
  local execution remains Rust/Cargo 1.98.0.
- Informed: Cell supports copying a Copy value through shared references and
  mutation of interior storage; Cargo runs example tests when test is true.
- Local treatment: adopt a caller-owned Cell containing one optional output
  value, with explicit occupancy checking, and a test-enabled standard example.
  The mission's frozen single-subscriber report check controls clearing and
  retry. Reject interpreting Cell as a synchronized queue, or this mission
  bridge as automatic delivery, transactional fan-out or a new framework API.
  ADR-0028 compares work service access and an event emitter. No upstream source
  is copied and no new dependency is introduced.

## SRC-RUST-TYPED-COMPOSITION — Enum composition and concrete error causes

- Titles: The Rust Reference — Enumerated types; std::error::Error
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/reference/types/enum.html> and
  <https://doc.rust-lang.org/std/error/trait.Error.html#method.source>
- Version: public Reference and standard-library 1.99.1 documentation accessed
  2026-10-21; local execution uses Rust 1.98.0, not a newly selected MSRV
- Informed: enums represent heterogeneous disjoint unions; a wrapper can expose
  its concrete lower-level error through `Error::source`. Enum storage depends
  on the largest variant and representation overhead.
- Local treatment: adopt explicit mission enum forwarding and source-preserving
  message-error variants for the ADR-0027 consumer. Retain existing runtime
  behavior. Do not infer dynamic registration, whole-process memory bounds or
  interoperability of arbitrary application/topic/error definitions. No upstream
  implementation is reused. The Cargo example target documentation at
  <https://doc.rust-lang.org/cargo/reference/cargo-targets.html#examples> is
  rechecked on the same date for `test = true`; retain the existing
  SRC-CARGO-CONSUMER-RECIPE policy and independent-package verification.

The **2026-09-10** messaging-owned work failure-event checkpoint uses only
existing repository contracts: ADR-0011's inbox cleanup, ADR-0016's event
attempt, and ADR-0018's ordinary-work configuration visibility.
[ADR-0020](../adr/0020-messaging-work-failure-events.md) records their composition
through the existing messaging owner. No new external research, source reuse,
or upstream behavior claim is introduced.

The **2026-09-11** messaging-owned scheduling checkpoint likewise composes
existing local contracts: ADR-0015's one-shot timing/consumption, ADR-0011's
inbox cleanup, and ADR-0018's ordinary-work configuration visibility.
[ADR-0021](../adr/0021-messaging-owned-scheduled-work.md) records the private
shared decision and owner-specific delegation. No external source, source
reuse, or new upstream claim was needed for this increment.

The **2026-09-12** combined host sample uses the existing configuration,
adapter, messaging-event, and messaging-schedule contracts.
[ADR-0022](../adr/0022-combined-host-sample.md) records the explicit host driver,
bounded observation fixture, alternatives, and limits. This is independently
written local composition and test evidence; no external research, source
reuse, new dependency, or upstream behavior claim was needed.

The **2026-09-13** [dependency and scope review](../verification/DEPENDENCY_SCOPE_REVIEW.md)
uses current Cargo graph documentation and rechecks the existing licence
sources below. It preserves the approved terms and records autonomous evidence
only; no new implementation, dependency, or upstream behavior is adopted.

The **2026-09-15** [returned-message failure review](../verification/MESSAGE_FAILURE_REVIEW.md)
uses existing local contracts from ADR-0011 and ADR-0012, checked against the
recorded source revision and public integration tests. It strengthens complete
peer FIFO, actual returned-error, and refreshed-availability observations.
No external research, source reuse, new dependency, or upstream claim is added.

The **2026-10-09** [host milestone review](../verification/HOST_V0_1_REVIEW.md)
uses existing repository contracts, fresh Cargo graph queries, source and
entry-point inspection, tests, and exact hosted evidence. It introduces no
external research or reused design. Review corrects the workflow source entry
below to name the actual `codex/nightly` push filter; historical access dates
and source-adoption decisions otherwise remain unchanged.

## SRC-CARGO-CONSUMER-RECIPE — Path dependency and executable example tests

- Titles: Specifying Dependencies; Cargo Targets; cargo test — The Cargo Book
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html>,
  <https://doc.rust-lang.org/cargo/reference/cargo-targets.html> and
  <https://doc.rust-lang.org/cargo/commands/cargo-test.html>
- Version: current official Cargo documentation, accessed 2026-10-20 local date;
  actual local commands use Cargo 1.98.0.
- Informed: an independent package can use a local `path` dependency; examples
  compile during ordinary tests but need `test = true` for their test harness
  to execute. Locked commands reject changed dependency resolution.
- Local treatment: adopt a path-dependency getting-started recipe and opt the
  quickstart's behavioral tests into the existing workspace baseline. Verify the
  exact consumer source separately as a temporary independent package; retain one
  maintained library package. No upstream source code or new dependency is reused.
  [ADR-0026](../adr/0026-public-api-quickstart.md) compares alternatives and limits.

## SRC-RUST-CARGO-GRAPH — Dependency and feature review semantics

- Titles: cargo metadata; cargo tree — The Cargo Book
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/cargo/commands/cargo-metadata.html>
  and <https://doc.rust-lang.org/cargo/commands/cargo-tree.html>
- Version: public documentation accessed 2026-09-13; local Cargo 1.98.0
- Informed: complete metadata includes resolved packages and enabled features;
  omitting platform filtering retains all target platforms. Tree output exposes
  dependency kinds/features but does not promise exact build equivalence.
- Local treatment: adopt format-version 1 metadata without `--no-deps`,
  all-target/all-edge trees, and direct manifest/lockfile review together.
  Reject extending an empty Cargo graph to standard-library, host, CI,
  security, or complete redistribution claims. No new checker is adopted.

## SRC-GITHUB-WORKFLOW — CI syntax, permissions, and shell results

- Title: Workflow syntax for GitHub Actions
- Organisation: GitHub
- Source: <https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax>
- Version: public documentation accessed 2026-09-12
- Informed: workflow location, job timeout, permission scoping, and built-in
  PowerShell exit handling. The wrapper propagates a nonzero result from the
  last native command; numerical exit-code preservation is not assumed.
- Local treatment: adopt one explicit native command per step, read-only
  contents, a 20-minute timeout, and named check steps in ADR-0023. Reject
  treating a workflow file or local replay as a hosted pass.

## SRC-GITHUB-EVENTS — CI event and revision boundaries

- Title: Events that trigger workflows
- Organisation: GitHub
- Source: <https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows>
- Version: public documentation accessed 2026-09-12
- Informed: ordinary PR merge revisions, default activity types, manual dispatch
  availability, and possible conflicts/approval holds.
- Local treatment: adopt ordinary PR checks, a `codex/nightly` push filter,
  and manual dispatch. Record the actual checkout SHA; reject privileged PR
  execution or extending a result to an untested revision.

## SRC-GITHUB-HOST-CHECKOUT — Hosted image and checkout provenance

- Titles: GitHub-hosted runners reference; Checkout action
- Organisation: GitHub / actions
- Sources: <https://docs.github.com/en/actions/reference/runners/github-hosted-runners>
  and <https://github.com/actions/checkout/tree/3d3c42e5aac5ba805825da76410c181273ba90b1>
- Version: accessed 2026-09-12; checkout v7.0.1 tag verified with upstream
  `git ls-remote`, commit `3d3c42e5aac5ba805825da76410c181273ba90b1`
- Informed: Windows 2025 hosted label, moving image contents, checkout's event
  revision, history depth, and credential persistence setting.
- Local treatment: adopt the named Windows image and a full checkout commit
  pin with depth two and persisted credentials disabled. Keep the hosted image
  unpinned and actual execution unverified. This references an external action;
  no action source is vendored into or reused in the Rust library.
- Review follow-up 2026-09-13: the exact commit's
  [top-level licence](https://github.com/actions/checkout/blob/3d3c42e5aac5ba805825da76410c181273ba90b1/LICENSE)
  is MIT. This does not review its bundled third-party components. The hosted
  execution hold above describes the initial configuration checkpoint;
  subsequent exact-revision results are in the CI baseline.

## SRC-RUST-CI-TOOLCHAIN — Stable selection and locked resolution

- Titles: Toolchains — The rustup book; cargo check — The Cargo Book
- Organisation: The Rust Project
- Sources: <https://rust-lang.github.io/rustup/concepts/toolchains.html>
  and <https://doc.rust-lang.org/cargo/commands/cargo-check.html>
- Version: stable documentation and local `rustup toolchain install --help`
  inspected 2026-09-12; local Rust/Cargo 1.98.0
- Informed: named stable toolchain and Cargo's `--locked` resolution behavior.
- Local treatment: retain floating stable, explicitly request required
  components, and reject lockfile changes in CI. Log versions rather than
  claiming an MSRV, compiler pin, or fully reproducible environment.

## SRC-GIT-CI-WHITESPACE — Committed diff inspection

- Titles: git-diff; git-show
- Organisation: Git project
- Sources: <https://git-scm.com/docs/git-diff>
  and <https://git-scm.com/docs/git-show>
- Version: public documentation accessed 2026-09-12 and local Git behavior
- Informed: `--check` detects introduced whitespace and merge diff selection
  determines what committed changes are inspected.
- Local treatment: retain local working-tree checking and separately inspect
  the committed tip against its first parent, including a PR merge. Record the
  multiple-commit push limitation; test root, ordinary, and merge fixtures.

## SRC-ACTIONLINT — Temporary workflow validation

- Titles: actionlint installation; checks
- Author: rhysd and actionlint contributors
- Sources: <https://github.com/rhysd/actionlint/blob/v1.7.12/docs/install.md>
  and <https://github.com/rhysd/actionlint/blob/v1.7.12/docs/checks.md>
- Version: v1.7.12, tag commit `914e7df21a07ef503a81201c76d2b11c789d3fca`,
  accessed 2026-09-12; Windows archive checksum recorded in the CI baseline
- Informed: workflow YAML, expressions, actions, and runner-label validation.
- Local treatment: use a checksum-verified temporary standalone validator for
  workflow maintenance, with separate PowerShell parsing/behavior review.
  No validator binary is committed or added to CI, Cargo, or Rust source gates.

## SRC-RUST-MODULE-PATH — Explicit shared module source

- Title: Modules — The Rust Reference, module source filenames and path attribute
- Organisation: The Rust Project
- Source: <https://doc.rust-lang.org/reference/items/modules.html#the-path-attribute>
- Version: stable documentation accessed 2026-09-09; compiled on rustc 1.98.0
- Informed: an out-of-line module's explicit path is relative to the containing
  source file; descriptive module files can have children without `mod.rs`.
- Local treatment: adopt one explicit integration-test path to the private
  example mission and explicit child paths to preserve lookup in both targets.
  Compile both forms; the first test build exposed implicit child lookup drift.
  Reject a copied adapter, generated source, new library export, or extra crate
  solely for sharing this mission. This is source placement, not a runtime layer.

## SRC-RUST-CELL — Rust standard-library copied interior state

- Title: `std::cell::Cell`
- Organisation: The Rust Project
- Source: <https://doc.rust-lang.org/std/cell/struct.Cell.html>
- Version: stable documentation displayed 1.98.1, accessed 2026-09-08;
  local ownership probe compiled on rustc 1.98.0
- Informed: `get` copies contained `Copy` values, `set` replaces a value through
  shared access, and `take` leaves the default value; `Cell` is not `Sync`.
- Local treatment: adopt safe copied interior state for the mission-owned
  one-record output mailbox borrowed by a serial telemetry application. The
  reject-newest policy and host-only drain boundary are local decisions, not
  guarantees supplied by `Cell`. Reject interpreting this as a concurrent
  channel, runtime borrow-guard abstraction, or delivery guarantee.

## SRC-RUST-RC — Rust standard-library reference-counted ownership

- Title: `std::rc`
- Organisation: The Rust Project
- Source: <https://doc.rust-lang.org/std/rc/index.html>
- Version: stable documentation accessed 2026-09-08
- Informed: `Rc` provides single-threaded shared ownership of a heap allocation;
  cloning its pointer shares that allocation.
- Local treatment: considered for host/application mailbox ownership and
  rejected for this slice because a host-owned borrowed `Cell` suffices. Do not
  add allocation or reference-counted ownership without a lifetime need.

## SRC-NASA-CFS — Core Flight System bundle v7.0.1

- Title: Core Flight System — BUNDLE
- Organisation: NASA Goddard Space Flight Center Flight Software Systems Branch
- Source: <https://github.com/nasa/cFS/blob/088b2fa828db9ff7e00733f1908e0eeb59f66ce3/README.md>
- Version: official v7.0.1 tag, commit `088b2fa828db9ff7e00733f1908e0eeb59f66ce3`
- Informed: bundle composition; distinction between framework, mission-selected
  applications, lab examples, and a flight distribution; NASA's warning that
  the bundle is a starting point and mission verification remains necessary.
- Local treatment: adopt cautious scope and responsibility analysis; reject
  parity, operational-readiness, endorsement, and distribution-equivalence
  claims.

## SRC-NASA-CFE — cFE Application Developers Guide v7.0.1

- Title: cFE Application Developer's Guide
- Organisation: NASA
- Source: <https://github.com/nasa/cFE/blob/c5fb2b4d540bd55eb6c3707da7dd13eee679d4dd/docs/cFE%20Application%20Developers%20Guide.md>
- Version: cFE v7.0.1 tag, commit `c5fb2b4d540bd55eb6c3707da7dd13eee679d4dd`
- Informed: Executive, Software Bus, Event, Table, Time, and File Service
  responsibilities; application identity/lifecycle; published message
  interfaces; bounded pipe concepts; staged table validation/activation; time
  as a service.
- Local treatment: adopt the responsibility questions and separation concerns;
  independently design Rust behavior and reject API/source translation or
  implied behavioral compatibility.

## SRC-NASA-OSAL — Operating System Abstraction Layer v7.0.1

- Title: Core Flight System: Operating System Abstraction Layer
- Organisation: NASA
- Source: <https://github.com/nasa/osal/blob/d2d877a69cff47452bcca274b309147d48e6c16f/README.md>
- Version: OSAL v7.0.1 tag, commit `d2d877a69cff47452bcca274b309147d48e6c16f`
- Informed: OS services are a distinct abstraction responsibility in cFS.
- Local treatment: retain conceptual separation between framework policy and
  host OS mechanisms; reject an empty OSAL-shaped crate before a second backend
  or concrete port requires it.

## SRC-NASA-PSP — Platform Support Package v7.0.1

- Title: Core Flight System: Platform Support Package
- Organisation: NASA
- Source: <https://github.com/nasa/PSP/blob/c4b3b0b65b119e106481ad8e20976ae4d7f554e3/README.md>
- Version: PSP v7.0.1 tag, commit `c4b3b0b65b119e106481ad8e20976ae4d7f554e3`
- Informed: platform-specific functionality is distinct from the executive and
  OS abstractions.
- Local treatment: keep future platform effects behind narrow evidence-driven
  interfaces; reject claiming PSP equivalence or creating speculative hardware
  layers.

## SRC-RUST-UNSAFE — The Rust Reference: `unsafe`

- Title: The `unsafe` keyword
- Organisation: The Rust Project
- Source: <https://doc.rust-lang.org/stable/reference/unsafe-keyword.html>
- Version: stable documentation accessed 2026-08-05
- Informed: unsafe code introduces proof obligations not verified by the
  compiler.
- Local treatment: ordinary local framework crates should forbid unsafe code;
  this policy does not inspect or constrain dependency internals. Any future
  local exception requires isolation, invariants, evidence, an ADR, and human
  review.

## SRC-RUST-CHANNEL — Rust standard-library synchronous channel

- Title: `std::sync::mpsc::sync_channel`
- Organisation: The Rust Project
- Source: <https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html>
- Version: stable documentation accessed 2026-08-05
- Informed: stable Rust provides a bounded channel whose full-buffer behavior is
  blocking for `send`, with one receiver and cloneable senders.
- Local treatment: retain it as one future implementation option; reject using
  library defaults as the bus overflow contract or mistaking one-receiver
  channels for publish/subscribe fan-out.

## SRC-RUST-TIME — Rust standard-library time types

- Title: `std::time::Duration`, `std::time::Instant`, and
  `std::time::SystemTime`
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/std/time/struct.Duration.html>,
  <https://doc.rust-lang.org/std/time/struct.Instant.html>, and
  <https://doc.rust-lang.org/std/time/struct.SystemTime.html>
- Version: Rust 1.98.0 documentation; `Duration` details accessed 2026-08-28,
  other pages accessed 2026-08-05
- Informed: monotonic and non-monotonic system-clock behavior have different
  semantics and platform considerations; wall-clock access is not a
  deterministic test clock. `Duration` provides a maximum value and checked
  addition suitable for an explicit non-panicking manual-clock boundary.
- Local treatment: inject framework time and use manual simulated time in tests;
  reject hidden time movement, return a typed non-mutating error on manual
  advancement overflow, and do not infer real-time guarantees.

## SRC-RUST-FIELD-BORROWS — Separate struct-field borrowing

- Title: Field access expressions — The Rust Reference
- Organisation: The Rust Project
- Source: <https://doc.rust-lang.org/reference/expressions/field-expr.html#borrowing>
- Version: stable documentation accessed 2026-09-01; probes use Rust 1.98.0
- Informed: Rust treats struct fields as separate entities when borrowing.
- Local treatment: adopt split field borrows for the proposed immutable
  configuration view and mutable application callback. Test the shape using
  the real snapshot type before production integration. This language rule
  does not select runtime ownership, lifecycle policy, or a service context.

## SRC-RUSTDOC-TESTS — Executable and negative Markdown probes

- Titles: Documentation tests; Command-line arguments — The rustdoc book
- Organisation: The Rust Project
- Sources:
  <https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html>
  and <https://doc.rust-lang.org/rustdoc/command-line-arguments.html>
- Version: stable documentation accessed 2026-09-01; rustdoc 1.98.0
- Informed: rustdoc tests fenced Rust examples, including expected compile
  failures, and supports Markdown inputs, explicit editions, and extern paths.
- Local treatment: use one separately invoked, executable Markdown experiment
  for ADR-0018. Review negative compiler diagnostics as well as test results;
  any compilation error alone is insufficient evidence of the intended borrow
  rejection. Do not count these probes as production integration tests.

## SRC-RUST-CARGO — Cargo workspaces

- Title: Workspaces — The Cargo Book
- Organisation: The Rust Project
- Source: <https://doc.rust-lang.org/cargo/reference/workspaces.html>
- Version: stable documentation accessed 2026-08-05
- Informed: workspaces share a lockfile and target directory and can centralise
  package metadata and lint declarations; each member must opt into workspace
  lints explicitly.
- Local treatment: use the smallest workspace needed once a crate boundary is
  proven, require each member to inherit workspace lints, and do not create a
  multi-crate topology in this checkpoint.

## SRC-RUST-CARGO-LICENCE — Cargo licence metadata

- Title: The Manifest Format — licence and licence-file fields
- Organisation: The Rust Project
- Source: <https://doc.rust-lang.org/cargo/reference/manifest.html#the-license-and-license-file-fields>
- Version: stable documentation accessed 2026-08-26
- Content/metadata review repeated 2026-09-13; approved expression unchanged.
- Informed: Cargo uses SPDX expressions, and `OR` permits recipients to choose
  either listed licence.
- Local treatment: use `MIT OR Apache-2.0` as the Cargo expression now that the
  holder and files are complete; keep publication disabled as a separate policy.

## SRC-OSI-MIT — The MIT License

- Title: The MIT License
- Organisation: Open Source Initiative
- Source: <https://opensource.org/license/mit>
- Version: SPDX identifier `MIT`, accessed 2026-08-26
- Rechecked 2026-09-13: tracked content agrees allowing wrapping, quote
  typography, and the approved holder substitution; no licence change.
- Informed: permissive use and redistribution terms, required notice retention,
  and warranty/liability disclaimer.
- Local treatment: apply as one recipient-selectable branch of the repository's
  dual licence, using the exact confirmed copyright notice.

## SRC-ASF-APACHE-2.0 — Apache License, Version 2.0

- Title: Apache License, Version 2.0
- Organisation: Apache Software Foundation
- Source: <https://www.apache.org/licenses/LICENSE-2.0.txt>
- Version: Apache License 2.0, January 2004; accessed 2026-08-26
- Rechecked 2026-09-13: terms agree after trimming; the current remote text
  adds one leading newline. Content agreement is not byte identity.
- Informed: copyright and patent grants, redistribution conditions, trademark
  limitation, and warranty/liability disclaimer.
- Local treatment: apply the unmodified terms as one recipient-selectable branch
  of the repository's dual licence.

## SRC-RUST-STYLE — Rust Style Guide

- Title: The Rust Style Guide
- Organisation: The Rust Project
- Source: <https://doc.rust-lang.org/style-guide/>
- Version: stable documentation accessed 2026-08-23
- Informed: default Rust formatting uses a 100-character maximum line width;
  comment-only source lines should use the smaller of an 80-character limit or
  the enclosing maximum; rustfmt follows this guide but does not make every
  project-specific source-quality decision.
- Local treatment: adopt stable 100-column formatting and an 80-column
  comment-prose review default; adapt physical-line enforcement to review
  because URLs, literals, macros, and generated material require explicit
  policy rather than a blanket textual rule.

## SRC-RUSTFMT-CONFIG — rustfmt configuration

- Title: Configuring Rustfmt
- Organisation: The Rust Project
- Source: <https://rust-lang.github.io/rustfmt/>
- Version: rustfmt 1.9.0-stable, used and accessed 2026-08-23
- Informed: repository or parent `rustfmt.toml` files configure rustfmt; stable
  options are usable on stable toolchains, while unstable options require a
  nightly toolchain and explicit opt-in.
- Local treatment: adopt only the stable `max_width = 100` option in this
  checkpoint; reject nightly-only formatting options and do not treat rustfmt
  success as proof that every physical line fits the policy.

## SRC-RUST-CLIPPY-LINES — Clippy function-length configuration

- Titles: Clippy lint configuration; `too_many_lines` lint
- Organisation: The Rust Project
- Sources:
  <https://doc.rust-lang.org/clippy/lint_configuration.html#too-many-lines-threshold>
  and
  <https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#too_many_lines>
- Version: Clippy 0.1.96 / Rust 1.96, used and accessed 2026-08-23
- Informed: Clippy exposes a configurable function-line threshold whose default
  is 100 and applies it through the allowed-by-default `too_many_lines` lint.
- Local treatment: adapt the threshold to the locally selected 60-line review
  trigger and deny the individual lint for all targets. Retain narrow reasoned
  expectations for cohesive chronological tests. Reject treating this line
  count as a complexity, correctness, certification, or agency-compliance
  metric.

## SRC-RUST-CARGO-LAYOUT — Cargo package layout

- Title: Package Layout — The Cargo Book
- Organisation: The Rust Project
- Source: <https://doc.rust-lang.org/cargo/guide/project-layout.html>
- Version: stable Cargo documentation accessed 2026-08-23; multi-file example
  placement rechecked 2026-09-09
- Informed: Cargo assigns conventional locations to library, binary, example,
  benchmark, and integration-test targets and documents target/module naming
  conventions.
- Local treatment: adopt the standard single-package layout and the multi-file
  `examples/host-echo/main.rs` target with descriptive `snake_case` modules.
  Retain existing test target names; add no crate solely for mission sharing.

## SRC-RUST-API-GUIDELINES — Rust API naming and documentation guidance

- Titles: Rust API Guidelines — Naming; Documentation
- Organisation: Rust library-team authors and Rust project contributors
- Sources: <https://rust-lang.github.io/api-guidelines/naming.html> and
  <https://rust-lang.github.io/api-guidelines/documentation.html>
- Version: public guidelines accessed 2026-08-23
- Informed: conventional casing and names distinguish modules, types, values,
  and constants; public fallible behavior should document error conditions.
- Local treatment: adopt the naming vocabulary and explicit public-behavior
  documentation principles; apply examples and metadata proportionately to
  this unpublished pre-v0.1 crate rather than treating the checklist as a
  mandatory lint group.

## SRC-JPL-POWER-TEN — The Power of Ten

- Title: The Power of Ten — Rules for Developing Safety Critical Code
- Author: Gerard J. Holzmann, NASA/JPL Laboratory for Reliable Software
- Source: <https://spinroot.com/gerard/pdf/P10.pdf>
- Version: IEEE Computer, June 2006; public author copy accessed 2026-08-23
- Informed: the paper's fourth rule uses one printed page, typically about 60 C
  lines, as a function-size bound intended to improve unit-level understanding
  and analysis; the paper explicitly describes rules primarily targeting C and
  safety-critical software.
- Local treatment: adapt 60 Clippy-counted lines as a review threshold for this
  experimental Rust repository. Reject direct applicability, a universal NASA
  mandate, line compression, artificial helper extraction, and any claim of
  JPL or NASA compliance.

## SRC-NASA-SOURCE-QUALITY — NASA coding and assurance guidance

- Titles: NPR 7150.2D — NASA Software Engineering Requirements; SWE-061 —
  Coding Standards; NASA-STD-8739.8B — Software Assurance and Software Safety
  Standard
- Organisation: NASA
- Sources: <https://swehb.nasa.gov/spaces/SITE/pages/123601159/NPR+7150.2D>,
  <https://swehb.nasa.gov/spaces/7150/pages/16450283/SWE-061+-+Coding+Standards>,
  and <https://standards.nasa.gov/standard/NASA/NASA-STD-87398>
- Versions: NPR 7150.2D; NASA-STD-8739.8B dated 2022-09-08; public pages
  accessed 2026-08-23
- Informed: NASA projects select, define, follow, and assess project coding
  methods and standards; official guidance discusses structure, module size,
  formatting, naming, comments, reviews, and static-analysis evidence.
- Local treatment: adopt the governance principles of an explicit local
  standard, tool-supported checks, review, and recorded evidence. Reject NASA
  applicability, assurance, endorsement, certification, and transplantation of
  language- or classification-specific requirements into this Rust experiment.

## SRC-ECSS-SOFTWARE-QUALITY — ECSS software engineering and assurance

- Titles: ECSS-E-ST-40C Rev.1 — Software; ECSS-Q-ST-80C Rev.2 — Software
  product assurance
- Organisation: European Cooperation for Space Standardization
- Sources:
  <https://ecss.nl/standard/ecss-e-st-40c-rev-1-software-30-april-2025/> and
  <https://ecss.nl/standard/ecss-q-st-80c-rev-2-software-product-assurance-30-april-2025/>
- Version: both dated 2025-04-30 and accessed 2026-08-23; each supersedes its
  preceding revision
- Informed: the standards cover software engineering and product assurance
  across the lifecycle and explicitly provide for tailoring to project
  characteristics and constraints.
- Local treatment: adapt lifecycle-wide review, verification, traceability, and
  project-tailoring principles. Reject applicability to this non-operational
  experiment, ECSS compliance claims, and any implication that ECSS prescribes
  this repository's Rust layout or 60-line threshold.

## SRC-JAXA-SOFTWARE — JAXA Software Development Standard

- Title: JERG-0-049D (E) — Software Development Standard
- Organisation: Japan Aerospace Exploration Agency
- Source: <https://sma.jaxa.jp/TechDoc/Docs/E_JAXA-JERG-0-049D.pdf>
- Version: JERG-0-049D English translation, 2023-03-30; accessed 2026-08-23
- Informed: section 5.3.8 calls for project-defined coding standards, source
  review, static analysis, recorded unit-test results, and module cyclomatic-
  complexity criteria within the standard's project classification scheme.
- Local treatment: adapt explicit coding rules, review, static analysis, and
  recorded evidence. Reject JAXA applicability or compliance and do not import
  its project-class thresholds or substitute Clippy's cognitive-complexity lint
  for a validated cyclomatic-complexity measure.

## SRC-AUS-SPACE-SOFTWARE — Australian public software guidance boundary

- Titles: Software developers and engineers; Australian endorsement of ECSS
  recommendations
- Organisation: Australian Space Agency
- Sources: <https://www.space.gov.au/software-developers-and-engineers> and
  <https://www.space.gov.au/news-and-media/new-recommendations-to-boost-global-space-opportunities-for-australia>
- Version: public pages accessed 2026-08-23
- Informed: the careers page describes software design, programming, testing,
  implementation, and maintenance; the later public notice describes Australian
  endorsement of ECSS recommendations. Neither page prescribes Rust naming,
  module layout, or a function-size threshold.
- Local treatment: record that the bounded public search found no independent
  Australian Space Agency code-style standard applicable to this repository.
  Do not invent one or imply Australian certification; evaluate the cited ECSS
  sources on their own terms.

## SRC-RFF-MESSAGE-FAILURE — Existing owner and diagnostic contracts

- Titles: ADR-0012 application dispatch; ADR-0016 returned-work events;
  ADR-0020 messaging-owned work failure events; current implementation
- Organisation: Rust Flight Framework, Daniel Smith; Codex implementation
- Sources: [ADR-0012](../adr/0012-application-message-dispatch.md),
  [ADR-0016](../adr/0016-returned-work-failure-events.md),
  [ADR-0020](../adr/0020-messaging-work-failure-events.md),
  [messaging owner](../../src/messaging_runtime.rs) and
  [event integration](../../src/runtime_events.rs)
- Version: input `151511aec980dffe41dc25ab5d406798437459ee`, inspected
  2026-11-24. Repository contracts are authoritative for local behavior.
- Informed: dispatch excludes the in-flight message from clearing, retains
  peer effects and clears accepted self-publications on returned failure.
  Existing work reporting preserves original errors and reports only after
  owner cleanup, with one injected timestamp and explicit FIFO saturation.
- Local treatment: extend that established opt-in policy to message errors
  under ADR-0045 with a distinct error wrapper and shared private event
  construction. Compare host construction, unconditional reporting, error
  translation and a generic callback abstraction. No external code or cFS
  behavior is imported, and no external research uncertainty is assumed.

## SRC-RUST-OWNED-OUTPUT — Moving a non-Copy optional record

- Titles: Cell and Option — Rust standard library documentation
- Organisation: The Rust Project
- Sources: <https://doc.rust-lang.org/std/cell/struct.Cell.html> and
  <https://doc.rust-lang.org/std/option/enum.Option.html>
- Version: stable 1.100.0 documentation accessed 2026-11-23; local execution
  uses rustc 1.98.0. These are language/library facts, not agency requirements.
- Informed: Cell::take moves a value and leaves its Default; it does not
  require Copy. Option supplies an empty default without requiring its value
  to implement Default. Cell::get_mut supports exclusive callback staging.
- Local treatment: adopt application-owned Cell storage and an explicit
  mission take method in ADR-0044. Compare RefCell, external borrowed slots
  and a new framework accessor/service; the selected consumer needs none of
  those additions. Keep the record and both local slots fixed-size. The
  definite-rejection sink contract is project policy, not a Rust guarantee
  about external delivery. No source code is reused.

## SRC-RUST-SHARED-INSPECTION — Shared borrowing and interior mutation

- Titles: References and Borrowing — The Rust Programming Language;
  Interior mutability — The Rust Reference
- Organisation: The Rust Project
- Sources:
  <https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html> and
  <https://doc.rust-lang.org/reference/interior-mutability.html>
- Version: public language guidance accessed 2026-11-22; local probes use
  rustc 1.98.0. These are language explanations, not agency requirements.
- Informed: shared borrows do not grant ordinary mutable access; a shared
  borrow used after an intervening mutable owner operation conflicts with
  that operation. Shared references can still support interior mutation.
- Local treatment: adopt shared application lookup for host observations
  under ADR-0043, with negative probes and positive counterparts. Explicitly
  retain application-defined shared-reference effects. Reject treating a
  shared borrow as arbitrary-code containment or permission for mutable
  application access. No source code is reused.

## SRC-RUST-VEC-RESERVATION — Fallible lifecycle record reservation

- Title: `Vec::try_reserve_exact` — Rust standard library
- Organisation: The Rust Project
- Source: <https://doc.rust-lang.org/1.98.0/std/vec/struct.Vec.html#method.try_reserve_exact>
- Version: Rust 1.98.0 documentation, accessed 2026-09-21
- Informed: reservation can return capacity-overflow or allocator failure;
  successful allocator capacity may exceed the requested count.
- Local treatment: retain explicit logical lifecycle/runtime record limits and
  typed errors that preserve the requested count. Add deterministic
  impossible-capacity regressions for both public constructors. Do not treat
  these as heap-exhaustion injection, allocation accounting, or an identity
  policy change.

## SRC-RUST-DEQUE-RESERVATION — Fallible inbox and event reservation

- Title: VecDeque::try_reserve_exact — Rust standard library
- Organisation: The Rust Project
- Source: <https://doc.rust-lang.org/std/collections/struct.VecDeque.html#method.try_reserve_exact>
- Version: Rust 1.98.1 documentation, accessed 2026-09-14 and rechecked
  2026-09-20 for event storage; local tests use 1.98.0
- Informed: reservation can return capacity-overflow or allocator failure;
  successful allocator capacity need not equal the requested logical limit.
- Local treatment: retain explicit logical inbox limits and typed reservation
  errors. Adopt deterministic oversized-capacity regression inputs through the
  standalone bus and runtime owner. Do not treat these as injected allocator
  exhaustion, whole-process memory bounds, or deallocation instrumentation.
  The same distinction applies to the event queue's nonzero-sized records:
  retain its explicit record limit and test exact impossible-capacity rejection
  without adopting an allocator-injection mechanism or changing the API.

## SRC-RFF-STOP-FAILURE — Existing shutdown and diagnostic contracts

- Titles: ADR-0007 owned stop; ADR-0011 lifecycle-aware messaging;
  ADR-0016/0020 work events; ADR-0045 message events; stop-failure consumer
- Organisation: Rust Flight Framework, Daniel Smith; Codex implementation
- Sources: [ADR-0007](../adr/0007-operation-specific-owned-stop-boundary.md),
  [ADR-0011](../adr/0011-runtime-owned-message-availability.md),
  [ADR-0016](../adr/0016-returned-work-failure-events.md),
  [ADR-0020](../adr/0020-messaging-work-failure-events.md),
  [ADR-0045](../adr/0045-message-dispatch-failure-events.md),
  [stop consumer](../../tests/messaging_stop_failure.rs),
  [runtime](../../src/runtime.rs) and
  [messaging owner](../../src/messaging_runtime.rs)
- Version: input `8fca981837327828b3caf6245984f5fa639e4fd6`, inspected
  2026-11-26. These project contracts govern local behavior.
- Informed: stop success and returned failure clear the selected inbox;
  lifecycle rejection does not. Existing work/message reporting happens
  after owner commitment/cleanup, preserves original errors and exposes
  exact bounded admission outcomes.
- Local treatment: adopt the same opt-in policy for returned stop failures
  under ADR-0046. Preserve operation-specific errors and success types.
  Compare host construction, a broader lifecycle family, always-on events
  and generic error translation. No external code, cFS behavior or uncertain
  language/tooling assumption is imported.

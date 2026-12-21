# Repository guidance

## Product direction and autonomous progression

Build Rust Flight Framework into a practical, reusable Rust library that other
developers can integrate into real projects. Its current experimental maturity
describes available evidence; an experiment or sample alone is not the product
goal. Prioritise usable APIs, clear integration/error/resource documentation,
realistic examples and verification through downstream public-API use.

The user's 2026-10-19 direction in
[ADR-0025](docs/adr/0025-practical-library-development.md) makes v0.1 a verified
baseline, not a scope ceiling. Research, select and implement justified later
milestones autonomously. Ordinary API, service, adapter and architecture evolution
does not need renewed permission merely because it exceeds v0.1. Define the
consumer need, compare consequential alternatives, update requirements/ADRs and
traceability, and complete one coherent verified increment at a time. Balance
hardening with functionality and usability; select tests and documentation for
the concrete risk or adoption gap they close.

The separately listed consequential decisions retain their authorization gates.
Practical usefulness does not establish qualification, operational suitability,
compatibility, API stability or permission to release/publish/deploy.

## Scope and safety

The current implementation is an experimental, host-based Rust framework. It is
not flight-qualified, safety-certified, NASA-affiliated, operationally suitable, or
proven to a Technology Readiness Level. Never imply compatibility with cFS,
cFE, OSAL, PSP, CCSDS, or an RTOS. Do not claim real-time behavior, fault
tolerance, or determinism without a precise definition and supporting evidence.

Use only public, legally accessible sources. Do not seek or infer restricted,
proprietary, export-controlled, employer-owned, or government-only material.
Study upstream responsibilities and observable behavior; do not mechanically
translate NASA C source.

## Repository layout

- `docs/CHARTER.md`: purpose, boundaries, and success criteria.
- `docs/ARCHITECTURE.md`: current responsibility analysis and proposed shape.
- `docs/REQUIREMENTS.md`: versioned, testable behavioral requirements.
- `docs/ROADMAP.md`: staged delivery sequence.
- `docs/PROJECT_STATE.md`: concise current milestone, evidence, and risks.
- `docs/adr/`: consequential architecture decisions and revisit conditions.
- `docs/research/SOURCES.md`: primary-source provenance and adoption decisions.
- `docs/verification/`: requirement traceability and verification baselines.
- `PLANS.md`: the active or most recently completed bounded work plan.
- `.github/workflows/ci.yml`: separate Windows host jobs for the current stable
  baseline and Rust 1.98.0 functional checks; their commands and hosted-evidence
  boundary are recorded in `docs/verification/CI_BASELINE.md`.
- `src/`: the single unpublished library package; currently logical lifecycle
  records, a synchronous start/work/stop/in-place-restart owned runtime, a
  constructor-owned optional bounded configuration table with immutable
  work/message visibility,
  bounded message-routing core, lifecycle-aware ownership of one inbox per
  application, caller-selected one-message application dispatch, and a
  standalone bounded structured-event queue, an injected manual clock, and a
  finite caller-driven one-shot work schedule, plus direct and messaging-owned
  ordinary-work failure-event integration that borrows the clock and event
  queue, reporting after owner-specific lifecycle commitment and inbox cleanup.
  Opt-in message-dispatch failure reporting delegates through that owner
  before attempting its event and retains the exact message error/clear count.
  Direct and messaging-owned schedules share one private clock/consumption
  decision and delegate ordinary work through their respective owners.
  `src/scheduling/periodic.rs` owns one inline host-polled recurring release
  cursor; it supplies items without invoking or wrapping either work owner.
- `tests/`: public-API lifecycle, runtime, routing, runtime-messaging and
  finite standalone publication/dequeue reference-model sequence tests; a
  reduced runtime-owned publication/stop/restart history model with passive
  final-dispatch observations; separate reduced ordinary-work and message-
  callback failure models with both fault roles, selected clearing and peer
  retention; a reduced messaging-owned one-shot schedule model combines manual
  time, publication, final item consumption and returned-work failure.
  Integration tests also cover application dispatch, event queues,
  manual clocks and scheduled work, including ordinary-work event
  reporting, exact inbox clearing, event saturation, and messaging-owned
  one-shot schedule consumption with preserved peer queues,
  plus standalone and runtime-integrated configuration validation, revision,
  visibility, retention, and consume-once rollback tests; a separate finite
  standalone configuration history model composes accepted/rejected replacement
  and consume-once rollback without reproducing the table's storage layout.
  A separate direct-runtime history model composes configuration changes,
  ordinary-work observations, selected stop/restart and returned-work failure,
  with a healthy peer observing retained configuration lineage.
  A separate finite standalone event history model checks mixed emission,
  rejection and dequeue histories with an accepted-record ledger and cursor.
  A separate direct-runtime event history model composes two distinct returned
  work failures, healthy peer work, advancing time, event dequeue and explicit
  rejected-event retry using symbolic records and independent failure history.
  A separate messaging-owned event history model joins publication, selected
  work failure, peer work/dispatch, time, event dequeue and explicit retry with
  independent message and event acceptance histories.
- `examples/host-echo/`: a private multi-file Cargo command/telemetry example.
  `mission.rs` owns composition/ingress; its `codec.rs` and `applications.rs`
  children own validation and application/output behavior. `work.rs` owns
  bounded configuration observations and cooperative fault injection.
  `sample.rs` owns the fixed combined scenario and report; `main.rs` prints
  diagnostics outside callbacks. `tests/host_sample.rs` loads the exact mission
  and driver source to verify lifecycle, time, configuration, and fault traces.
  The adapter integration
  target `tests/host_adapters.rs` loads that same mission through one explicit
  `#[path]`; explicit child paths keep both target forms identical, avoiding
  copied adapters or new library exports.
- `examples/quickstart.rs`: one independently authored public-API consumer.
  Its `test = true` target executes behavioral tests in the workspace baseline;
  `docs/GETTING_STARTED.md` shows the same source as an independent path-dependent
  Cargo binary. Temporary consumer verification adds no maintained crate.
- `examples/composition.rs`: a second public-only consumer with two independently
  implemented application types, mission enum delegation and typed message-error
  mapping. Its test-enabled target and independent-package verification retain
  the same ownership and evidence boundary as the quickstart. The optional
  `--burst` host chooses one callback or an explicit output drain per turn.
  The same loop accepts `--commands` percentages and checks `is_inbox_full`
  before advancing the argument iterator.
- `examples/work_output.rs`: a public-only configured ordinary-work producer
  with a capacity-one pending slot and explicit host transfer to one subscriber.
  Its test-enabled target and independent-package recipe verify this mission
  policy, including saturation retry and bounded recurring host turns that gate
  work/dispatch on downstream capacity; it adds no ordinary-work service context.
- `tests/work_fanout.rs`: public-only ordinary-work output consumer with one
  application-owned non-Copy record, one host fan-out slot and two fixed
  acceptance flags. A separate turn returns incomplete output only when
  every unaccepted target has failed. Its guide checks identical independent source.
  Acceptance survives later selected cleanup and proves enqueue only.
- `tests/work_identity.rs`: public-only diagnostic consumer and context-identity
  integration evidence across every ordinary-work entry path. Its guide verifies
  identical tests in an independent Cargo package without another example target.
- `tests/application_inspection.rs`: public-only host observations of plain
  runtime-owned fields across lifecycle, work, dispatch and selected failure.
  Its guide verifies identical tests in an independent package; shared lookup
  exposes no mutable owner, while application-defined shared effects remain.
- `tests/inbox_inspection.rs` uses the oldest queued sample to gate recorder
  dispatch on one of two output slots. It checks shared inspection on the
  standalone bus and messaging owner, including callback publication and
  lifecycle cleanup. A queued relay waits for recorder startup, restart or
  inbox space. A failed recorder leaves the input for explicit disposition.
  The guide verifies identical source independently.
- `tests/message_configuration.rs`: public-only command-limit consumer that
  reads the validated configuration active at dispatch through the existing
  message context. Its independent-package guide checks identical source,
  revision lineage, publication and failure cleanup without an application cache.
- `tests/configuration_inspection.rs`: public-only host configuration consumer
  through both runtime owners. Its independent-package guide verifies snapshot
  lineage and callback-free inspection without exposing the table or validator.
- `tests/conditional_configuration.rs`: public-only serial request consumer
  that captures a dispatch-time acceptance revision and compares it immediately
  before explicit host replacement. Its independent-package guide verifies
  typed conflicts and deliberate acceptance after rollback to the expected
  snapshot. It preserves the unconditional configuration-command example.
- `tests/configuration_result_output.rs`: public-only serial host retaining one
  typed configuration result, fixed rendered line, writer and accepted-byte
  cursor across explicit output turns. Its independent-package guide verifies
  identical source, gated dispatch/activation and healthy-peer progress.
- `tests/start_failure_events.rs`: public-only opt-in startup diagnostics and
  partial-start cleanup composition. Its guide verifies identical source in an
  independent package; the original startup/cleanup example remains unchanged.
- `tests/stop_failure_events.rs`: public-only opt-in shutdown diagnostics
  through both runtime owners. Its independent-package guide checks preserved
  success/error types, exact selected cleanup, no-event paths, peer progress
  and explicit event saturation/retry.
- `tests/message_dispatch_events.rs`: public-only opt-in message-failure
  diagnostic consumer. Its independent-package guide checks exact original
  errors, selected cleanup, peer effects, no-event paths and bounded retry.
- `examples/owned_output.rs`: public-only application-owned non-Copy output
  handoff using an application-defined shared take method, one retained host
  slot and a typed whole-record sink. Its test-enabled target and independent
  binary recipe retain the same public-API evidence boundary.
- `tests/periodic_work.rs`: public-only repeated-work consumer and release-policy
  evidence. Its guide verifies identical tests in an independent Cargo package;
  host delegation preserves each existing owner's lifecycle and cleanup boundary.
- `tests/schedule_inspection.rs`: public-only finite agenda observations and
  bounded output deferral before execution. Its guide verifies identical tests
  independently, preserving both owners' consumption and cleanup contracts.
- `tests/schedule_release.rs`: public-only finite release and diagnostic
  composition. Its guide verifies identical independent source, final release,
  selected cleanup, bounded rejected-event retention and healthy-peer progress.
- `tests/schedule_disposal.rs`: public-only one-head-per-turn disposal after
  selected failure. Its guide verifies identical independent source, shared
  cursor consumption, retained peer due times and exact messaging cleanup/FIFO.
- `examples/periodic_peer.rs`: public-only direct-runtime example with three
  caller-selected periodic cursors and a shared capacity-one event queue.
  The host disables failed cursors and continues healthy peer work. Two
  inline slots retain queue-rejected terminal failures in observation order
  for separate explicit retry turns.
  An optional host turn defers enabled samplers before polling until
  retained failures enter the FIFO, while heartbeat work stays selectable.
  Its test-enabled target and guide verify the same source in an independent
  binary.
- `examples/host_clock.rs`: public-only finite host-time polling consumer.
  One HostClock origin feeds one recurring cursor; the host explicitly waits,
  invokes work and stops. Tests inject ManualClock into the same polling turn.
- `examples/startup_cleanup.rs`: public-only fixed three-application startup
  and reverse cleanup policy. It preserves the first start error and every
  bounded stop result while continuing cleanup after returned failures.
  Its test-enabled target and guide verify identical independent source.
- `examples/configuration_input.rs`: public-only finite host-input loader with
  three inline bytes, explicit EOF/overflow detection and mission validation.
  Work observes activation on a separate turn; rollback lineage is retained.
  Its test-enabled target and guide verify identical independent source.
- `tests/selective_publication.rs`: public-only targeted publication and fixed
  two-subscriber retry consumer. Its guide verifies identical tests in an
  independent Cargo package. The acceptance ledger records inbox enqueue only;
  later stop/failure may clear accepted copies without proving processing.
- `tests/event_filter.rs`: public-only optional-diagnostic consumer and explicit
  severity-filter evidence. Its guide verifies identical tests in an independent
  Cargo package; unfiltered emission and failure-event wrappers retain their
  existing contracts.
- `tests/host_progress.rs`: public-only serial hosts that observe fresh samples
  after work and report queue outcomes. The periodic host excludes observed
  downstream deferral from the sample window while retaining the next release.
  It attempts one congestion warning per sustained deferral.
  A separate typed sink turn retains one dequeued diagnostic across rejection.
  The periodic host can re-offer one queue-rejected terminal work event on
  an explicit retry turn.
  The guide verifies identical tests in an independent Cargo package.
- `tests/callback_publication.rs`: public-only application-owned reply/retry
  consumer and message-context selective publication evidence. Its guide uses
  identical tests in an independent Cargo package; host retry commands remain
  explicit. Its Cancel command clears only application-owned pending state;
  enqueue flags do not establish processing or transactionality.
- `examples/event_output.rs`: a public-only host event presenter that owns one
  writer, pending event, fixed rendered line and accepted-byte cursor. Its
  test-enabled target and independent-package recipe verify partial writes,
  explicit errors and host flush without adding a library sink service.
- `tests/correlated_commands.rs`: a separate public-only single-operation
  consumer with matching Cancel/Retry IDs, finite session issuance and explicit
  exhaustion, plus capacity-one typed host command results and gated dispatch.
  Its guide verifies identical source in an independent package;
  the original callback consumer retains its dispatch-time cancellation policy.
- `examples/command_session.rs`: a standalone public-only command session
  joining validated ingress, correlated replies, explicit local-result draining
  and two gated subscriber output slots. Its test-enabled target and independent
  binary recipe verify the same source without importing historical test fixtures.
  One finite reader stages New requests in the saved command slot and pauses
  while it is occupied. Read, admission, dispatch and output use separate turns.
  An optional binary file path selects a serial driver that finishes each
  command's result and both replies before reading again. Normal EOF stops
  applications and flushes; errors tear down without automatic retry.
  An opt-in producer turn composes message-failure reporting with one event
  FIFO slot, one rejected terminal producer event and one diagnostic output.
  Explicit retry, staging and writes preserve bounded ownership while healthy
  subscribers remain selectable; more reporting roles need a new retry bound.
- `examples/configuration_commands.rs`: public-only command-to-configuration
  handoff. The callback stages one application-owned request; an explicit host
  activation turn moves it into one retained typed result. Controller dispatch
  gates on either occupied slot; nonrunning requesters retain their request.
  Its test-enabled target and independent binary recipe verify identical source.
  One optional file path reads exactly three bytes with observed EOF and an
  inline overflow probe before admission; normal file-driver completion stops
  both applications and flushes. Other errors propagate without automatic retry.
- `tools/code_quality.py`: local quality-report entry point; `quality_rust.py`
  owns Rust AST/Lizard measurement and `quality_git.py` owns Git provenance.
  `tools/tests/` holds tool fixtures; hash-pinned developer wheels install only
  under ignored `target/code-quality-python`, outside Cargo dependencies.
- `rustfmt.toml` and `clippy.toml`: stable formatting and selected Clippy
  configuration.
- `Cargo.toml` and `Cargo.lock`: root package/workspace configuration and
  locked dependency graph.
- `LICENSE-MIT` and `LICENSE-APACHE`: recipient-choice dual-licence terms;
  `.gitattributes` preserves their canonical LF bytes on every checkout.

The root contains one unpublished package and workspace. Add another crate only
when a demonstrated boundary cannot remain coherent in the existing package.
Follow standard Cargo placement for libraries, binaries, examples, benchmarks,
and integration tests. Use descriptive `foo.rs` modules with children under
`foo/`; do not introduce a mixed legacy `mod.rs` layout.

## Supported checks

The required baseline is:

```text
cargo fmt --all -- --check
cargo check --workspace --all-targets --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo doc --workspace --all-features --no-deps
git diff --check
```

When changing handwritten Rust or the quality tool, also run the pinned local
report and tool tests from [the quality guide](docs/CODE_QUALITY.md):

```text
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --output target/code-quality --check
```

Inspect function/hotspot/expression CSV and metadata, including advisory signals.
The local gate rejects named-function Lizard cognitive estimates above 15;
it is a locally selected review ceiling, not canonical cognitive complexity.
Other metrics keep their recorded limitations and do not replace source review.
Tool upgrades require fixture/coverage and full-tree revalidation. This tool is
outside the hosted Cargo job until separate CI adoption; do not claim CI ran it.

Run the rustdoc command with `RUSTDOCFLAGS=-D warnings`. In PowerShell, set
`$env:RUSTDOCFLAGS = "-D warnings"` before invoking Cargo. Also verify that
relative Markdown links resolve, inspect changed rendered documents, audit
handwritten Rust physical and comment-only line widths, and review the complete
diff. Document any justified adaptation before treating it as the baseline.
Never report a check as passing unless it completed successfully.

[ADR-0023](docs/adr/0023-host-ci-baseline.md), supplemented by
[ADR-0059](docs/adr/0059-supported-rust-floor.md), configures separate Windows
CI jobs. Current stable retains the complete baseline; Rust 1.98.0 runs locked
all-target/all-feature checking, workspace tests and warnings-denied rustdoc.
Both jobs must pass. Formatting and Clippy remain current stable policy.
Cargo resolving commands add `--locked`; this is also a supported local form
and must fail instead of changing dependency resolution. The stable job
separately runs both focused host tests and the sample. It adds
`git show --format= --check --diff-merges=first-parent HEAD` for committed-tip
whitespace (first-parent merge diff on PRs), with checkout depth two. This
does not inspect every intermediate commit in a multiple-commit push.
Keep source/document/diff review and conditional ADR probes outside these jobs
explicit. When changing the workflow, run `actionlint -color .github/workflows/ci.yml`
with reviewed actionlint 1.7.12 and inspect PowerShell failure propagation.
The [CI baseline](docs/verification/CI_BASELINE.md) records provenance and
hosted acceptance; a local replay does not establish a hosted CI pass.

When changing the host adapters or combined sample, also run
`cargo test --test host_adapters`, `cargo test --test host_sample`, and
`cargo run --example host-echo`. These exercise the exact shared mission/driver
source and the host entry point. The combined sample demonstrates controlled
host behavior; it does not complete CI or a recorded v0.1 review or guarantee
physical delivery.

When changing the quickstart or its setup guidance, also run
`cargo test --locked --example quickstart` and
`cargo run --locked --example quickstart`. Follow the independent-package commands
in [the getting-started guide](docs/GETTING_STARTED.md), then check/lint/test/run
that package and compare its main-source hash with the example. Inspect Cargo
metadata for its independent workspace and sole library path dependency. Record
the external package path and exact commands/results in the focused verification
record. This demonstrates that consumer only, not general adoption or stability.

When changing the composition example or its guidance, likewise run
`cargo test --locked --example composition` and
`cargo run --locked --example composition`, then follow the independent-package
commands in [the composition guide](docs/COMPOSING_APPLICATIONS.md). Check, lint,
test and run that package, inspect metadata and compare source hashes. Record
its path and exact results in the focused composition verification record.
Also run `cargo run --locked --example composition -- --burst` and
`cargo run --locked --example composition -- --commands 9 42 7 100 53 0`.
Compare all three transcripts in both binaries. Check unknown modes, extra
burst arguments, missing values and a malformed fifth percentage. Preserve
the pauses before iterator advancement, direct saturation failures and
the fixed single output subscriber.

When changing the ordinary-work output example or its guidance, run
`cargo test --locked --example work_output` and
`cargo run --locked --example work_output`, then execute the independent-package
recipe in [its guide](docs/ORDINARY_WORK_OUTPUT.md). Check, lint, test and run the
identical source, inspect metadata and compare hashes. Record the package path
and exact results in the focused work-output record. Its explicit retry policy
requires exactly one subscriber and does not support partial fan-out retries.

When changing work-output fan-out or its consumer guidance, run
`cargo test --locked --test work_fanout` and follow the independent-package
recipe in [the guide](docs/WORK_OUTPUT_FANOUT.md). Check, lint and test identical
source; inspect metadata, exact bytes and SHA256. Record actual results in
[the focused review](docs/verification/WORK_OUTPUT_FANOUT_REVIEW.md). Never
reset an accepted flag after selected cleanup; it records enqueue history,
not subscriber processing or delivery.

When changing ordinary-work identity or its consumer guidance, run
`cargo test --locked --test work_identity`, then follow the independent-package
recipe in [the identity guide](docs/APPLICATION_WORK_IDENTITY.md). Check, lint
and test the identical test source; inspect metadata and compare SHA256 hashes.
Record the actual package path and results in the focused identity review.
This verifies the controlled consumer, not general adoption or identity origin.

When changing application inspection or its guidance, run
`cargo test --locked --test application_inspection` and
`cargo test --locked --doc`, then follow the independent-package recipe in
[the inspection guide](docs/APPLICATION_INSPECTION.md). Check, lint and test
identical source; inspect metadata and compare exact bytes/SHA256. Inspect
the negative borrowing diagnostics and compile corrected counterparts as
recorded in the [focused review](docs/verification/APPLICATION_INSPECTION_REVIEW.md).
Shared inspection does not prevent application-defined interior mutation or
provide mutable access, output draining, origin validation or recovery.

When changing inbox inspection or its guidance, run
`cargo test --locked --test inbox_inspection` and `cargo test --locked --doc`.
Check, lint and test identical independent source following the
[guide](docs/INBOX_INSPECTION.md). Inspect metadata, exact bytes and SHA256.
Check both borrow diagnostics and compile corrected counterparts following
the [focused review](docs/verification/INBOX_INSPECTION_REVIEW.md). Preserve
the host-only shared borrow, FIFO order and owner-specific consumption.
Check relay deferral against direct dispatch rejection. The serial host
relies on one selected forward to a distinct subscribed recorder.

For changes to `is_inbox_full`, verify both the inbox and composition
consumers above. Also run `cargo test --locked --lib messaging::tests`
and `cargo test --locked --test message_bus_sequences --test runtime_messaging_sequences`.
Check that inspection and enqueue share the configured limit even with
spare storage. A free slot guarantees neither availability nor acceptance.

When changing start failure events or their guidance, run
`cargo test --locked --test start_failure_events` and the independent-package
recipe in [the guide](docs/START_FAILURE_EVENTS.md). Check, lint and test
identical source; inspect metadata, exact bytes and SHA256. Record results in
[the focused review](docs/verification/START_FAILURE_EVENTS_REVIEW.md). Review
owner commitment and selected cleanup before the clock call. Preserve ordinary
start/restart and existing reporting/startup-cleanup tests. A start event adds
no compensation, automatic cleanup or recovery; registered inboxes are normally
empty. Additional reporting roles need explicit host retention bounds.

When changing stop failure events or their guidance, run
`cargo test --locked --test stop_failure_events` and the independent-package
recipe in [the guide](docs/STOP_FAILURE_EVENTS.md). Check, lint and test identical
source; inspect metadata and compare bytes/SHA256. Record actual results in
[the focused review](docs/verification/STOP_FAILURE_EVENTS_REVIEW.md). Review
owner cleanup before the injected clock call and preserve ordinary stop, work
and message-event tests. Reporting adds no retry or recovery.

When changing host configuration inspection or its guidance, run
`cargo test --locked --test configuration_inspection` and
`cargo test --locked --doc`. Follow the independent-package recipe in
[the guide](docs/HOST_CONFIGURATION.md), checking/linting/testing identical
source and inspecting metadata, exact bytes and SHA256. Inspect the negative
borrowing diagnostics and compile corrected counterparts as recorded in
[the focused review](docs/verification/HOST_CONFIGURATION_REVIEW.md).
Inspection must not invoke callbacks or validators, consume rollback history
or change inboxes. Acceptance revisions do not detect every intervening change.

When changing message configuration or its guidance, run
`cargo test --locked --test message_configuration` and `cargo test --locked --doc`,
then follow the independent-package recipe in [the guide](docs/MESSAGE_CONFIGURATION.md).
Check, lint and test identical source; inspect metadata, exact bytes and SHA256.
Record actual results in [the focused review](docs/verification/MESSAGE_CONFIGURATION_REVIEW.md).
Review the shared work/dispatch configuration borrow and selected failure cleanup.
Queued commands use dispatch-time policy; no admission-bound revision is implied.

When changing conditional configuration or its consumer guidance, run
`cargo test --locked --test conditional_configuration` and follow the
independent-package recipe in [the guide](docs/CONDITIONAL_CONFIGURATION.md).
Check, lint and test identical source; inspect metadata, exact bytes and SHA256.
Record actual results in [the focused review](docs/verification/CONDITIONAL_CONFIGURATION_REVIEW.md).
The serial host compares and replaces in one exclusive turn. Revision equality
means the expected accepted snapshot is active now; rollback equality is
deliberately accepted and does not prove absence of intervening changes.

When changing retained configuration-result output or its guidance, run
`cargo test --locked --test configuration_result_output`, then follow the
independent-package recipe in [the guide](docs/CONFIGURATION_RESULT_OUTPUT.md).
Check, lint and test identical source; inspect metadata, exact bytes and SHA256.
Record results in [the focused review](docs/verification/CONFIGURATION_RESULT_OUTPUT_REVIEW.md).
Review gates before request taking/validation, one writer call per output turn,
error/cursor retention and separate flush. Acceptance does not prove delivery;
the original configuration-command/file driver's error policy remains unchanged.

When changing message-dispatch failure events or their guidance, run
`cargo test --locked --test message_dispatch_events` and follow the independent
package recipe in [the guide](docs/MESSAGE_FAILURE_EVENTS.md). Check, lint
and test identical source; inspect metadata and compare bytes/SHA256.
Record results in [the focused review](docs/verification/MESSAGE_FAILURE_EVENTS_REVIEW.md).
Review owner cleanup before the injected clock call. Preserve ordinary
dispatch/work-event tests; event reporting adds no rollback or recovery.

When changing the owned-output example or its guidance, run
`cargo test --locked --example owned_output` and
`cargo run --locked --example owned_output`, then follow the independent
binary recipe in [its guide](docs/OWNED_OUTPUT.md). Check, lint, test and run
identical source; inspect metadata, exact bytes/SHA256 and stdout. Record
actual results in [the focused review](docs/verification/OWNED_OUTPUT_REVIEW.md).
The application method performs transfer; shared lookup supplies its borrow.
Definite typed rejection must return the entire record. Sink acceptance
does not establish physical or durable delivery.

When changing finite schedule inspection or its consumer guidance, run
`cargo test --locked --test schedule_inspection`, then follow the independent
package recipe in [the guide](docs/FINITE_SCHEDULE.md). Check, lint and test
identical source; inspect metadata, exact bytes and SHA256. Record the actual
package path/results in [the focused review](docs/verification/FINITE_SCHEDULE_REVIEW.md).
Inspection neither consumes work nor checks due time or lifecycle. Deferring
the head also defers later items in that agenda; retain existing final
consumption and owner-specific cleanup when execution is selected.

When changing finite work release or its consumer guidance, run
`cargo test --locked --test schedule_release`, then follow the independent
package recipe in [the release guide](docs/FINITE_WORK_RELEASE.md). Check, lint
and test identical source; inspect metadata, exact bytes and SHA256. Record
actual results in [the focused review](docs/verification/FINITE_WORK_RELEASE_REVIEW.md).
Release consumes before any host operation. Preserve both existing scheduled
execution paths, final consumption and owner-specific cleanup. Event timestamps
come from a separate failure-reporting observation; release proves no execution.

When changing finite head disposal or its consumer guidance, run
`cargo test --locked --test schedule_disposal`, then follow the independent
package recipe in [the disposal guide](docs/FINITE_WORK_DISPOSAL.md). Check,
lint and test identical source; inspect metadata, exact bytes and SHA256.
Compile/run the complete guide fragment. Record actual results in
[the focused review](docs/verification/FINITE_WORK_DISPOSAL_REVIEW.md).
Disposal consumes one pending head regardless of due time. It neither retracts
released work nor reclaims agenda storage; peer due times remain unchanged.

When changing periodic releases or their consumer guidance, run
`cargo test --locked --test periodic_work`, then follow the independent-package
recipe in [the periodic-work guide](docs/PERIODIC_WORK.md). Check, lint and test
the identical test source, inspect metadata and compare SHA256 hashes. Record
the actual package path/results in the focused periodic-work review. A released
item is not evidence that the host invoked or completed its callback.

When changing the periodic peer example or its guidance, run
`cargo test --locked --example periodic_peer` and
`cargo run --locked --example periodic_peer`. Follow the independent
binary recipe in [its guide](docs/PERIODIC_PEER.md). Check, lint, test and run
identical source. Inspect metadata, byte equality and SHA256, and record the
actual results in the [focused review](docs/verification/PERIODIC_PEER_REVIEW.md).

When changing HostClock or its consumer guidance, run
`cargo test --locked --lib clock::tests`,
`cargo test --locked --example host_clock` and
`cargo run --locked --example host_clock`. Follow the independent binary
recipe in [the guide](docs/HOST_CLOCK.md), checking/linting/testing/running
identical source and inspecting metadata, bytes and SHA256. Record actual
results in [the focused review](docs/verification/HOST_CLOCK_REVIEW.md).
Live counts may vary; verify output shape and finite invocation bounds without
sleep thresholds. Same-origin and platform timing limits remain caller concerns.

When changing startup/cleanup or its consumer guidance, run
`cargo test --locked --example startup_cleanup` and
`cargo run --locked --example startup_cleanup`. Follow the independent binary
recipe in [the guide](docs/STARTUP_CLEANUP.md), checking/linting/testing/running
identical source and inspecting metadata, bytes, SHA256 and stdout. Record
actual results in [the focused review](docs/verification/STARTUP_CLEANUP_REVIEW.md).
Only successful starts enter the reverse cleanup prefix. Retain every stop
result and continue after failure. Callback success does not prove application
resource cleanup; a failed start can retain effects and is terminal Failed.

When changing configuration input or its guidance, run
`cargo test --locked --example configuration_input` and
`cargo run --locked --example configuration_input`. Follow the independent
binary recipe in [the guide](docs/CONFIGURATION_INPUT.md), checking/linting/
testing/running identical source and inspecting metadata, exact bytes/SHA256
and stdout. Exercise the same loader with a real host file. Record actual
results in [the focused review](docs/verification/CONFIGURATION_INPUT_REVIEW.md).
Require observed EOF before activation; do not confuse a length limit with
EOF. Input errors abandon the candidate; retry needs a fresh/reset source.
Bounded read calls do not prove deadlines or an atomic filesystem snapshot.

When changing command-driven configuration or its consumer guidance, run
`cargo test --locked --example configuration_commands` and
`cargo run --locked --example configuration_commands`. Follow the independent
binary recipe in [the guide](docs/CONFIGURATION_COMMANDS.md), checking/linting/
testing/running identical source and inspecting metadata, exact bytes/SHA256
and stdout. Record results in [the focused review](docs/verification/CONFIGURATION_COMMANDS_REVIEW.md).
Preserve both local gates and retain requests on lifecycle deferral. Local
activation results do not establish command authentication, deduplication,
remote acknowledgement or durable activation.
For file-input changes, exercise accepted, schema/range-rejected, empty,
truncated, oversized, missing-file and extra-argument cases in both binaries.
Inspect fault-reader count/source tests, observed EOF and normal stop/flush;
input errors must precede admission. Preserve the default transcript.

When changing selective publication or its consumer guidance, run
`cargo test --locked --test selective_publication`, then follow the independent
package recipe in [the selective-publication guide](docs/SELECTIVE_PUBLICATION.md).
Check, lint and test identical test source; inspect metadata and SHA256 hashes.
Record the actual package path and results in the focused review. Targeted
publication respects subscriptions; acceptance does not guarantee processing,
retention after stop/failure or duplicate suppression on repeated calls.

When changing event filtering or its consumer guidance, run
`cargo test --locked --test event_filter`, then follow the independent-package
recipe in [the filtering guide](docs/EVENT_FILTERING.md). Check, lint and test the
identical test source; inspect metadata and compare SHA256 hashes. Record the
actual package path and results in the focused filtering review. Filtering is
optional admission policy, not reserved capacity or guaranteed event delivery.

When changing the host progress consumer or its guidance, run
`cargo test --locked --test host_progress` and the independent-package recipe
in [its guide](docs/HOST_PROGRESS.md). Check, lint and test identical source.
Inspect metadata, SHA256 and bytes and record actual results in the
[focused review](docs/verification/HOST_PROGRESS_REVIEW.md). The observation
step requires the selected callback to return.

When changing callback selective publication or its guidance, run
`cargo test --locked --test callback_publication`, then follow the independent
package recipe in [its guide](docs/CALLBACK_PUBLICATION.md). Check, lint and test
identical source, inspect metadata and compare SHA256 hashes. Record the actual
package path/results in the focused review. Acceptance is enqueue only; callback
failure clears selected queued copies while accepted peer effects remain.
For consumer cancellation changes, also record results in the
[cancellation review](docs/verification/CALLBACK_CANCELLATION_REVIEW.md).
Cancel uses ordinary command admission/dispatch and cannot retract accepted copies.

When changing correlated operation control or its consumer guidance, run
`cargo test --locked --test correlated_commands`, then follow the independent
package recipe in [the correlation guide](docs/CORRELATED_COMMANDS.md). Check,
lint and test identical source; inspect metadata and compare SHA256 and bytes.
Record the actual package path and results in the focused correlation review.
For host command-result changes, also record results in
[the result review](docs/verification/COMMAND_RESULTS_REVIEW.md). Preserve the
original seven histories, gate producer dispatch until the host drains its one
result slot and keep enqueue snapshots distinct from subscriber processing.
Keep the one host issuer across producer restart and reject exhaustion without
wrapping; IDs supply session correlation, not authentication, acknowledgement,
duplicate suppression or identity after issuer reset.

When changing the command-session example or its guidance, run
`cargo test --locked --example command_session` and
`cargo run --locked --example command_session`, then execute the independent
binary recipe in [its guide](docs/COMMAND_SESSION.md). Check, lint, test and run
identical source; inspect metadata and compare exact bytes/SHA256. Record the
actual package path/results in [the focused review](docs/verification/COMMAND_SESSION_REVIEW.md).
Compare the unchanged default transcript and actual valid, empty, malformed,
truncated and exhausted-ID files through both binaries. File mode fails on the
first error; normal EOF stops all applications and explicitly flushes output.
Keep existing callback/correlated consumer sources unchanged. Serial host turns
gate on occupied local slots; command results, subscriber processing and host
printing remain separate evidence, with no reliable transport or durability claim.

When changing the event-output example or its guidance, run
`cargo test --locked --example event_output` and
`cargo run --locked --example event_output`, then execute the independent-package
recipe in [the event-output guide](docs/EVENT_OUTPUT.md). Check, lint, test and
run the identical source; inspect metadata and compare SHA256 hashes. Record
the actual package path and results in the focused event-output review. Writer
acceptance and explicit flush do not establish physical or durable delivery.

When changing ADR-0018 or its borrowing experiment, also run the explicit
build and standalone Markdown `rustdoc --test` commands in
[the experiment](docs/verification/CONFIGURATION_CONTEXT_EXPERIMENT.md).
Cargo does not discover these probes; they are design evidence, not runtime
integration tests. Inspect negative diagnostics and source form separately.

When changing ADR-0019 or its mailbox experiment, also run the explicit build,
standalone Markdown `rustdoc --test`, and extracted-source rustfmt/Clippy
commands in [the experiment](docs/verification/HOST_MAILBOX_EXPERIMENT.md).
Cargo does not discover this probe; it demonstrates borrowed host-output
ownership and saturation, not a complete command/telemetry adapter pair.

The source-quality policy was established with rustc/cargo 1.96.1, rustfmt
1.9.0-stable, and Clippy 0.1.96. A whole-tree re-audit passed on 2026-08-26 with
rustc/cargo 1.98.0, rustfmt 1.9.0-stable, and Clippy 0.1.98. Those observations
originally recorded evidence without selecting a minimum supported Rust version.
[ADR-0059](docs/adr/0059-supported-rust-floor.md) now selects Rust 1.98 as the
supported floor, checks 1.98.0 and current stable on Windows, and retains current
stable formatting/Clippy policy. It adds no repository toolchain pin. Re-audit
the configuration and whole tree when the active toolchain changes.

The 2026-09-12 hosted run passes the all-target baseline on rustc/cargo 1.98.1,
rustfmt 1.9.0-stable, and Clippy 0.1.98. The companion whole-tree source review
finds no width or policy changes; exact evidence is in the CI baseline.

The 2026-10-03 hosted checkpoint passes on rustc/cargo 1.99.0, rustfmt
1.10.0-stable, and Clippy 0.1.99. The required configuration and whole-tree
re-audit retains the same policy without source or waiver changes; exact
revision, runner, and review evidence are in the CI baseline. Local checks
remain on rustc/cargo 1.98.0 and do not claim a local 1.99.0 execution.

The 2026-10-17 hosted checkpoint passes on rustc/cargo 1.99.1, rustfmt
1.10.0-stable, and Clippy 0.1.99. The required configuration and whole-tree
re-audit retains the same policy without source or waiver changes; exact
revision, updated runner image, and review evidence are in the CI baseline.
Local checks remain on 1.98.0 and do not claim local 1.99.1 execution.

The 2026-11-29 hosted checkpoint passes on rustc/cargo 1.100.1,
rustfmt 1.11.0-stable and Clippy 0.1.100. The required configuration and
whole-tree re-audit retains the same policy, source and three fulfilled
expectations without changes. Exact compiler, runner, revision and review
evidence are in the [CI baseline](docs/verification/CI_BASELINE.md). Local
checks remain on 1.98.0 and do not claim a local 1.100.1 execution.

## Engineering conventions

- Use stable Rust and safe Rust. Ordinary crates should forbid unsafe code.
- Keep public APIs small; model states and expected failures explicitly.
- Do not panic for expected library or runtime failures.
- Avoid global mutable state, hidden threads, hidden executors, and unbounded
  resource growth.
- Give operational queues finite capacity and specified full/disconnect policy.
- Inject time and external effects so tests can control them.
- Keep protocol parsing outside business logic and validate external input.
- Add dependencies only for a recorded need; review licences and enabled
  features before committing them.
- Treat deterministic tests as repeatability under controlled inputs, not as a
  real-time or scheduling guarantee.
- Explain invariants and reasoning in comments rather than restating syntax.

## Source form and organization

Stable rustfmt owns ordinary formatting, with `max_width = 100`. Comment-only
prose should normally fit within 80 columns. Rustfmt does not prove that every
comment, URL, literal, macro, generated line, or physical source line fits a
limit, so reviewers must inspect those cases until a narrowly designed checker
is separately adopted.

Functions and methods should normally contain at most 60 Clippy-counted lines.
The workspace denies `clippy::too_many_lines` at the threshold configured in
`clippy.toml` for library, test, example, benchmark, and binary targets. This
is a review trigger, not an incentive to compress statements or fragment a
cohesive low-complexity flow.

For an intentional exception, prefer an item-level expectation:

```rust
#[expect(
    clippy::too_many_lines,
    reason = "extraction would split one chronological state-machine scenario"
)]
```

The reason must identify the invariant, control-flow, or coupling cost that
makes extraction worse. Review every exception in the diff and keep it close to
the item. Do not raise the global threshold, add crate-wide allows, or create a
mass waiver list. An unfulfilled expectation must remain visible under the
warnings-denied baseline so stale exceptions are retired.

Give each module one coherent responsibility and a small intentional public
surface. Split only on independent reasons to change or independently testable
concepts; do not create shallow forwarding layers, catch-all `utils`,
`common`, `misc`, `helpers`, or `manager` modules, or arbitrary
directories to reduce counts.

Arrange non-trivial modules for progressive reading: module documentation and
invariants; imports and module declarations; constants, identifiers,
configuration, data, state, and error types; public traits and entry points;
core implementations; private helpers; tests. Keep a private helper near its
consumer only when that locality is clearer than putting incidental detail
after the main flow.

Use `snake_case` for modules, module files, functions, and variables;
`UpperCamelCase` for types and traits; and `SCREAMING_SNAKE_CASE` for
constants. Prefer names that state domain responsibility, ownership, failure,
blocking, units, or bounds accurately. Avoid vague verbs, unexplained
abbreviations, boolean mode flags, deeply nested control flow, hidden side
effects, and mixed abstraction levels.

Document public behavior, invariants, units, bounds, ownership, state
transitions, expected errors, and panic conditions where applicable. Keep unit
tests beside private implementation when they verify local invariants; keep
public-API and multi-service behavior under `tests/`. A chronological or
table-driven test may justify a narrow function-size expectation when helpers
would obscure the state trace.

Generated source must identify its generator and provenance, be reproducible,
and never be hand-edited. A future source-shape checker may exclude generated
files explicitly while compilation and tests continue to cover them.

## Lint and checker baseline policy

Adopt lints individually after a whole-tree audit. This checkpoint selects only
`clippy::too_many_lines` in addition to the existing Rust `unsafe_code`
policy. It does not enable Clippy's pedantic, restriction, or nursery groups.
`missing_errors_doc`, `missing_panics_doc`, `mod_module_files`,
`allow_attributes_without_reason`, and `excessive_nesting` remain candidates
for separate measured increments.

Do not use Clippy's `cognitive_complexity` lint as evidence of cognitive or
cyclomatic complexity. [ADR-0052](docs/adr/0052-measured-rust-source-quality.md)
adopts the separately validated local quality report: explicitly named Lizard
estimates plus Rust AST coverage, parameters and nesting. Retain its metric
limitations and revalidate fixtures/full-tree coverage before tool upgrades.
Keep naming, source ordering, module cohesion and abstraction quality in review;
do not enforce architecture with regular expressions.

A strict physical-line checker, dependency-policy tool, or toolchain pin
requires its own justified baseline and review. ADR-0023 separately records
the adopted CI configuration and its exact-revision hosted evidence. New and
touched code must not worsen known findings while a gate is deferred. Record any
environment-only failure precisely rather than weakening a threshold or hiding
warnings.

## Git expectations

- Autonomous work occurs only on `main`. The user's 2026-10-31 instruction
  replaces the earlier `codex/nightly` development and publication policy.
- Preserve unexpected local changes and generated work; never reset or discard
  them to obtain a clean tree.
- Make small local commits only after the bounded increment is coherent and its
  applicable checks pass.
- The user authorized source publication without per-push human review on
  2026-09-12. After applicable local verification and autonomous source/diff
  review pass, push `main` to the existing `origin` repository
  (`https://github.com/LunaMeerkats/flight-software-framework.git`) using an
  ordinary fast-forward push. The 2026-10-31 branch direction extends this
  standing permission to `main`, including the accumulated verified commits.
- Refresh remote state before pushing; preserve remote changes and stop on
  non-fast-forward rejection. Verify the remote head and inspect hosted CI
  after publication. Local checks permit the first CI-enabling push; a local
  pass never establishes a hosted pass.
- Source publication does not require a human code review or completed v0.1
  release review. Preserve truthful Codex provenance and actual check results;
  standing permission is not evidence that a human reviewed the code.
- Never force-push, tag, release, publish a crate, deploy, or commit secrets.
- Repository content is licensed under `MIT OR Apache-2.0` with the confirmed
  notice `Copyright 2026 Daniel Smith`; do not change the licence or notice
  without explicit human approval.

This standing permission covers source pushes only. Tag, release,
crate-publication, deployment, licence and the specifically listed consequential
decision gates remain. Routine development beyond v0.1 follows ADR-0025.

## Autonomous milestone review authority

On 2026-10-08 the user delegated routine host v0.1 entry-point and architecture
acceptance to autonomous review in
[ADR-0024](docs/adr/0024-autonomous-host-review-authority.md). Do not solicit
routine human acceptance or stop bounded development because a human has not
reviewed it. Perform the actual review, record the exact revision, reviewer,
evidence, findings, and limitations, and continue verified engineering work.

This delegation can satisfy routine host milestone review gates after their
documented review completes. Permission itself does not complete a review or
establish human-reviewed status. Preserve truthful Codex provenance and the
separate consequential authorization gates recorded in ADR-0024.

ADR-0025 extends routine autonomous engineering and documented milestone review
to the practical-library programme beyond v0.1. Record actual evidence and Codex
review provenance for each later milestone; do not treat direction as completed
review or a blanket approval of the separate consequential decisions.

## Completion

A work item is complete only when one coherent behavior or decision checkpoint
is implemented or recorded, applicable verification has actually passed, the
complete diff and source form are reviewed, traceability and project state are
truthful, and the next run can continue without relying on chat history.

## Prohibited progress substitutes

Do not add empty crates, placeholder modules, generic traits, broad TODO trees,
speculative portability layers, dependencies, suppressions, or checker
exclusions merely to make the repository look active. Do not widen scope into
hardware, no-std, RTOS, broad protocol, or deployment work before the host
framework has a reviewed, verified need.

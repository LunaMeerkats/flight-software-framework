# Public-API quickstart review

Date: **2026-10-20**
Status: **Complete: local consumer/review and exact published checkpoint CI passed**

## Command outcome guidance follow-up — 2026-12-08

The entry guide now links [command outcome policy](../COMMAND_OUTCOMES.md).
Its original strict validation behavior and source are unchanged. Four focused
tests and the seven-line run pass. The fresh identical independent binary at
C:/Users/drrsm/AppData/Local/Temp/rff-quickstart-outcomes-9f9e9fbd8804427c9341b0eda8033fd6
passes locked offline check/Clippy/four tests/run/metadata. Exact source bytes,
SHA256 and stdout agree; its independent workspace and sole path dependency are
recorded with [actual commands and results](COMMAND_OUTCOMES_REVIEW.md#commands-and-results).
This follow-up clarifies policy choice without changing the original evidence.

## Resource guidance follow-up — 2026-12-07

The getting-started guide links the cross-service
[resource reference](../RESOURCE_BOUNDS.md). Quickstart source and behavior are
unchanged. `cargo test --locked --example quickstart` passes four tests and
`cargo run --locked --example quickstart` retains the seven-line stdout.
The identical independent package at
C:/Users/drrsm/AppData/Local/Temp/rff-quickstart-resources-11934031a8a349b68424f25f78ea25b2
passes check/Clippy/four tests/run with locked offline resolution. Exact bytes,
SHA256, stdout and independent metadata match as recorded with the actual
[commands and evidence](RESOURCE_BOUNDS_REVIEW.md#commands-and-results).
The 407-test unchanged-code baseline and eighteen Python tests pass. No new
runtime or resource-measurement claim is introduced; original evidence below
retains its exact historical scope.

## Objective, inputs and decisions

RFF-LIB-REQ-001 revision 1 enables a first downstream developer to compose a
bounded command handler through public APIs. Existing v0.1 requirement meanings
and tests remain unchanged. Clean input is
61e3f0e54509ab4a2f45b94648c83d66e245b233, matching refreshed origin.
Fresh exact input [hosted run 39248169214](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39248169214)
is successful at the logged checkout, job 118045097712, all 20 steps.

Codex root and consumer_assessment inspect README, public API and private sample.
The adoption gap is a small dependency/setup/composition recipe; this consumer
needs no new library service. [ADR-0026](../adr/0026-public-api-quickstart.md)
compares the tested example/external package, a permanent consumer crate, and
ordinary-work service expansion. Current official Cargo dependency/target/test
documentation is consulted; SRC-CARGO-CONSUMER-RECIPE records adoption. No upstream
source code, runtime behavior, new dependency, licence or workflow is changed.

## Implemented behavior and exact source

[quickstart.rs](../../examples/quickstart.rs) defines one independently authored
application borrowing one `Cell<Option<u8>>` host slot. One application/inbox and
one-byte payload have explicit finite limits. Registration precedes inbox
attachment and start. The driver queues 42, observes 43 rejected as InboxFull,
dispatches/drains 42, stops/restarts, then dispatches/drains 7 and stops.
Diagnostics occur outside callbacks. Callback validation/full-output errors are
typed, preserve prior output, and enter terminal Failed under existing contracts.
Setup error causes propagate while the one-shot demo deliberately tears down;
the guide explains ownership recovery available to integrating hosts.

Source Git blob: `985808cda0486af2e4510e29a6b1121d96c7f48f`.
Source SHA256:
`24bf847b2ce906217d37a20ab06dd051decae9caf65cc4fb8a9740ce33049156`.

The manifest sets test=true for this example. Workspace tests execute all three:

- `scenario_retains_older_input_and_reuses_restarted_inbox`
- `malformed_commands_fail_before_output_and_leave_terminal_state`
- `output_saturation_retains_older_value_after_callback_failure`

The last two use a capacity-one inbox and observe zero additional queued discards;
they do not newly establish clearing of multiple retained inputs. Existing tests
retain that separate evidence. The complete seven-line stdout is recorded in the
[getting-started guide](../GETTING_STARTED.md) and matches both executable forms.

## Independent consumer execution

Actual independent root:
`C:/Users/drrsm/AppData/Local/Temp/rff-consumer-16c7f92bc74e4e4494fa112d98a3fc2d`.
The guide's setup is executed using that unused temporary directory rather than
its suggested sibling name. Commands start in the framework checkout, with
$framework set to its absolute path and $consumer set to this external directory:

```powershell
cargo new --bin --edition 2024 --vcs none $consumer
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
Copy-Item -LiteralPath "$framework/examples/quickstart.rs" -Destination "$consumer/src/main.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo run --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
```

All final commands pass; three independent-consumer tests pass. Cargo add creates
its initial lockfile offline. Metadata confirms one external workspace member,
exactly two graph packages, the sole direct dependency pointing at this checkout,
and no library dependencies. SHA256 equality confirms the example and consumer
main source have identical bytes. The external package is generated verification
output, not a new maintained crate. The recipe needs no private sample files.

An initial local orchestration error appended --manifest-path after Clippy's
argument separator, so rustc rejected that option. Correcting option placement
and rerunning passes. This was an invocation error, not a library failure; raw
failed and corrected logs are retained separately.

## Local baseline and autonomous review

Initial locked baseline passes 151 tests. Final required commands are:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
git diff --check
git show --format= --check --diff-merges=first-parent HEAD
cargo test --locked --example quickstart
cargo run --locked --example quickstart
```

Rustdoc runs with RUSTDOCFLAGS=-D warnings. Local Rust/Cargo 1.98.0, rustfmt
1.9.0-stable and Clippy 0.1.98 are unchanged. Final full baseline passes 154
workspace tests; focused quickstart tests pass three and execution matches the
guide. Host sample/adapters, workflow and ADR-0018/0019 probes are unchanged;
their conditional local commands are not triggered. Hosted CI retains its
separately configured host/sample execution.

Codex root reviews full example, setup source/hash/metadata/logs and complete
diff. Independent Codex quickstart_review reviews the full source/design,
requirement, entry points and changed documentation and independently executes
the three focused tests. It accepts the exact source blob above with no blocking
findings. Independent quickstart_review then inspects actual external source
hashes, manifest/lockfile/metadata and raw successful local logs; full changed/new
documents, rendered guide/record and generated crate entry points; final state,
traceability and complete diff. It accepts completed local evidence with no
blocking findings. This is autonomous Codex review under ADR-0025, not human
acceptance.

Whole-tree audit covers 44 Rust files, 17,413 physical and 1,145 comment-only lines,
zero width findings and three unchanged fulfilled expectations. All 409 relative
links and 118 exact test references resolve. All eleven changed rendered Markdown
documents pass full content/headings/code/links/tables/HTML structure inspection;
generated crate documentation carries the recipe and current limits. These are
content/structure reviews, not pixel or human acceptance. The initial render
catches one unquoted generic type parsed as HTML; quoting it fixes the content
and the complete repeated inspection passes.

Review aids, original logs, metadata and source inventory are ignored under
`target/review-2026-10-20-downstream`. That folder and the temporary consumer may
be unavailable on another checkout; the commands and source hashes above make
the evidence repeatable. They are not new adopted checker gates.

## Published checkpoint evidence

Ordinary fast-forward publishes
`c772dd960fe45b8cbc440dd1101587e101d1244d`. Exact
[push run 39258022861](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39258022861)
passes logged checkout, Windows job 118078130174 and all 20 steps. Raw logs
confirm 154 workspace tests including all three quickstart regressions, separate
14 adapter/five sample tests, warnings-denied rustdoc, the unchanged 222-line
combined sample and both whitespace checks. Root inspects metadata/raw logs
separately from local source/document acceptance. Independent Codex
quickstart_review separately accepts exact checkout/metadata/raw step results,
154 workspace/14 adapter/five sample tests, tools/image and an independent ordered
comparison of all 222 sample lines against input. It finds no blocking issue.

Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99, runner 2.337.0
and windows-2025-vs2026 image 20261007.264.1 match input. Local execution remains
on 1.98.0. The independent package and quickstart executable are locally run;
hosted CI executes the quickstart tests through the workspace target and the
existing combined sample executable. These are distinct observations.

The documentation-only evidence follow-up preserves source/test/manifest/lock/
licence/workflow blobs and receives its own diff/content review and exact-head
hosted result. It does not inherit a hosted pass from this checkpoint.

The follow-up resolves 411 relative links/118 exact test references. All twelve
run-changed rendered Markdown documents pass complete content/headings/code/
links/tables/HTML structure review, including the CI evidence record. Source
inventory and expectations are unchanged. Root reviews its complete diff;
independent Codex review inspects the evidence follow-up separately from the
implementation and hosted-checkpoint acceptance.

## Limits and likely next step

This establishes one controlled independently packaged public-API composition,
not external adoption or general consumer readiness. It covers one homogeneous
application, caller-framed input and an in-process output slot. It adds no
transport, physical delivery, service context, scheduler or recovery machinery.
Existing owner-local identity, callback/allocator/resource and qualification
limits remain. No MSRV, API freeze, release or publication readiness is inferred.

Next, assess a consumer needing two independently defined applications or
ordinary-work output. Select an API/capability improvement only from a concrete
composition gap; preserve this simple recipe and all prior baseline evidence.

## Borrowed setup recovery follow-up

Date: **2026-11-07** Australia/Sydney.

### Scope and decisions

Input `e100be6e06439e394c665466808f758de96f6eb1` matches refreshed origin.
Independent Codex inspection confirms the exact
[input push run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/42033160214)
passes all 20 steps, 256 workspace tests and the 222-line host sample.
The locked local input baseline also passes 256 tests.

The RFF-LIB-REQ-001 acceptance supplement and ADR-0026 use the existing ADR-0011
attachment contract. `corrected_inbox_attachment_retains_the_original_borrowed_output`
checks the zero-capacity diagnostic and still-registered original application.
It consumes the typed error, attaches a corrected inbox, starts the original ID,
and observes 25 in the original borrowed slot only after explicit dispatch.
The inbox begins and ends empty. The test uses public APIs and the quickstart's
own application and publication helper. Its change is confined to test code.

Root and independent Codex consumer review accept the source and design,
including the [guide](../GETTING_STARTED.md#correct-a-rejected-inbox-before-startup),
the requirement supplement and the source treatment. The existing three
histories and one-shot driver stay in place. The correction is caller-owned and
applies to a known pre-start configuration error. It demonstrates neither
registration recovery nor recovery from a returned callback failure or allocator
exhaustion.

### Local and independent execution

The local locked commands listed above pass, including 257 workspace tests
and four focused quickstart tests. Local Rust/Cargo 1.98.0, rustfmt 1.9.0-stable
and Clippy 0.1.98 match input. Rustdoc runs with `RUSTDOCFLAGS=-D warnings`.

Independent package:
`C:/Users/drrsm/AppData/Local/Temp/rff-consumer-fbce7d89976a456d97bb5ce1a3579808`.
The same commands under [Independent consumer execution](#independent-consumer-execution)
pass with this path, including four tests. Metadata confirms one independent
binary workspace member and a sole direct path dependency on this framework,
which has no dependencies. The source files match byte for byte:

- Source SHA256 `df308ccbfadf4458624df8ce88528b5abbfd7d7d8c252a2152d411480d74825a`.
- Source Git blob `b1813f1726f5921b7d8de888baeeb7b50fadf77e`.
- Both runs match byte for byte and reproduce the guide's seven-line transcript.
  Stdout SHA256 `b7ed24538cb08493e26aaf9ad196adf0beec8702d53b29bb4ec9b0ed5d388f3d`.

Raw logs and review aids are in the ignored
`target/review-2026-11-07-setup-recovery` directory. Root and independent Codex
review the complete diff and rendered content/structure of nine changed
Markdown documents. The audit checks 55 Rust files, 25,398 physical lines and
1,395 comment-only lines with zero width findings and three unchanged fulfilled
expectations. All 660 relative paths, seven added internal fragments and 221
exact test references resolve.

### Published checkpoint evidence

The ordinary fast-forward push publishes
`3a7c87a905fd33ee256c7d4f692c83d054153227`. The staged and committed trees
match, and the local committed-tip whitespace check passes. Exact
[push run 42222349329](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/42222349329),
Windows job 127907224195, passes all 20 steps. Root inspects the recorded
checkout and raw logs for all 257 workspace tests, including all four quickstart
tests, 14 adapter tests, five sample tests, warnings-denied rustdoc, both
whitespace steps and the unchanged 222-line host sample.

Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99 and runner
2.338.2 match input. The Windows image advances from `20261030.294.1` to
`20261103.298.1`. The record revision receives its own document and hosted
checks. The Cargo inputs match the implementation revision.


## Supported compiler follow-up — 2026-12-10

The setup guide now declares the conservative Rust 1.98 support floor under
ADR-0059. The [compiler review](RUST_SUPPORT_REVIEW.md) records four focused
and four identical independent tests plus locked offline check/Clippy/run,
exact source/stdout hashes, metadata and the actual temporary package path.
The quickstart source, four behaviors and seven output lines are unchanged.

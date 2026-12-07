# Consumer resource guidance review — 2026-12-07

## Scope and selection

The [resource guide](../RESOURCE_BOUNDS.md) consolidates existing resource/setup
guidance under RFF-LIB-REQ-001 and ADR-0025. A composed host otherwise has to
assemble queue, report, agenda, inline-storage and recovery rules from separate
sources. A dedicated reference preserves the short introductory recipe. Expanding
the quickstart alone or adding allocation-control APIs were alternatives; no
concrete consumer justifies a new API here. No behavioral requirement, architecture,
Rust source, dependency, workflow, lint or waiver changes.

Input main `fc3465c1f72e0c8edea5ebe461ca20f350d0784e` is clean and matches
refreshed origin/main. Exact [input hosted run 47583861740](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/47583861740),
job 145874244488, passes all twenty steps: 407 workspace tests, separate fourteen
adapter/five sample tests, warnings-denied rustdoc and the combined sample.
Connector job metadata and full logs confirm the checkout and completed results.
Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0, Clippy 0.1.100, runner 2.338.2 and
image 20261129.326.1 are distinct from local Rust/Cargo 1.98.0, rustfmt 1.9.0,
Clippy 0.1.98 and CPython 3.14.5.

## Sources and claim review

The [source register](../research/SOURCES.md#src-rff-resource-guide--consumer-storage-and-setup-ownership)
records inspected repository input and official Rust 1.100.1 reservation docs.
The versioned 1.98.0 pages were unavailable through the research tool; the live
docs confirm reservation can return overflow/allocator failure and need not yield
exact capacity. This does not change historical evidence or local tool versions.

| Guide claim | Source and existing regression evidence |
| --- | --- |
| Runtime reservation and rejected-value ownership | [runtime](../../src/runtime.rs); `oversized_runtime_capacity_returns_exact_reservation_error` and `runtime_capacity_rejection_preserves_application_ownership` in [application_runtime](../../tests/application_runtime.rs). |
| Configured construction and attachment preserve lineage | `configured_construction_failures_return_the_unchanged_table_lineage` and `failed_messaging_attachment_preserves_configuration_lineage` in [configuration_runtime](../../tests/configuration_runtime.rs). |
| Messaging setup returns its runtime; no partial owner | [messaging owner](../../src/messaging_runtime.rs); `oversized_later_inbox_preserves_runtime_for_corrected_attachment` in [runtime_messaging](../../tests/runtime_messaging.rs), plus the borrowed quickstart correction. Dispatch-state reuse and one dequeued in-flight message are source reviewed. |
| Inline payload copies, saturation and partial fan-out | [messaging](../../src/messaging.rs); `queued_copies_survive_publisher_replacement_and_independent_consumption`, `reject_newest_saturation_preserves_older_entries_and_healthy_fan_out`, and `publication_distinguishes_all_full_from_no_subscribers` in [message_bus](../../tests/message_bus.rs). |
| Broadcast reservation precedes enqueue; targeted publication creates no report/history | Reviewed `publish_with_availability`, `publish_to_with_availability` and their public wrappers in [messaging](../../src/messaging.rs) and [message context](../../src/application_messaging.rs). [Selective publication tests](../../tests/selective_publication.rs) check outcomes and explicit ledgers. No report-allocation failure is injected. |
| Event queue limit/FIFO and caller-owned dequeue/retry | [events](../../src/events.rs); `oversized_event_capacity_returns_exact_reservation_error`, `queue_accepts_its_exact_limit_and_dequeues_fifo`, and `repeated_saturation_and_reuse_preserve_exact_fifo_and_logical_capacity` in [event_queue](../../tests/event_queue.rs). |
| Finite agenda retention and inline periodic cursor | Reviewed fields and cursor-only consumption in [scheduling](../../src/scheduling.rs) and [periodic](../../src/scheduling/periodic.rs). Existing [release](../../tests/schedule_release.rs), [inspection](../../tests/schedule_inspection.rs) and [periodic](../../tests/periodic_work.rs) histories check release/deferral/exhaustion. Retained allocation is source structure, not measured bytes. |
| Inline configuration and consume-once rollback | [configuration](../../src/configuration.rs); `initial_and_replacement_bytes_are_owned_copies` and `rollback_is_consumed_once_and_does_not_reuse_issued_revisions` in [configuration_table](../../tests/configuration_table.rs). |
| Concrete logical resource inventory | Reviewed [composition](../../examples/composition.rs) construction: two records/endpoints/subscription/state entries, inbox limits two plus one, one-byte payloads and one external output slot. Existing four example tests and identical independent recipe pass. |

Root and independent Codex source review agree with these claims. Review clarified
that retained application values do not prevent callbacks releasing their own
resources; oversized configuration skips its validator; and a started application
cannot return to Registered for attachment through stop/restart. All three points
are explicit in the final guide. Typed setup wrappers preserve owners, while
extracting only a cause can drop that owner. No new test mirrors documentation.

## Commands and results

The initial baseline passes on the exact unchanged executable source:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --history-ref fc3465c1f72e0c8edea5ebe461ca20f350d0784e --output target/review-2026-12-07/input/quality --check
git diff --check
```

RUSTDOCFLAGS is set to -D warnings before documentation. Cargo passes 407 tests;
Python passes eighteen. The report covers 71 Rust files, 1,615 named bodies and
276 closures, with no cognitive estimate above 15 or expression candidates.
Reviewed advisories include 199 token, 21 CCN, nine NLOC, nine control-nesting and
four parameter signals. Tool/source hashes match the prior final report. Source
width review finds zero violations over 36,803 physical/1,874 comment-only lines;
three existing expectations remain unchanged. These signals do not prove source
comprehension or resource behavior; the Python report remains outside hosted CI.

Executable/configuration paths and report source fingerprints are checked for
equality after the documentation edits. The identical-code Cargo/Python baseline
is retained without rerunning unchanged suites. Guidance-specific verification:

```text
cargo test --locked --example quickstart
cargo run --locked --example quickstart
cargo test --locked --example composition
cargo run --locked --example composition
```

All pass, four tests each. The respective guides' new/add/copy recipes create:

```text
C:/Users/drrsm/AppData/Local/Temp/rff-quickstart-resources-11934031a8a349b68424f25f78ea25b2
C:/Users/drrsm/AppData/Local/Temp/rff-composition-resources-0dd9f7f3a2fb414c982009629410e7c4
```

Each independent package passes these commands with its actual manifest path:

```text
cargo check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo test --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo run --manifest-path <consumer>/Cargo.toml --locked --offline
cargo metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

Both have one independent edition-2024 binary workspace member, their sole
framework path dependency and two graph packages; the framework has no
dependencies. Each passes four identical tests. Exact source bytes/SHA256 match:
quickstart 12,098 bytes/350 lines,
`df308ccbfadf4458624df8ce88528b5abbfd7d7d8c252a2152d411480d74825a`;
composition 19,998 bytes/574 lines,
`beac74c5a68ceb3cc31f7055f82610df8684961efab47f759aed61f30940be99`.
Stdout matches the root examples exactly: seven and three lines respectively.
Exact commands, metadata and logs remain in target/review-2026-12-07/consumers;
initial baseline/quality evidence is in its input directory.

## Final acceptance and limits

At implementation acceptance, all 1,146 relative paths, 114 Markdown fragments
and 362 exact traceability test references resolve across 168 Markdown files.
Eleven changed documents pass
rendered-content/structure inspection: headings, tables, code, links and prose
match, with no malformed/unclosed tags or replacement characters. This is not
pixel QA. All 71 Rust fingerprints and four tool hashes match the input report;
the aggregate source fingerprint is
`ef0a1b878df1c3129109547bcc8cfe0d8f6db6293d0e36ea57c9029ec977eb99`.
Executable/configuration diff is empty. Complete root and independent Codex
source/document/diff review find no actionable defect. Both accept staged tree
`4b1d20039d96409a9d92c17b06c68a7717ffd208`, committed as
`5f1088924c303e1cfeadb33355843b1542b26a64` and published by ordinary
fast-forward to origin/main. Accepted and committed patches match byte-for-byte.

Exact [implementation push run 47771247800](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/47771247800),
job 146467992385, passes all twenty steps: 407 workspace tests, separate fourteen
adapter/five sample tests, warnings-denied rustdoc and both whitespace checks.
The logged checkout matches the implementation. All 222 sample lines equal
input; connector full logs/job metadata and raw inspection agree. Hosted tools,
runner and image match input exactly. Local Python checks remain separate.

One unquoted PowerShell tree-display command failed because braces were parsed
as shell syntax. The corrected `git rev-parse HEAD 'HEAD^{tree}'` returns the
accepted tree; patch equality and both whitespace checks pass. This was a
diagnostic-command correction, with no source or commit repair required.

This source-preserving evidence completion receives separate document/diff and
exact published-head hosted review. Final acceptance and CI results remain in
automation memory; no implementation work or new consumer behavior remains.

This reference introduces no allocation instrumentation. Impossible usize::MAX
inputs exercise capacity overflow for nonzero-sized records, not an exhausted
heap. Mission callbacks/equality/validators/clocks/errors/writers, external copies
and host slots remain outside queue bounds. No measured whole-process/stack/time
budget, allocation-free composition, cleanup, recovery, delivery, adoption,
qualification or release-readiness claim follows from this work.

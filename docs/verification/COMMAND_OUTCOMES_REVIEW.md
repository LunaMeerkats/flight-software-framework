# Command outcome guidance review — 2026-12-08

## Scope and selection

The [command outcome guide](../COMMAND_OUTCOMES.md) addresses a discoverability
gap under existing RFF-LIB-REQ-001 and ADR-0025. The shortest entry guides use
deliberately strict terminal fault policies. Existing specialized consumers
already demonstrate ordinary negative command decisions with successful
callbacks. Root and two independent Codex source assessments find no missing
library error mechanism or command-consumer correctness defect.

Compared a new recoverable-error API, another percentage consumer, extending the
large command session with another mission policy, and this source-linked guide.
Select the guide and public rustdoc clarification: it explains existing behavior
without duplicating verified consumers. No callback implementation, signature,
dependency, workflow, lint, waiver, requirement or architecture changes.

Input main cf7ee373b67484319238ec1908da1c9623d04e4a is clean and matches refreshed
origin/main. Exact input run 47771882625/job 146470016265 passes all twenty
configured steps, 407 workspace tests, separate fourteen adapter/five sample
tests and the 222-line host sample. Raw metadata/logs and connector job/full-log
inspection confirm the checkout and results. Hosted tools are Rust/Cargo 1.100.1,
rustfmt 1.11.0, Clippy 0.1.100, runner 2.338.2 and image 20261129.326.1. Local
Rust/Cargo 1.98.0, rustfmt 1.9.0, Clippy 0.1.98 and Python 3.14.5 remain separate.

## Sources and existing evidence

[SRC-RFF-COMMAND-OUTCOMES](../research/SOURCES.md#src-rff-command-outcomes--command-decisions-and-callback-failure)
records repository contracts and the official Rust book's error-propagation
semantics. Rust's Result propagation does not choose the framework's lifecycle
policy. Repository source is authoritative for terminal failure and cleanup.

| Claim | Existing source and regression evidence |
| --- | --- |
| Quickstart range rejection deliberately returns a terminal callback error | `malformed_commands_fail_before_output_and_leave_terminal_state` in [quickstart](../../examples/quickstart.rs) includes value 101. Its successful transcript and saturation remain unchanged. |
| Successful dispatch can carry an above-limit negative decision | `rejected_replacement_rollback_and_restart_preserve_configuration_lineage` in [message_configuration](../../tests/message_configuration.rs) handles requests above the active limit and continues with replacement/rollback/restart. `queued_command_uses_dispatch_configuration_and_publishes_a_typed_decision` checks enqueue versus later observation. |
| Negative reply publication can itself be rejected by a full inbox | `saturated_peer_preserves_older_reply_and_reports_only_enqueue_acceptance` in [message_configuration](../../tests/message_configuration.rs) checks exact outcomes and retained older reply. No retry is attributed to this consumer. |
| Local negative results and occupied feedback gates differ from rejected ingress | `occupied_result_preserves_command_fifo_and_rejected_host_request` and `pending_ingress_survives_stop_and_clears_only_after_admission` in [command_session](../../examples/command_session.rs), plus its fixed transcript, retain the original command and explicit decisions. |
| Writer retry retains its record and unwritten suffix without resubmitting a command | `result_write_retry_preserves_the_slot_and_resumes_at_the_accepted_prefix` and `subscriber_write_retry_preserves_independent_gates_and_line_order` in [command_session](../../examples/command_session.rs). Writer acceptance establishes no remote receipt. |
| Terminal failure consumes the head, clears only the selected tail and preserves peer effects | Reviewed `dispatch_one` in [messaging_runtime](../../src/messaging_runtime.rs); `malformed_callback_bypass_retains_peer_effect_and_reports_exact_cleanup` and `diagnosed_failure_preserves_error_cleanup_and_accepted_peer_replies` in [command_session](../../examples/command_session.rs). |
| Structured failure-event retry preserves its original record | `rejected_diagnostic_retries_original_timestamp_once_after_space_opens` in [command_session](../../examples/command_session.rs); [message-failure guide](../MESSAGE_FAILURE_EVENTS.md) retains the ownership/accessor recipe. |

The public `MessagingApplication::handle_message` and
`MessageDispatchOutcome::Dispatched` documentation is clarified consistently with
these existing contracts. This adds no executable branch. No new test is written
merely to restate prose; existing histories exercise the policies being linked.

## Commands and results

Input baseline passes:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --history-ref cf7ee373b67484319238ec1908da1c9623d04e4a --output target/review-2026-12-08/quality-input --check
git diff --check
```

RUSTDOCFLAGS is set to -D warnings for documentation. Input passes 407 Rust tests
including five compile-fail doctests, eighteen Python tests and pinned quality.
The report covers 71 Rust files, 1,615 named functions and 276 closures, with no
cognitive estimate above 15 or expression candidates. Reviewed advisory counts
are 199 token, 21 CCN, nine NLOC, nine control-nesting and four parameter signals.
These are local review signals with the limitations recorded in the quality
guide, not agency compliance or hosted Python evidence.

The same locked Cargo baseline passes after the rustdoc edit: 407 workspace tests
and warnings-denied static/documentation checks. Separate commands also pass:

```text
cargo test --locked --doc
cargo test --locked --test message_configuration
cargo test --locked --example command_session
cargo test --locked --example quickstart
cargo run --locked --example quickstart
cargo test --locked --example composition
cargo run --locked --example composition
```

Counts are nine doctests, seven configuration-message tests, 24 command-session
tests, and four quickstart/four composition tests. Quickstart and composition
retain their exact seven/three-line stdout. Eighteen Python tests also pass after
the edit. The post-edit pinned report passes:

```text
python tools/code_quality.py --history-ref cf7ee373b67484319238ec1908da1c9623d04e4a --output target/review-2026-12-08/quality-final --check
```

Named-function, closure, cognitive, expression, advisory and hotspot measurements
match input. Only src/application_messaging.rs has a changed Rust source hash.
Its two closure location labels move five lines with the added rustdoc; all body
and AST metrics remain identical after normalizing only line/location fields.
The four tool hashes and versions remain unchanged. Complete diff review confirms
that the sole Rust change is documentation, with no new lint exception or code.
Width review passes 36,811 physical/1,882 comment-only lines, with three unchanged
expectations. No source ordering, cohesion or public signature changes.

The unchanged independent-package recipes create these fresh binaries:

```text
C:/Users/drrsm/AppData/Local/Temp/rff-quickstart-outcomes-9f9e9fbd8804427c9341b0eda8033fd6
C:/Users/drrsm/AppData/Local/Temp/rff-composition-outcomes-cd8aa2626ccd4cce93566d61b3bde73d
```

Both pass Cargo new/add/copy followed by these commands with the actual manifest
path substituted for `<consumer>/Cargo.toml`:

```text
cargo check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo test --manifest-path <consumer>/Cargo.toml --locked --offline
cargo run --manifest-path <consumer>/Cargo.toml --locked --offline
cargo metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

Each passes four identical tests. Metadata shows one independent edition-2024
binary workspace member, its sole framework path dependency, two graph packages
and no framework dependencies. Exact source bytes and SHA256 match: quickstart
12,098 bytes / `df308ccbfadf4458624df8ce88528b5abbfd7d7d8c252a2152d411480d74825a`;
composition 19,998 bytes /
`beac74c5a68ceb3cc31f7055f82610df8684961efab47f759aed61f30940be99`.
Stdout matches root byte-for-byte: 355 bytes/seven lines and 193 bytes/three lines.
Exact invocation arrays, timestamps, metadata and logs are retained in
target/review-2026-12-08/consumers/summary.json and its neighboring command logs.
This verifies these two unchanged consumers with the updated documentation;
the specialized consumers keep their separately recorded evidence domains.

## Acceptance and limits

Independent preliminary review corrected two statements: empty-inbox behavior
requires a running application, and a queue-rejected diagnostic is carried by the
returned event attempt for explicit host retention. All twelve changed Markdown
documents pass rendered-content/structure inspection: headings, tables, code,
links and text match without malformed nesting, unclosed tags or replacement
characters. This is not pixel QA. All 1,186 relative paths, 118 fragments and 362
exact traceability test references resolve across 170 Markdown documents.
The generated trait and dispatch-outcome rustdoc also contain the clarified
policy text. Complete root source/document/diff review finds no further issue;
independent final review and publication are recorded at the published checkpoint.

This guide changes no recovery, retention or delivery contract. It does
not prove that all commands are validated before effects, that a negative reply
is retained, or that every composition needs the same rejection policy. Hosts
still choose finite storage, dispatch gates and retry/disposal decisions. No API
stability, release readiness, operational suitability or qualification follows.

## Published checkpoint

Root and independent Codex complete source/document/diff review accept staged
tree 8d487118e34691a967b49b835a3a59422ba3031b without outstanding findings.
Independent review covers all thirteen changed files, raw check evidence,
consumer source/output/metadata and the refreshed twelve rendered documents.
The accepted binary patch equals the committed patch exactly. Implementation
170388cb810781b473d8127e80734234723fbff2 is published by ordinary fast-forward
push to origin/main; the working tree is clean at that checkpoint.

Exact [push run 47829981743](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/47829981743),
job 146666025363, passes all twenty configured steps. The logged checkout matches
the implementation; 407 workspace tests, separate fourteen adapter/five sample
tests, warnings-denied rustdoc, the executable and both whitespace checks pass.
All 222 host-sample lines equal input. Raw metadata/log inspection and connector
job/full-log inspection agree on the revision, counts and sample. Hosted tools,
runner and image match input exactly; eighteen Python tests remain local only.
Actual raw evidence and accepted/committed patches are in target/review-2026-12-08.

This completion changes four evidence documents only. It receives separate
document/diff acceptance and exact published-head hosted inspection; final tree,
commit and hosted results remain in automation memory after those checks. No
implementation or consumer-policy change remains. Stop after this increment.

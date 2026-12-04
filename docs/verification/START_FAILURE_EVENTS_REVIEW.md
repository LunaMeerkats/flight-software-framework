# Returned-start failure-event review

Date: 2026-12-04. Reviewers: root Codex and an independent Codex agent.
Scope: RFF-LIB-REQ-029 revision 1 and ADR-0055.

## Input and objective

Clean main `62f9d61e7e6f69fac849d4d27bbd6caa80853f3a` matches fetched
and live origin/main. Locked input format/check/Clippy, 384 workspace tests,
warnings-denied rustdoc, eighteen tool tests, pinned quality report and
whitespace pass. Exact input [hosted run 46952673677](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46952673677),
job 143718132716, passes all 20 steps at that exact logged checkout, including
separate 14 adapter/five sample tests and 222 sample stdout lines.
Local Rust/Cargo 1.98.0, rustfmt 1.9.0-stable, Clippy 0.1.98 and Python 3.14.5
remain separate from hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable,
Clippy 0.1.100, runner 2.338.2 and Windows image 20261129.326.1.

The consumer need is a primary structured startup failure retained separately
from partial-start cleanup outcomes. Both existing owners gain opt-in reporting
without changing ordinary start/restart or introducing a group supervisor.

## Local commands and results

All commands below complete successfully on the final implementation:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --test start_failure_events
cargo clippy --locked --test start_failure_events -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --history-ref 62f9d61e7e6f69fac849d4d27bbd6caa80853f3a --output target/code-quality --check
git diff --check
```

RUSTDOCFLAGS is `-D warnings` for rustdoc. All nine focused histories,
393 workspace tests and eighteen tool tests pass. Existing startup-cleanup,
ordinary lifecycle and stop/work/message event tests remain unchanged and pass.
No dependency, workflow, threshold, tool pin or lint waiver changes.

The consumer checks both owners' success and nonregistered/unknown rejection,
inert clocks/events, exact original non-Copy error/source and retained effects.
Messaging failure reports zero selected clearing for the empty Registered inbox
while preserving two peer records and later work/dispatch. Full event queues
retain older records and expose the exact rejected event for explicit retry
after time advances, preserving its original timestamp. A later rejected start
does not duplicate reporting. The fixed partial-start host retains one primary
start report, two reverse cleanup results and a capacity-three event FIFO;
both stop callbacks fail, yet cleanup continues and preserves all three reports.

## Independent consumer

Executed the [guide recipe](../START_FAILURE_EVENTS.md#verify-identical-source-independently)
at `C:/Users/drrsm/AppData/Local/Temp/rff-start-failure-events-420f5afe6de94f2eb48e9e937487e32f`.
After `cargo new --lib --edition 2024 --name start_failure_events_consumer`
and `cargo add --manifest-path <consumer>/Cargo.toml rust-flight-framework
--path <framework>`, these commands all pass with that package path:

```text
cargo check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo test --manifest-path <consumer>/Cargo.toml --locked --offline --test start_failure_events
cargo metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

All nine identical integration tests pass. Metadata confirms one independent
edition 2024 library workspace member, its sole framework path dependency and
two graph packages. The framework has no dependencies. Exact source byte equality
and SHA256 pass: 23,884 bytes / 656 lines, SHA256
`1e02bba65c9cca58786acdabbd983b4181db39ce0cd30f461570f1097ae94f95`.
This is a controlled downstream consumer, not another maintained crate.

## Source and document review

Root and independent Codex source review find no actionable defect. Each owner
delegates ordinary start exactly once; terminal state and selected cleanup
finish before the common event constructor reads time. Public tests observe
post-return state/counts; they do not reborrow the mutable owner inside a clock.
The fixed cleanup report has two slots because failure among three starts can
leave at most two successful starts. Failed-start effects remain visible and
that application's stop callback is not invoked.

The pinned report covers 69 Rust files, 1,568 named bodies and 276 closures;
all source fingerprints match. No expression candidates or cognitive estimate
above 15 occur. New wrapper estimates are zero; from_start_error is one and
the new consumer's maximum is six. Seven new token-count prompts (331–434)
retain chronological assertions for rejection, failure, retry and cleanup
histories; splitting their owned error/event observations would obscure those
histories. Clippy's independent line limit passes without waivers. Other
advisory counts and the leading hotspots are unchanged from the same input
history anchor. These estimates remain tool-defined review signals, not safety
or comprehension evidence. Python checks remain local, outside hosted CI.

Whole-tree width review covers 69 Rust files / 35,841 physical lines and
1,834 comment-only lines with zero findings and three unchanged expectations.
All 1,033 relative paths, 107 fragments and 348 unique exact test references
resolve. All twelve changed Markdown documents pass rendered content/structure
inspection; generated start methods and error accessor sections are inspected.
This is not browser pixel QA. Draft test enum size and function-length findings
were corrected before final acceptance by keeping an inline optional primary
report and extracting the cohesive cleanup assertions; no suppression was added.

## Publication

Implementation `e38ef745ec7622e18848c398deeec3d32a7242f7` matches accepted
staged tree `4ed20ad51a7616b25d438ba8655fb27a53d123fd` and reaches
origin/main by ordinary fast-forward. Exact
[push run 47282747934](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/47282747934),
job 144872053809, passes all 20 steps at that logged checkout: 393 workspace
tests, separate 14 adapter/five sample tests, warnings-denied rustdoc and both
whitespace checks. All 222 sample stdout lines equal input. Connector job/step
summaries and independently parsed full logs agree with the raw CLI evidence.
Connector logs independently confirm Cargo; the input CLI aggregate omits
that version line while the implementation aggregate includes it.
Hosted compiler/Cargo, formatter, Clippy, runner and image all match input;
local tools remain separate. Root and independent Codex accept the exact
hosted evidence without findings or reruns.

This Markdown-only completion preserves source/configuration and receives
separate document/diff review and exact hosted inspection. Its final result
is retained in automation memory. Stop after this coherent increment.
The four record documents pass rendered content/structure inspection; all
1,034 relative paths, 107 fragments and 348 exact test references resolve.
The complete record diff contains no Rust, tool, dependency or workflow change.
Raw evidence is under ignored
`target/review-2026-12-04/`. Reporting adds no compensation, automatic cleanup,
recovery, durability, origin validation or guaranteed delivery. Registered
messaging endpoints are normally empty. Controlled consumer evidence does not
establish adoption, stability, qualification or operational suitability.

# Project state

## Current milestone

Stage 5 practical-library development. The selective-publication guide now
links the existing callback-owned reply retry route and distinguishes its
pre-dispatch lifecycle snapshot from host per-attempt lifecycle inspection.
This corrects a stale limitation under existing RFF-LIB-REQ-009/010.

## Verified baseline

Input main f02e785d2059fb128fae2d713e116384021e7de2 matches refreshed
origin/main. Exact input run 48667877451 passes stable job 149585786556
(twenty steps) and floor job 149585785816 (eleven steps), each with 422 tests.
Complete logs confirm exact checkouts. Local locked Cargo checks pass 422 tests
and warnings-denied Clippy/rustdoc on Rust/Cargo 1.98.0. Eighteen Python tests
and pinned quality pass. Independent Codex log/metric review agrees.
Nine selective and twelve callback focused tests pass. Both identical-source
independent library packages pass check/Clippy/tests and metadata/byte/SHA256
inspection on named 1.98.0. Source/tool fingerprints match the input baseline.

## Current architecture

One unpublished package retains synchronous lifecycle/work, bounded messaging,
clocks, finite/periodic schedules, events and validated configuration.
MessageBus, host MessagingRuntime and ApplicationMessageContext already expose
selected subscribed publication. Retry state and initiation remain mission
policy; callback availability uses the snapshot refreshed before dispatch.
Rust 1.98 remains the supported floor; stable retains development-tool policy.

## Work in progress

The current guidance correction is implemented. The dated
[review supplement](verification/SELECTIVE_PUBLICATION_REVIEW.md#current-callback-guidance-correction--2026-12-12)
records actual sources, alternatives and both independent consumers. Root and
independent Codex accept all six changed documents after rendered content/
structure, link, source-width and complete-diff review. No implementation or
local-review work remains. Completion includes ordinary publication and both
exact-revision hosted jobs; the final SHA/results are recorded in automation
memory and the end-of-run report.

## Highest risks and uncertainties

Enqueue acceptance does not establish callback execution or durable delivery;
later lifecycle cleanup can discard accepted copies. Retry commands require
explicit host policy. Application/clock origins remain caller-scoped and
callbacks/I/O must return. Windows floor/stable jobs retain their recorded
support boundary; this guidance correction adds no operational evidence.

## Important unresolved decisions

Bulk/indexed cancellation, dynamic agendas, broader orchestration and persistence
remain undecided. Release, platform, security and other consequential decisions
retain their gates. Future compiler-floor changes need a concrete recorded need.

## Most likely next task

Assess a concrete downstream capability or integration gap through current
public APIs before selecting another primitive or runner abstraction.

## Latest run

2026-12-12. Existing host and callback publication consumers verify the corrected
ownership route. Stop after this bounded guidance correction and exact hosted
inspection; final source/document review is recorded in the focused supplement.

# Project state

## Current milestone

Stage 5 practical-library development. RFF-LIB-REQ-034 / ADR-0061 composes
ordinary-work output and fixed two-subscriber targeted retries through current
public APIs. The public-only consumer retains one owned configuration-stamped
record with two inbox acceptance flags and explicit production/output gates.

## Verified baseline

Clean input main a51af6d801d9fd480abe9b6410169232e6d800a4 matches refreshed origin.
Exact input run 48789685185 passes both Windows jobs. Input/final locked local
baselines pass 422/428 tests with warnings-denied Clippy/rustdoc on Rust/Cargo
1.98.0. Eighteen Python tests and before/after pinned quality pass. Six focused
histories and identical independent source pass check/Clippy/tests/metadata,
bytes and SHA256 on named 1.98.0. Existing source, tests, tools and CI are unchanged.
The [focused review](verification/WORK_OUTPUT_FANOUT_REVIEW.md) records actual
commands, package path and evidence; Python tooling remains local only.

## Current architecture

One unpublished package retains synchronous lifecycle/work, bounded messaging,
clocks, finite/periodic schedules, events and validated configuration. This new
consumer joins work inspection, shared application-owned taking and publish_to;
it adds no library API, runtime, dependency or generic fan-out service.
Rust 1.98 remains the supported floor; stable retains development-tool policy.

## Work in progress

Implementation and local checks are complete. Root and independent Codex source
and document review find no actionable issue; all rendered documents, relative
links, source widths and traceability references pass. Completion includes
ordinary main publication and both exact-revision hosted jobs. Final SHA/results
will be recorded in automation memory and the end-of-run report.

## Highest risks and uncertainties

Acceptance means inbox enqueue. A selected stop can clear an accepted copy;
its flag remains accepted and restart does not replay it. This deliberate loss
policy supplies no processing acknowledgement or transactional delivery.
Origins remain caller-scoped; callbacks must return. Logical bounds do not
prove total process bytes, deadlines or operational suitability.

## Important unresolved decisions

Dynamic topology, processing acknowledgements, multiple pending output records,
bulk/indexed cancellation, broader orchestration and persistence remain undecided.
Release, platform, security and other consequential decisions retain their gates.

## Most likely next task

Assess actual configuration-command input or another concrete downstream need
before selecting another primitive or runner abstraction.

## Latest run

2026-12-13. Fixed fan-out consumer and six histories implemented; 428-test local
baseline and identical independent consumer pass. Stop after final autonomous
review and exact hosted verification of this single bounded increment.

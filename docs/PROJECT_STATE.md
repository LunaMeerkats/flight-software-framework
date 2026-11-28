# Project state

Last updated: **2026-11-29**

## Current milestone

Stage 5 practical library use under ADR-0025. RFF-LIB-REQ-024 revision 1
selects a public-only finite host configuration-input recipe. Reviewed host
v0.1 remains the regression baseline. Package 0.0.0 is unpublished and its
APIs remain provisional.

## Verified baseline

- Clean input e656c7896817ef31c41a74a787995ba212ebbc53 matches refreshed
  and live origin/main. Exact input run 46005732663 passes all 20 steps,
  339 workspace tests and separate host checks.
- Input local baseline passes 339 tests. Final locked format/check/Clippy,
  347 workspace tests, warnings-denied rustdoc and whitespace pass.
- Eight focused and eight identical independent-binary tests pass. Metadata,
  bytes/SHA256 and seven-line stdout match. Valid/range/truncated/overflow
  actual-file checks produce the expected outcomes in both binaries.
- Local tools: Rust/Cargo 1.98.0, rustfmt 1.9.0-stable, Clippy 0.1.98.
  Input hosted tools: Rust/Cargo 1.100.0, rustfmt 1.11.0-stable,
  Clippy 0.1.100, runner 2.338.2 and image 20261123.321.1.

## Current architecture

One unpublished package owns synchronous lifecycle/work, bounded messaging,
manual/host elapsed time, schedules, events and optional validated configuration.
The host selects callbacks, waiting and I/O. The new consumer reads one finite
input into three inline bytes, then uses the retained mission validator and
existing replacement API. Later explicit work observes accepted configuration.
No library API, dependency or generic file service is added.

## Work in progress

No implementation remains. Local and independent checks pass. Root and
independent Codex accept complete source/document/diff and actual evidence
review, whole-tree source form and 12 rendered-document checks. The
[focused review](verification/CONFIGURATION_INPUT_REVIEW.md) records actual
results; publication and implementation CI are not yet established.

## Highest risks and uncertainties

- EOF is an observation. File changes during/after loading are not excluded;
  the recipe does not provide an atomic filesystem snapshot or durability.
- Read errors abandon the local candidate. Retry needs a fresh/reset input.
  Readers, validators, callbacks and writers must return; finite calls do
  not establish wall-clock deadlines.
- Failed lifecycle callbacks can retain effects. Runtime IDs/revisions do
  not validate their origin. Existing containment limits remain.

## Important unresolved decisions

MSRV and external interchange/persistence remain undecided. Release, platform,
security, major API freeze and other consequential decisions retain gates.

## Most likely next task

Assess a concrete command consumer's need for read-only configuration during
message handling before extending the message context or adding more loaders.

## Latest run

2026-11-29. Configuration-input consumer passes 347 local workspace tests,
eight independent tests and actual-file verification. Complete review passes;
publication and exact hosted CI remain for this one bounded increment.

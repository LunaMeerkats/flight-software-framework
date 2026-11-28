# Bounded host configuration input

## Objective and selection

Implement RFF-LIB-REQ-024 revision 1 and ADR-0049: a public-only runnable
consumer that reads one finite configuration input, validates it and activates
it between callbacks. Input main e656c7896817ef31c41a74a787995ba212ebbc53
is clean and matches refreshed/live origin. Existing configuration consumers
use hardcoded bytes; additional lifecycle orchestration and diagnostic wrappers
do not close this host-input adoption gap.

## Acceptance and components

- One mission format: exactly two bytes, schema version 1 and percent 0..100.
- Three inline input bytes include one overflow probe. Accumulate short reads;
  require observed EOF before replacement, reject immediately on overflow or
  any I/O error, including Interrupted. Validate reader counts before indexing.
- Keep the exact I/O error or typed validation/replacement error. Rejection
  preserves active configuration, rollback availability and revision lineage.
- Work observes accepted configuration only on a later explicit callback.
  Demonstrate consume-once rollback and fresh revision assignment afterward.
- Add examples/configuration_input.rs, a test-enabled target, guide and focused
  record. Use existing public APIs; preserve other consumers.
- Verify empty/truncated/extra/version/range rejection, short reads, errors
  after a valid prefix, overflow without draining, erroneous reader counts,
  work observations, rollback lineage and deterministic stdout. Exercise a
  real file path and identical source in an independent Cargo binary.

## Verification and stopping point

Run the locked input and final baselines, focused example tests/run and the
independent check/Clippy/test/run/metadata/source/stdout recipe. Review source
form, relative links, rendered changed documents and complete diff with an
independent Codex reviewer. Commit on main, fast-forward push, inspect exact
hosted CI and record actual results. Stop after this one increment.

## Risks and rollback

The host treats the first nonempty-buffer Ok(0) as the end of one input.
Read implementations must return; a finite call count is no deadline. A file
may change during or after reading. This proves observed bytes, not an atomic
filesystem snapshot, authentication, persistent configuration or recovery.
Errors abandon the local candidate; retry requires a newly opened/reset source.
No dependency, new library API, wire standard or platform commitment is added.
If verification fails, retain useful findings and revert only this run's edits.

## Local result

Final locked format/check/Clippy, 347 workspace tests, eight focused tests,
warnings-denied rustdoc, run and whitespace checks pass. The identical
independent binary passes check/Clippy/eight tests/run/metadata with exact
source bytes/SHA256 and seven-line stdout equality. Four actual-file cases
pass their expected success or rejection in both binaries. Whole-tree source
form/link/test-reference and 12 rendered-document content/structure checks
pass. Root and independent Codex accept the complete 14-file source/document/
diff and actual evidence without findings.
The focused record is docs/verification/CONFIGURATION_INPUT_REVIEW.md.
Accepted tree 71c7f185ba3e14da1089e7b51a6fdb4b1c34366b matches implementation
b76e50a4e39113d756ac229968e7d8cbf4f91be6, published by fast-forward.
Exact run 46148646179/job 140990126697 passes all 20 steps, 347 workspace
tests and separate host checks. All 222 sample lines match input. Hosted
Rust/Cargo advance to 1.100.1; required configuration/whole-tree re-audit
retains the policy, source and fulfilled expectations without changes.
This evidence-only completion receives separate review and exact hosted
inspection, with final results in automation memory. Stop here.

# Command-driven configuration at an explicit host turn

## Objective and selection

Implement RFF-LIB-REQ-026 revision 1 and ADR-0051 in one runnable public-only
consumer. Input main 5bbb2c40271582d256f1101cf7ccd0d1f75efd9f is clean and
matches refreshed tracking and live origin/main. Existing message callbacks
can read current configuration but need a demonstrated handoff policy to request
later activation. Compose inspection, owned take and exclusive replacement APIs.

## Acceptance and components

- Add examples/configuration_commands.rs as a test-enabled Cargo example.
  A three-byte request contains a caller-supplied correlation byte, schema 1
  and a percent candidate. Parse framing in the callback; retained validation
  decides candidate acceptance on a separate host turn.
- Own one non-Copy pending request in the application and one typed host result.
  Gate controller dispatch while either is occupied. Activation must preserve
  a full result slot and take a request only while its requester is Running.
  Stopped/Failed requests remain retained; restart can resume Stopped work.
- End the shared application borrow before exclusive replacement. Retain the
  request ID and exact `Result<u64, RuntimeConfigurationError<ValidationError>>`.
  Taking the result is explicit; idle activation must allocate no revision.
- Verify later message/work observations, semantic rejection preserving rollback
  and revision allocation, request/result backpressure, lifecycle deferral,
  malformed input and retained effects after terminal failure.
  A healthy peer remains independently selectable.
- Add guide, requirement, ADR, source decision, traceability and focused review;
  keep historical consumers, library APIs, dependencies and lint policy intact.

## Verification and stopping point

Run locked input/final format, check, Clippy, workspace tests, warnings-denied
rustdoc and whitespace. Test and run the focused example. Check/lint/test/run
identical source in an independent Cargo binary; inspect metadata, exact bytes,
SHA256 and deterministic stdout. Audit whole-tree source widths, relative links,
changed rendered documents and complete diff with independent Codex review.
Commit on main, push by ordinary fast-forward and inspect exact hosted CI.
Stop at this one increment.

## Risks and rollback

The correlation byte is mission-provided and may repeat; it provides no session
identity, deduplication, authentication or external acknowledgement. A staged
request is an application effect and survives stop/failure in this consumer.
Failed requesters cannot resume; their retained request needs explicit host
disposal through the take method if no longer wanted. Local result taking is
not transport delivery. Callbacks and validators must return. If verification
cannot pass, revert only this run's implementation and retain useful findings.
No new framework activation service is committed by the recipe.

## Local result

Final locked format/check/Clippy, ten focused tests, the 16-line example run,
365 workspace tests, warnings-denied rustdoc and whitespace pass. Identical
independent binary check/lint/ten tests/run and metadata pass; source bytes,
SHA256 and stdout match. The [focused review](docs/verification/CONFIGURATION_COMMANDS_REVIEW.md)
records exact commands, package path and limits. Root and independent Codex
accept the complete 14-file source/document/diff and local/independent evidence.
All 12 changed documents pass rendered content/structure review after three
raw-generic Markdown defects are corrected. Whole-tree width, link/fragment
and exact test-reference audits pass. Implementation
904115831292fac02c77b96e1a10baf0aa58d14d matches accepted tree
3c3e3ad6b04260d55b8c3cfbc0065cec3c98f5a1 and is published by ordinary
fast-forward. Exact run 46531515613/job 142246368210 passes all 20 steps,
365 workspace tests and separate host checks; all 222 sample lines match input.
Hosted tools/runner/image match input. This evidence-only completion receives
separate document/diff review and exact hosted inspection. No further
configuration behavior is added. The user's subsequent quality-tool/refactoring
request is a separate next increment.

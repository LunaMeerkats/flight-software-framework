# Current bounded plan

## Objective

Let a serial host check which output slot the oldest queued sample needs
before dispatch. Pending counts and subscriptions alone cannot distinguish
two channels carried on one topic. RFF-LIB-REQ-036 / ADR-0064 select a
shared inbox head on MessageBus and MessagingRuntime.

## Acceptance and evidence

- Add one query per owner in the existing messaging modules. Borrow the
  current head without copying, consuming, invoking callbacks or allocating.
  Preserve typed unknown-ID errors, lifecycle checks and owner cleanup.
- Exercise a public-only two-channel consumer in tests/inbox_inspection.rs.
  Check blocked heads, the other slot, peer progress, callback publication,
  stop/restart, returned failure and a standalone bus. Check the borrow
  boundary with negative and corrected compiler probes.
- Run focused, locked workspace and independent identical-source checks.
  Inspect metadata, exact bytes, SHA256, pinned quality at one history
  revision, source form, rendered guidance, relative links and complete diff.
  Record the decision, guide, traceability and actual review. Inspect both
  hosted jobs after ordinary fast-forward publication on main.

## Risks and stopping point

A copied observation can become stale. Deferral blocks the whole selected
FIFO. Leave policy and parsing with the host and preserve the existing
dispatch-only delivery path. No callback access to queued messages.
Rollback removes the two queries, their consumer and associated guidance.
Stop after this single inspection increment.

## Status

Clean main f7bf4a6a167204b40927e054f73ec4aa7e741b0f matched refreshed
origin/main. Hosted run 49548221343 passed both jobs. Input locked checks,
446 workspace tests, 18 tool tests and pinned quality pass on the local host.
Requirement and decision recorded before implementation. Six focused
histories pass locally and in a separate identical-source Cargo package.
Both negative compiler probes give E0502 and corrected versions compile.
Final locked checks pass 455 tests, 18 tool tests and pinned quality.
Codex accepted the source, rendered documentation and complete diff.
Implementation 0f552039570a7e01765ced07fbe8dc1abd2c1d7a passed both
Windows jobs in run 49805180233. The [review](docs/verification/INBOX_INSPECTION_REVIEW.md)
records the exact patch and hosted checks. The documentation commit gets
its own CI inspection. This completes the shared inbox inspection work item.

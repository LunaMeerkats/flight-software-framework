# Current bounded plan

## Objective

Give two serial hosts one way to check whether the next message would
exceed an inbox's logical limit. [RFF-LIB-REQ-037](docs/REQUIREMENTS.md#rff-lib-req-037--inspect-inbox-fullness)
and [ADR-0068](docs/adr/0068-inbox-fullness.md) keep lifecycle, route
selection and retries with the host.

## Acceptance and verification

- Share the endpoint check with enqueue. Use it through MessageBus and
  MessagingRuntime, in the recorder's relay wait and in command intake.
  Preserve the order of availability, capacity and actual publication.
- Compare both owners with the existing finite reference histories. Check
  stale results, unknown positions, callback effects, cleanup and FIFO.
- Run the locked baseline and local quality checks at the input history.
  Check both identical independent consumers, borrow probes, all three
  transcripts and rejected inputs. Inspect rustdoc, rendered Markdown,
  source form, links, traceability, the full diff and exact Windows jobs.

## Limits and stopping point

Stop with one observation and its two callers. A snapshot cannot reserve
space. Removing the methods and restoring the local comparisons reverses
the change without migrating any state.

## Status

Clean main 0c520d4f90f35f4eabc823ced604441de0109d86 matched live origin.
The input baseline and both Windows jobs in run 50492112463 passed 471
tests. Local quality and all 18 tool tests passed. Saved the default,
burst and six-command transcripts before editing Rust.
Final local checks passed 475 tests, 18 tool tests and pinned quality.
Both independent consumers and all 18 paired invocations passed. An
isolated copy using allocator capacity failed the new limit test as
expected. The [review](docs/verification/INBOX_INSPECTION_REVIEW.md#inbox-fullness--2026-12-21)
records the evidence and limits.
Codex accepted the complete diff. Implementation
`f92d23c746eafd88b6ccc7a8cf8d5a58430b2845` passed both Windows jobs in
run 50629147299. This completes the shared limit check. The evidence
commit receives separate document, diff and hosted checks.

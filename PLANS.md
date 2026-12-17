# Current bounded plan

## Objective

Keep the two-channel host's relay input queued when its recorder cannot
accept a sample. Ordinary callback rejection consumes the input and fails
the relay. RFF-LIB-REQ-036 revision 2 and
[ADR-0065](docs/adr/0065-relay-backpressure.md) select a serial host check
in tests/inbox_inspection.rs using the existing fixed subscription.

## Acceptance and verification

- Preserve the six earlier histories and the callback. Check the recorder
  only for a queued relay input. Distinguish start, restart, inbox space and
  terminal failure. Recheck each turn. Show direct dispatch still fails on
  rejection, and check both FIFO order and exact cleanup across transitions.
- Update the guide, evidence, traceability and project state. Run focused
  tests, borrow probes, independent package checks with identical source,
  locked workspace checks and pinned quality at the same history revision.
  Inspect rendered documents, links, source form and the complete diff.
  Check both Windows jobs on the published revision.

## Limits and stopping point

No reservation, retry queue or framework change. A stalled relay can block
indefinitely. Stop after this fixed-route policy. It can be removed with
its tests and documentation without changing either messaging owner.

## Status

Input main 1588c9ffd2f009c6f84b5138f6a0f143b9378204 matched origin/main.
Run 49805666063 passed both jobs. Input locked checks passed 455 tests.
The shallow clone fixture exited 128 in sandbox temporary storage. All
18 tool tests passed unchanged outside the sandbox. Pinned quality passed.
An input probe reproduced both terminal rejections. All 11 focused tests
passed locally and in the independent package. Borrow probes matched the
expected diagnostics and corrections. Final locked checks passed 460 tests,
18 tool tests and pinned quality. The [review](docs/verification/INBOX_INSPECTION_REVIEW.md#relay-backpressure--2026-12-18)
records the source, commands and limits. Codex accepted the complete patch.
Implementation 2ed8c119ff8b7cd9a1def11611725dcd2ba6f62e passed both
Windows jobs in run 50061397418. The documentation record has its own
publication checks. This completes the fixed-route relay work item.

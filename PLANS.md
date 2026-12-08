# Run bounded commands from a host file

## Objective and context

Connect the command session's tested two-byte New reader to an actual host file.
The executable currently runs fixed scenarios. Existing public APIs and mission
slots suffice; RFF-LIB-REQ-014 revision 8 / ADR-0058 define the behavior first.

## Acceptance and components

- Preserve the exact default scenario and all existing histories.
- Accept one optional path; reject extras before opening input. Finish admission,
  producer dispatch, result and both replies before reading the next record.
- Accept empty input; stop all applications and flush on normal EOF.
- Exit on the first malformed/truncated record, exhaustion, I/O error or unexpected
  turn. Keep primitive retry capabilities; the driver selects one-shot teardown.
- Complete at most 255 commands with at most 512 reader calls, assuming return.
- Test ordered/empty input, short reads/writes, later invalid/truncated frames,
  original errors, invalid progress, flush failure and the 256th request.
- Verify identical independent source/metadata/hash/default output and actual
  files. Run locked Cargo baseline, warnings-denied rustdoc, Python tool tests,
  pinned quality report, width/link/rendered-document and complete diff review.
- Commit main, ordinary-push origin/main and inspect exact-revision CI.

## Risks and stopping point

Earlier effects/output remain after later failure. Error teardown drops the local
session without callback-cleanup claims. No automatic retry, rollback, durability,
whole-memory or timing guarantee. Calls must return; EOF is not an atomic snapshot.
Stop after this one verified consumer increment.

## Result

Clean input a6c955f3685d69f074c19619137717efa62ff205 matches refreshed
origin/main. Exact input CI 47830987608/job 146669513141 passes twenty steps.
Local final locked Cargo baseline passes 418 tests/static checks/warnings-denied
rustdoc, 35 focused and identical independent tests, eighteen tool tests and
pinned quality. Actual valid/empty/malformed/truncated/maximum/exhausted files
and missing/extra CLI arguments agree across both binaries; default output
retains all 65 lines. No API/dependency/lint/workflow/waiver change. Root source
and independent source/evidence review finds no design defect. Widths, links,
testrefs and thirteen rendered documents pass. Final staged-tree acceptance and
publication remain.
Raw evidence: target/review-2026-12-09; durable details in the
[focused review](docs/verification/COMMAND_FILE_REVIEW.md).

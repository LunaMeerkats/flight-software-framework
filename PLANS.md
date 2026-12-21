# Current bounded plan

## Objective

Let the fixed two-subscriber host finish an incomplete fan-out explicitly
when no remaining target can accept. A terminal callback failure otherwise
holds up every subsequent producer turn. Keep normal transfer unchanged.

## Acceptance and verification

- Define RFF-LIB-REQ-034 revision 2 before editing the consumer. Record
  the choice beside ADR-0061. Use the public lifecycle query in one
  separate turn and return the captured record with both acceptance flags.
- Exercise either failed target, both failures, full and stopped peers,
  lookup errors, selected cleanup, no replay and subsequent production.
  Keep all prior histories and the existing library contracts.
- Run the locked baseline, quality checks, focused tests and independent
  guide recipe. Check source identity, links, rendered documents, diff,
  committed whitespace and both exact Windows jobs.

## Stopping point

Stop with the consumer and its evidence. The caller owns each incomplete
result. Accumulating results would need a separate bound. Removing this
optional turn and its tests restores revision 1 without a migration.

## Status

Local checks passed 478 tests including every input test. All nine focused
tests passed in the independent package. Treating stopped as terminal
failed the intended assertion in an isolated copy. The
[review](docs/verification/WORK_OUTPUT_FANOUT_REVIEW.md#terminal-failures--2026-12-22)
records the exact source, evidence and limits.

Codex accepted the reviewed implementation at
`ae6a4433f1e5cad079f19e8bd8479581259ff7ee`. Both Windows jobs in
run 50806923491 passed all 478 tests. This completes the consumer change.

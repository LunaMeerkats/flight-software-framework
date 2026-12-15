# Current bounded plan

## Objective and context

Demonstrate retained configuration-result output under RFF-LIB-REQ-035 /
ADR-0063. The original file driver's tested error policy can lose a result
following activation. A separate public-only serial host will retain its typed
result and accepted-byte cursor for explicit later output turns.

## Acceptance and verification

- One application request, one exact typed result, one owned writer and fixed
  render buffer; gate dispatch/activation before consuming occupied state.
- At most one write per turn; retain state on all errors and short writes,
  move the result only after full acceptance; keep flush separate.
- Verify exact suffix resume, original sources, zero/impossible counts,
  semantic rejection, retained FIFO/lineage, healthy-peer work and later commands.
- Preserve old sources; focused and full locked Cargo baseline, tool tests,
  same-history pinned quality, independent identical-source package/metadata/hash,
  source widths, links, rendered documents and complete independent diff review.
- Ordinary main push only after acceptance; inspect both exact-revision CI jobs.

## Risks and stopping point

Write/callback/validator calls must return. Invalid writer reports cannot prove
external progress; dropping the presenter abandons retained state. No automatic
retry, durable replay or physical delivery is promised. Keep all existing
library APIs, examples, dependencies, workflows and lint policy unchanged.
Rollback removes only the new consumer and its documentation. Stop after this
one coherent verified increment.

## Status

Resumed the prior run's plan, requirement and ADR on main at
94076b7175f5a6800bdd54d46a58ec6192ca4a3a, matching refreshed origin/main.
Fresh input locked baseline passes 439 tests, format/check/Clippy and
warnings-denied rustdoc; eighteen tool tests and pinned quality pass. Input
hosted run 49113794818 reports successful stable and Rust 1.98 jobs.
Requirements and decision precede source implementation. Final locked baseline
passes 446 tests; seven focused and identical-independent tests, independent
metadata/bytes/SHA256 and same-history pinned quality pass. Root and independent
Codex review accept source ownership, output/gate semantics and source form.
Complete document/diff acceptance precedes ordinary main publication and both
exact-revision hosted jobs. Record final revision/results in automation memory
and the end-of-run report. Stop after this single retained-output increment.

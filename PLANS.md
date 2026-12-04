# Inspect finite scheduled work before host execution

## Objective and context

Expose the next finite schedule item so a serial host can plan a wait or gate
selected application output before an operation consumes due work.
RFF-LIB-REQ-030 revision 1 precedes implementation. PeriodicWork already
exposes this observation; WorkSchedule currently requires duplicating its
agenda/cursor or calling the clock-reading execution operation.

## Acceptance and components

- Add WorkSchedule::next_scheduled_work returning a copied Option. Share its
  lookup with the private execution path; preserve consumption policy.
- Add public-only schedule_inspection tests: repeated observation, copied
  values, waiting/equal-time/exhausted state, bounded output deferral and both
  owners' error consumption/selected cleanup and peer progress.
- Record ADR-0056, repository-source assessment, guide and traceability. Verify
  identical independent tests, metadata, exact bytes and SHA256.
- Run locked format/check/Clippy/test/warnings-denied rustdoc, eighteen Python
  tool tests and pinned report. Inspect CSVs, widths, links, rendered documents
  and complete diff. Obtain independent Codex review.
- Commit on main, ordinary fast-forward push and inspect exact hosted CI.

## Risks and safe stopping point

The copy supplies no reservation or lifecycle/due-time check. Deferring the
agenda also defers later items; independent peer progress can use separate
agendas or direct work. Copies can become stale. Poll/release APIs, skip/cancel,
wait primitives, retry, priorities and dependencies are outside this increment.
If checks fail, remove only this run's incomplete implementation while retaining
useful truthful decisions.

## Result

The observer and shared private lookup preserve both owners' execution policy.
Six focused and identical independent tests, the complete guide fragment,
399 workspace tests, warnings-denied Clippy/rustdoc, eighteen Python tests and
the pinned quality report pass. Root and independent source review find no
actionable defect. Width/link/rendered-document and complete final review are
recorded in the [focused review](docs/verification/FINITE_SCHEDULE_REVIEW.md).
Accepted tree `352bb5f30d67d94a1a20b7b3a57f7ec6e8f3fd9f` is published as
`496fcaf89dd58681788276e1cdd948dd61efc806`. Exact hosted run 47341425107 /
job 145069983599 passes all 20 steps, 399 workspace tests, separate host checks
and all 222 sample lines equal input. Hosted tools/runner match input; the
different actual Windows image is recorded in the focused review. This
source-preserving completion receives separate document/diff and exact hosted
review; final results remain in automation memory. Stop after this increment.

# Returned-start failure diagnostics

## Objective and context

Add opt-in structured reporting of a returned startup failure through both
runtime owners. A serial host needs the primary startup diagnostic alongside
separate cleanup results after partial startup. ADR-0046 explicitly deferred
start reporting until such a consumer need; RFF-LIB-REQ-029 revision 1 now
defines this bounded extension before implementation.

## Acceptance and components

- Add RuntimeStartEventError and start_with_failure_event on both owners;
  delegate ordinary start once before reporting. Preserve exact success/error
  and messaging cleanup count. Reuse FailureEventAttempt construction.
- Success and lifecycle rejection read no clock and emit nothing. Returned
  failure commits Failed and selected cleanup before one clock/event attempt.
- Add public-only start_failure_events tests, including a partial-start host,
  original non-Copy errors, no-event paths, saturation/retry and peer progress.
  Keep ordinary start, restart and existing consumer sources unchanged.
- Add ADR-0055, source record, guide and traceability. Check/lint/test identical
  source independently; inspect workspace/dependency metadata and bytes/SHA256.
- Run locked baseline, warnings-denied rustdoc, eighteen tool tests and pinned
  quality report; inspect CSVs, source widths, links, rendered docs and diff.
- Obtain root and independent Codex review; commit on main, push by ordinary
  fast-forward and inspect exact hosted CI. Stop after this increment.

## Risks and safe stopping point

Registered endpoints normally have empty unavailable inboxes. Reporting does
not undo effects from a failed start; it adds no compensation, automatic retry,
recovery or reliable delivery. Separate reporting roles need explicit host
retention bounds. Restart events, generic orchestration, dependencies and
workflow changes are outside this increment. If checks cannot finish, retain
truthful research and remove only this run's incomplete implementation safely.

## Result

Both owners implement opt-in start reporting with exact errors and no changes
to ordinary start/restart. Nine focused and identical independent-consumer tests,
393 workspace tests, warnings-denied checks/docs, eighteen tool tests and the
pinned report pass. Source-width, links and rendered content/structure review
pass; no waivers are added. Root and independent Codex accept the source/diff
without findings. The [focused review](docs/verification/START_FAILURE_EVENTS_REVIEW.md)
records exact commands, source hash, independent package and advisory review.
Accepted tree `4ed20ad51a7616b25d438ba8655fb27a53d123fd` is published as
`e38ef745ec7622e18848c398deeec3d32a7242f7` by ordinary fast-forward.
Exact hosted run 47282747934/job 144872053809 passes all 20 steps, 393
workspace tests, separate host checks and all 222 sample lines equal input.
Hosted tools/runner/image match input. This Markdown-only completion receives
separate document/diff review and exact hosted inspection; final results remain
in automation memory. Stop here.

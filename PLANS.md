# Release finite work for explicit host composition

## Objective and context

Allow a finite serial host to select the existing work_with_failure_event
operation without mirroring the schedule cursor or implementing event policy
again. RFF-LIB-REQ-031 revision 1 precedes implementation. The existing finite
execution methods hardcode ordinary work; PeriodicWork already separates release
from execution. Compare host-built events and dedicated scheduled-event wrappers
in ADR-0057 before selecting the smaller reusable release boundary.

## Acceptance and components

- Add WorkSchedule::poll and WorkSchedulePollOutcome with Complete, Waiting and
  Released. Reuse it in private run_next; preserve both owner contracts.
- Add public-only schedule_release tests for timing, final release, mixed calls,
  lifecycle rejection and both owners' diagnostic composition, event saturation,
  original-record retry and healthy peers.
- Record ADR-0057, repository-source assessment, guide and traceability. Check,
  lint and test identical independent source; inspect metadata, bytes and SHA256.
- Run the locked Cargo baseline, warnings-denied rustdoc, eighteen Python tests
  and pinned report. Inspect CSVs, widths, links, rendered documents and diff;
  obtain independent Codex review before committing and ordinary main push.
- Inspect exact published-head hosted CI. Record actual results and limits.

## Risks and safe stopping point

Release consumes before host action. Retaining many released items can defeat
an intended host resource bound; this consumer executes one item per turn and
retains at most one rejected event. Event time is a separate post-failure clock
observation, not the release time. Origins remain caller-scoped. No retry,
dynamic agendas, concurrency or execution guarantee is introduced. If verification
fails, remove only this run's incomplete implementation and preserve useful
truthful decisions. Stop after this one coherent increment.

## Result

Input main c828be19b446c2add1b5193690d7dcded354a09c is clean and matches
fetched/live origin. Locked Cargo baseline (399 tests), eighteen tool tests,
pinned report and whitespace pass on local Rust/Cargo 1.98.0/Python 3.14.5.
Exact input hosted run 47343705775/job 145077798592 passes all twenty steps.
The final locked baseline passes 407 Cargo tests, warnings-denied Clippy/rustdoc,
eighteen tool tests, pinned report and whitespace. Eight focused and identical
independent tests plus the complete guide fragment pass. Root and independent
source/test review find no actionable defect. Width/link/rendered-document and
CSV review pass as recorded in the
[focused review](docs/verification/FINITE_WORK_RELEASE_REVIEW.md). Final
evidence/document review and exact publication evidence remain in progress.

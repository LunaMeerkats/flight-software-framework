# Discard one pending finite work item

## Objective and context

A finite host that disables an application after failure cannot remove its
future agenda head until it becomes due. Inspection does not consume; dropping
the schedule also abandons healthy peer entries. Add explicit head disposal
without clock reads, work invocation or duplicated agenda accounting.

## Acceptance and components

- Define RFF-LIB-REQ-033 and ADR-0060 before extending WorkSchedule.
- Add discard_next returning the copied head or None, consuming exactly one
  item regardless of due time. Preserve later order and final consumption.
- Keep polling and both existing execution operations unchanged. Disposal
  neither changes lifecycle/inboxes/events nor retracts already released work.
- Demonstrate one-head-per-turn failed-application disposal through both
  runtime owners, with healthy peer work and messaging FIFO retention.
- Check/lint/test identical public-only source in an independent Cargo package;
  inspect source bytes/SHA256 and metadata. Compile the complete guide fragment.
- Run the locked baseline, Python tool tests and pinned quality report; inspect
  all metric outputs, source widths, links, rendered docs and complete diff.
- Record root and independent Codex review, commit/push ordinarily on main,
  inspect both exact-revision hosted jobs and retain their actual evidence.

## Alternatives, risks and stopping point

Due-time polling plus a disabled-ID filter remains viable but retains cancelled
heads until their due time. Rebuilding requires a second agenda/cursor ledger.
Indexed removal, predicate cancellation and dynamic insertion broaden policy
and storage behavior beyond this need. Choose one explicit head operation;
hosts must inspect identity and decide deliberately on each turn.

Disposal is final and can abandon healthy work if the host selects it wrongly.
It preserves allocated agenda storage and cannot retract host-retained releases
or callback effects. No recovery, timing, compatibility or API-stability claim.
Stop after this one verified increment; if it cannot pass review/checks, retain
the decision evidence and remove only current-run implementation changes.

## Result

Implemented. Input main 56e6e7e4b582751fca02d2850e5575b7cde41ef1 is clean and
matches refreshed origin/main. Exact input hosted run 48409038488 passes both
Windows jobs. Local locked Cargo baseline (418 tests), eighteen Python tests,
pinned quality and whitespace pass before source changes.
Final locked baseline passes 422 tests, eighteen Python tests and pinned quality.
Four focused and identical independent tests/check/Clippy, the complete guide
fragment and metadata/source equality pass on Rust 1.98.0. Root and independent
Codex source/design review find no actionable issue. All thirteen changed
Markdown documents, source widths, links and the complete diff pass review.
Accepted tree 43753abf7c5b079a2c02d067fcf6596d9bcfdc88 is committed and
ordinarily published as 70a37e2c8c0260ae91ff85ef54325303c3d96730; accepted and
committed patches match. Exact run 48666922554 passes floor eleven steps/422
tests and stable twenty steps/422 workspace plus fourteen adapter/five sample
tests. All 222 sample lines equal input. This four-document evidence completion
preserves all source/tool/workflow inputs and receives separate document/diff
review and exact published-head inspection; final head/result remains in
automation memory. Stop after this one verified consumer-facing increment.

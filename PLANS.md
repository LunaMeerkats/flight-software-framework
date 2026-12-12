# Current bounded plan

## Objective and context

Compose ordinary-work output with selected fan-out retry through existing public
APIs under RFF-LIB-REQ-034 / ADR-0061. The existing work-output example fixes one
subscriber; replaying a partially accepted broadcast duplicates peer enqueues.
A separate consumer will join output ownership and per-destination acceptance
without changing the original recipe or introducing a library runner.

## Acceptance criteria

- One non-Copy configuration-stamped application record and one host fan-out
  slot; two fixed targets and two acceptance flags.
- Explicit work, handoff, one-target transfer, gated dispatch and output taking.
  Retain rejected offers; never re-offer accepted targets for that record.
- Public histories exercise full/unavailable targets, stop/restart, configuration
  replacement, typed publication errors and all occupied-slot gates.
- Verify identical source in an independent path-dependent Cargo package.
- Full locked Cargo baseline, tool tests, pinned quality, source widths, relative
  links, rendered changed documents and complete diff review; independent Codex
  review, ordinary main publication and exact stable/floor hosted inspection.

## Alternatives, risks and stopping point

Compare replaying a broadcast, a library fan-out service and a separate public
consumer. Select the consumer: existing APIs already express this fixed policy.
An actual configuration-file driver remains a credible later increment, but does
not address partially accepted ordinary-work output. Acceptance flags cannot
establish processing; stop may clear an accepted copy. Do not reset flags or
silently replay it after restart. Storage is fixed per record, with no backlog.

Stop after this coherent consumer and evidence. Rollback removes only this run's
new consumer/documentation and its links; no existing behavior needs replacement.

## Status

Clean input main a51af6d801d9fd480abe9b6410169232e6d800a4 matches refreshed origin.
Input locked Cargo baseline passes 422 tests; eighteen Python tests and the
pinned quality gate pass. Exact input hosted run 48789685185 passes both jobs.
Requirement and decision were established before consumer implementation.
Six new public histories, the full locked 428-test baseline and pinned final
quality pass. The identical named-1.98.0 independent package passes six histories,
check/Clippy/metadata/bytes/SHA256. Source is frozen; root/independent source/
metric review and eleven rendered documents pass. Final source/document/diff
acceptance precedes ordinary publication and hosted inspection. Record final
SHA/results in automation memory and the end-of-run report; stop after this
one coherent increment.

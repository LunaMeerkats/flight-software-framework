# Conditional configuration request consumer

## Objective and context

Demonstrate a serial host rejecting a staged configuration request when its
dispatch-time accepted snapshot is no longer active. This closes the concrete
gap between command staging (ADR-0051) and host inspection (ADR-0053) using
existing public APIs. RFF-LIB-REQ-028 revision 1 precedes implementation.

## Acceptance and components

- Add a separate public-only integration consumer with one owned request and
  one retained typed result; preserve the unconditional example and library.
- Capture the expected revision during dispatch. Compare current revision and
  replace on one exclusive serial host turn. On mismatch, consume the request
  into an explicit conflict without validation, replacement or revision use.
- Check equal-byte replacement, rejected replacement, rollback restoration,
  dispatch-time capture, exact validation errors, lifecycle deferral, local
  gates and healthy peer progress. Rollback equality deliberately permits
  activation; the guard does not detect every intervening change.
- Check/lint/test identical source in an independent Cargo package; inspect
  metadata, byte equality and SHA256. Add guide, decision and traceability.
- Run locked baseline, warnings-denied rustdoc, quality-tool tests/report,
  source-width and Markdown link/render inspection, and complete diff review.
- Commit on main after root/independent Codex review; ordinary fast-forward
  push and inspect exact hosted CI. Stop after this increment.

## Risks and safe stopping point

Acceptance revisions are table-local; the host owns one unchanged runtime.
The comparison is mission policy, not a transaction or history token. No
concurrent host, new wire format, dependency or library mutation service is
introduced. If verification cannot complete, retain only truthful research and
revert this run's incomplete implementation where safe.

## Result

The separate consumer implements the recorded policy without library changes.
Nine focused and identical independent-package tests, all 384 workspace tests,
warnings-denied checks/docs, eighteen tool tests and the pinned report pass.
Source-width, links and rendered content/structure checks pass; no waivers are
added. Root and independent Codex source review finds no actionable defect.
The [focused review](docs/verification/CONDITIONAL_CONFIGURATION_REVIEW.md) records
exact commands, source hash, package path, advisory review and boundaries.
Root and independent Codex accept complete tree
d5441c3ae7e97fe5817fbc8b656424593365ee8a without findings. Implementation
21a813127c3aaf4cfb2fb925f18d9de5ed9ac2ae is published by ordinary
fast-forward and passes exact hosted run 46951632562/job 143714264557:
all 20 steps, 384 workspace tests, separate host checks and all 222 sample
lines equal input. Hosted tools/runner/image match input. This Markdown-only
evidence completion receives separate document/diff review and exact hosted
inspection, with final results in automation memory. Stop here.

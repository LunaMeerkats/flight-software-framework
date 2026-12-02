# Project state

## Current milestone

Stage 5 practical-library development. RFF-LIB-REQ-028 revision 1 / ADR-0054
select a serial conditional-configuration consumer using existing public APIs.
The immutable host views and local quality tools remain verified inputs.

## Verified baseline

Input main 2a901778a75ede69071543a0ea3335b75b07ad97 matches refreshed and
live origin/main. Locked local format/check/Clippy, 375 workspace tests,
warnings-denied rustdoc, eighteen tool tests, pinned quality report and Git
whitespace pass. Exact input hosted run 46749503325/job 143008387670 passes
all 20 steps, separate adapter/sample checks and the 222-line combined sample.
Local Rust/Cargo 1.98.0 is separate from hosted 1.100.1.
The final local baseline passes all 384 workspace tests, nine focused and
identical independent-consumer tests, eighteen tool tests and the pinned report.
Source-width, relative links and rendered-document content/structure pass.
Implementation 21a813127c3aaf4cfb2fb925f18d9de5ed9ac2ae is published and
passes exact hosted run 46951632562/job 143714264557: all 20 steps, 384
workspace tests, separate 14 adapter/five sample tests and unchanged 222-line
sample output. Hosted tools, runner and image match input.

## Current architecture

One unpublished package retains synchronous lifecycle/work, bounded messaging,
clocks, schedules, events and validated configuration. Both runtime owners
lend immutable active configuration views. The selected consumer captures a
dispatch-time acceptance revision and compares it immediately before explicit
host replacement. No library API, dependency or mutable context is required.

## Work in progress

No implementation remains. Local, independent-package and exact implementation
hosted checks pass; root and independent Codex accept the complete source/diff.
This evidence-only completion receives separate document/diff and exact hosted
inspection; final results remain in automation memory. The
[focused review](verification/CONDITIONAL_CONFIGURATION_REVIEW.md) records
actual commands, source/hash, bounded histories and limitations.

## Highest risks and uncertainties

- Snapshot equality deliberately permits replacement followed by rollback to
  the expected revision; it cannot detect every intervening change.
- Revisions are table-local. The consumer depends on one serial owner/table
  and no intervening operation between comparison and replacement.
- Retained effects can outlive requester stop/failure. Results describe local
  activation; no transport, durable outcome or recovery is implied.
- Quality measurements remain tool-defined review signals.

## Important unresolved decisions

All-change tokens, concurrent activation, MSRV and interchange/persistence
remain undecided. Release, platform, security and other consequential decisions
retain their separate gates.

## Most likely next task

Reassess a representative consumer's setup and lifecycle diagnostics before
selecting another bounded increment. Stronger configuration machinery needs
a demonstrated policy that this serial composition cannot express.

## Latest run

2026-12-03. Nine snapshot-dependent consumer histories and identical independent
tests pass with the full local baseline. Root and independent Codex accept the
complete source/diff. The published implementation passes all 20 exact hosted
steps. Stop after this conditional consumer increment; no operational or
general adoption claim is made.

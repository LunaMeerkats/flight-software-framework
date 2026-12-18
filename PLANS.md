# Current bounded plan

## Objective

Show how a serial host handles a burst with the strict relay and sink in
[the composition example](examples/composition.rs). The input tests show
that premature dispatch can fail either application and clear queued work.
RFF-LIB-REQ-002 revision 2 and [ADR-0066](docs/adr/0066-composition-burst.md)
define the optional host policy before implementation.

## Acceptance and verification

- Keep the default run and four direct histories. Fill the relay, sink and
  host slot together. Check repeated deferral, lifecycle changes, exact
  callback failure and cleanup, ordered outputs and idle after the last drain.
- Exercise both modes and invalid arguments. Verify an identical independent
  binary, public setup, metadata and source hashes. Update the guide, review,
  traceability, roadmap and project state.
- Run the locked baseline, tool tests and pinned quality at the same history
  revision. Inspect source form, rendered documents, links and the full diff.
  Compare both Windows jobs against the exact pushed revision.

## Limits and stopping point

One fixed subscriber, one publication per valid command and serial turns.
The host owns the drain. Later failures can still lose work. Stop with this
runnable example. Its optional mode and evidence can be removed together
without changing the framework or direct path.

## Status

Input main 9373cee203b7222ef7827039116a54c1b382dd6f matched origin/main.
Both jobs in run 50061890261 passed. Input locked checks passed 460 tests,
18 tool tests and pinned quality. The four composition tests and default
run passed before editing. Final locked checks passed 466 tests, 18 tool
tests and pinned quality. Both binaries passed ten focused tests, matched
both transcripts and rejected both invalid invocations. The
[review](docs/verification/COMPOSITION_REVIEW.md#composition-burst--2026-12-19)
records the commands, source identity and limits.
Codex accepted the full diff. Implementation
fc81c84990b596e2a24d2459d261570c70acb4fa passed both Windows jobs in
run 50302333395. This completes the composition burst. The evidence
commit receives separate document, diff and hosted checks.

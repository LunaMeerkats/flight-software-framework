# Current bounded plan

## Objective

Let a caller feed a longer sequence through the
[composition](examples/composition.rs) without consuming the next command
while the relay is full. RFF-LIB-REQ-002 revision 3 and
[ADR-0067](docs/adr/0067-composition-admission.md) define this serial host
policy. The framework, callbacks and mailbox limits stay fixed.

## Acceptance and verification

- Share the burst driver. Check finite turn arithmetic, admission before
  each action, repeated pauses, malformed input, ordered drains, empty
  shutdown and output failures. Retain both transcripts and all ten tests.
- Run the locked baseline, Python tests and pinned quality at the input
  history. Check, lint, test and run identical independent source. Compare
  outputs and invalid invocations. Inspect metadata, hashes and source form.
- Update the guide, traceability, state, roadmap and review. Inspect rendered
  documents, links and the complete diff. Verify both Windows jobs on the
  exact pushed revision.

## Limits and stopping point

One fixed route with a pausable finite iterator. Late errors can abandon
queued work. Stop with this example. Its optional input and evidence can
be removed without changing the library or earlier application contracts.

## Status

Input main 98001adfe6929fb1fa915a738d83698706c71ff8 matched live origin.
Both jobs in run 50302671320 and the local locked baseline passed all 466
tests. The 18 tool tests and quality report passed. Appending 53 to a
temporary copy of the original burst reproduced InboxFull before turn 5.
Final locked checks passed 471 tests, 18 tool tests and pinned quality.
Both binaries passed 15 focused tests and matched in 18 invocations.
The [review](docs/verification/COMPOSITION_REVIEW.md#command-admission--2026-12-20)
records the command traces, source identity and limits.
Codex accepted the complete diff. Implementation
300a3a632d9ec0e1e74bfc8ece18fb7deafbe028 passed both Windows jobs in
run 50491923463. This completes the admission change. The evidence
commit receives separate document, diff and hosted checks.

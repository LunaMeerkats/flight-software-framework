# Current bounded plan

## Objective and context

Correct the selective-publication guide's stale claim that message callbacks
can only broadcast. ApplicationMessageContext::publish_to and its public-only
consumer already support application-owned selected reply retry. This adoption
gap is directly observable at input f02e785d2059fb128fae2d713e116384021e7de2;
no new API, requirement or architecture decision is needed.

## Acceptance criteria and verification

- Link the existing callback reply guide and explain application-owned retry
  state and explicit host retry commands.
- Distinguish host current-state availability from the snapshot refreshed
  before each synchronous message dispatch. Preserve enqueue-only acceptance
  and the separate standalone/host consumer's ownership policy.
- Run the documented locked baseline, tool tests and pinned quality before
  editing. Run both focused public consumers and their identical independent
  package recipes; inspect metadata, exact bytes and SHA256.
- Review source widths, relative links, changed rendered documents and the
  complete diff. Retain existing requirements and historical ADR/review facts.
- Record root and independent Codex review, commit/push ordinarily on main,
  and inspect both exact-revision hosted jobs. Record final SHA/results in
  automation memory to avoid a self-referential evidence commit.

## Alternatives, risks and stopping point

A new API or duplicate example would not close this documentation error more
directly. Rewriting historical ADR context would obscure the original decision.
Correct the current guide and add one dated evidence supplement to the existing
focused review. Requirements and traceability need no new behavioral rows.

The main risk is conflating the host's per-call lifecycle observation with the
callback's fixed dispatch snapshot, or suggesting automatic retries. Review both
against source and existing tests. Stop after this verified guidance correction;
rollback consists only of this run's documentation changes.

## Result

Input main is clean and matches refreshed origin/main. Both exact input hosted
jobs pass. The local locked baseline passes 422 tests, warnings-denied Clippy
and rustdoc, eighteen Python tests and pinned quality. Nine selective and twelve
callback focused tests and identical independent consumers pass check/Clippy/
tests/metadata/bytes/SHA256 on named Rust 1.98.0. Root and independent Codex
review accept the six-document change, including rendered content/structure,
1,248 relative paths, 120 fragments, 377 exact test references, source widths
and the complete diff. One overly absolute evidence phrase was corrected.
Source/tool/configuration/requirement/traceability inputs remain unchanged.
Completion includes ordinary publication and inspection of both exact-revision
hosted jobs. Record final SHA/results in automation memory and the end-of-run
report. Stop after this one bounded correction.

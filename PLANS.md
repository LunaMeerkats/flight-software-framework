# Measured Rust source quality and focused simplification

## Objective and context

The user's subsequent 2026-12-01 request asks for function complexity/size/
parameter reports, cognitive/nesting signals, Git hotspots and confusing-pattern
review, followed by justified refactoring. The configuration increment is already
published and verified separately. Its source baseline is 365 passing tests.

The initial measured tree has low library-runtime metrics (Lizard maximum CCN 7,
cognitive estimate 4, NLOC 44 and tokens 226). ReplyProducer::handle in the public
callback-publication consumer combines first publication, selective retry,
observations and completion cleanup; its cognitive estimate is 16 and CCN 14.
It is a coherent refactoring candidate. Linear demonstrations with many ? exits
and comprehensive test histories need review rather than cosmetic fragmentation.

## Acceptance and components

- Establish RFF-QUALITY-REQ-001 and ADR-0052 before the maintained tool.
- Add a pinned Windows/Python developer tool, separate from Cargo dependencies.
  Use current Rust tree-sitter syntax/parameter inventory and validated Lizard
  measurements. Export sorted function CSV, raw metadata, Git change-frequency
  hotspots and narrow local mixed-boolean review candidates.
- Fail on parse/coverage/version failures; never label missing evidence zero.
  Distinguish tool-defined CCN/cognitive estimates from canonical complexity,
  Clippy line counts and CodeScene's proprietary Code Health.
- Validate fixtures for Rust control flow, closures, generics, receivers,
  comments/strings and expression grouping. Report all handwritten Rust.
- Refactor only the measured reply-producer responsibility split. Preserve
  first-publication acceptance, retry order/partial effects, deferred new values,
  cancellation, observation order and terminal cleanup semantics.
- Run focused/independent callback consumer verification, full locked Cargo
  baseline, tool tests and before/after reports. Review all metric outliers;
  do not lower numbers by obscuring state-machine histories or discarding data.
- Record primary-source adopt/adapt/reject decisions, exact tool pins and
  limitations, commands, hashes, results and source/diff review. Commit and push
  on main, then inspect exact hosted CI. Keep quality work separate from the
  already accepted configuration behavior.

## Risks and stopping point

Lizard's Rust CCN includes ? and a known where-token increment; its cognitive
estimate does not reproduce Clang's closure weighting. The old Mozilla binary
rejects some current syntax and is not adopted. AST validation and explicit
metric names protect interpretation, not mathematical correctness or empirical
human comprehension. Git counts are local prioritization signals, not CodeScene
Code Health. The C/C++ atom detector is not a Rust validation tool.
Stop when reproducible tooling and one justified behavior-preserving refactor
pass applicable evidence. Preserve existing contracts and avoid a mass rewrite.

## Local result

Maintained tool tests pass 18/18. Identical tools/history analyze all 66 files:
1,472 before and 1,474 after named bodies, 270 closures each, no syntax/coverage
failure, one to zero estimates above 15. The selected handle falls from
16 to 3; coherent helpers peak at 4. All 365 Cargo tests, twelve historical
focused tests and twelve identical independent consumer tests pass (the generated
Cargo template smoke test is separate). Metadata, exact bytes and source hashes
are verified. The [focused record](docs/verification/CODE_QUALITY_REVIEW.md)
records commands, residual advisory signals, limits and independent acceptance.
Final whole-tree/document/diff review and exact hosted publication follow.

Complete root and independent Codex review accepts the 21-file increment without
remaining findings. All fourteen changed documents render correctly; source
widths, links/fragments, exact Rust test references and Python source shape pass.
No implementation remains. Publish only after the narrow final attestations
receive document/diff review, then inspect exact hosted Cargo CI. The Python
quality checks remain separately local and do not become a claimed CI step.

Implementation a191ee60fe301056a3acf0d413470eb0b650519f matches accepted
tree 3400a897f8b8c5b7a8e00be0acb5ddb39c518016 and is published by ordinary
fast-forward. Exact run 46535406519/job 142259900630 passes all 20 steps,
365 workspace tests and separate host checks; all 222 sample lines match input.
Hosted tools/runner/image match input. This evidence-only completion receives
separate document/diff review and exact hosted inspection, with final results
in automation memory. The user's requested tooling and focused refactor are
complete. Stop here.

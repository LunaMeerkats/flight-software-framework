# ADR-0052: Measured Rust source quality

- Status: Implemented; source/document and local evidence accepted by Codex
- Scope: RFF-QUALITY-REQ-001 revision 1; developer tooling and focused refactoring

## Context and evidence

Existing Clippy/rustfmt checks control line shape but do not supply a sortable
function report or Git hotspots. The user explicitly requests tools similar to
Lizard, clang-tidy cognitive complexity, CodeScene and the C/C++ atom detector.
The tools must be evaluated for this Rust tree before thresholds or refactors.

Scratch probes select Lizard 1.26.1 plus tree-sitter 0.27.0 and Rust grammar
0.24.2. The current grammar parses all 66 Rust files without ERROR/MISSING nodes
and finds 1,472 named function bodies. Lizard covers them, but reports three
extra bodyless trait signatures and miscounts 36 generic/tuple parameters.
The AST inventory will exclude signatures and supply actual parameters.

## Decision and alternatives

Adopt a local, pinned developer report with Lizard's explicitly named CCN,
NLOC, token and cognitive-estimate fields, plus modern Rust AST inventory,
parameter counts and syntactic control nesting. Record syntax and function
coverage failures instead of silently emitting zero. Export function CSV and
file hotspots from an explicit Git window/ref, retaining raw counts and a
transparent local attention score. It is not CodeScene's proprietary health score.

Adapt the atom-review idea to one narrow AST candidate: mixed &&/|| without
explicit grouping. Candidates require source review and are not proven defects
or experimentally validated Rust atoms. Existing Clippy/source review remains.

Reject direct clang-tidy/C++ atom-detector use on Rust. Mozilla's v0.0.25
Windows binary is a useful comparison but emits six parser errors in five current
files; it is not adopted. Current upstream source lacks a lockfile, so an initial
locked build refuses dependency resolution. Avoid an unreviewed tool build when
this bounded, validated composition meets the reporting need.

Lizard ND/NS are rejected as Rust nesting gates: sequential ? inflates ND and
NS omits match. Its CCN counts ? and even a where token; its cognitive estimate
has different closure weighting from Clang/Sonar. Preserve these limitations in
metric names/documentation. AST nesting and actual parameters provide separate
observations; no canonical cognitive or cyclomatic correctness is claimed.

## Refactoring and review policy

Use the report to select independently meaningful responsibility splits. Begin
with ReplyProducer::handle, cognitive estimate 16 / CCN 14, preserving the
observed publication, retry, cancellation and cleanup policy. Library runtime
maxima are already low; do not rewrite that code merely to lower a number.
Linear demonstrations and cohesive exhaustive histories retain explicit review.
The measured full baseline establishes a local Lizard cognitive-estimate ceiling
of 15; named-function estimates above it fail --check. Other recorded indicators
are advisory and reviewed in context. The focused refactor removes the only
violation, while fixed-domain models and linear examples retain explicit review.
The [focused record](../verification/CODE_QUALITY_REVIEW.md) documents eighteen
tool tests, full/independent Rust checks and all residual signals. No broad
suppression or global existing-lint change is authorized by this ADR.

## Consequences, risks and revisit conditions

Tools are development-only and add no Cargo dependency, API or operational
service. Initial wheel pins target the verified Windows CPython 3.14 host.
Fixture checks establish the selected tool behavior, not universal accuracy or
human comprehensibility. Git activity is affected by history/window/renames and
is a review aid. Revisit for new syntax, tool upgrades, coverage discrepancies,
concurrency, better validated Rust metrics or a demonstrated need for CI gating.

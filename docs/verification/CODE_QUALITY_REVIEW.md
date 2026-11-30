# Rust source-quality tooling and refactor review

Date: 2026-12-01. Reviewers: root Codex and independent Codex agents.
Scope: RFF-QUALITY-REQ-001 revision 1 / ADR-0052; user's subsequent direction.

## Input and selection

Input main 310217593f2962048e0f695554b3ad6cd71efde2 is clean before this
increment and matches origin/main. Exact hosted run 46532146853/job 142248572646
passes all 20 steps, 365 workspace tests and separate 14 adapter/five sample
checks. Its 222 sample lines match input and hosted toolchain/runner/image remain
unchanged. The preceding configuration increment is complete and separate.

Research uses the primary tool documentation and source register. Scratch probes
reject Mozilla's old binary for six parser errors in five current files and
Lizard ND/NS for invalid Rust nesting observations. Modern Tree-sitter parses
all 66 Rust files; its named-body inventory covers all 1,472 before functions
while correcting 36 raw Lizard parameter discrepancies and three bodyless rows.
Lizard cognitive is explicitly a tool estimate, with different closure weighting
from Clang/Sonar; CCN counts `?` and a false `where` increment. These are reported
limitations rather than hidden corrections or claims of canonical complexity.

Library runtime maxima are already modest: Lizard CCN 7, cognitive 4,
NLOC 44 and tokens 226. The selected callback consumer has a single estimate
of 16, while the next maximum is a cohesive messaging-event history at 15.
Git activity leaders differ from this individual outlier. The choice combines
an actual source responsibility problem with a measurable verification target.

## Developer-tool dependency review

The hash-pinned developer wheels are Lizard 1.26.1 (MIT), Pygments 2.19.2
(BSD-2-Clause), pathspec 0.12.1 (MPL-2.0), Tree-sitter 0.27.0 (MIT) and
Rust grammar package 0.24.2 (MIT). Installed metadata/license declarations are
inspected and raw evidence retained. Lizard requires Pygments/pathspec; optional
terminal, documentation, test and grammar core extras are not enabled. The
explicit parser/grammar pair passes the current-tree and fixture checks.
The Windows CPython 3.14 wheels install only under ignored target storage;
no third-party source is copied into the repository, no Cargo dependency is
added and project licence terms remain unchanged.

## Focused behavior-preserving refactor

ReplyProducer::handle now selects command policy and retains common
observation/completion bookkeeping. publish_new_reply owns initial broadcast
and acceptance capture; retry_pending_reply owns the ordered rejected-only
retry. Destination IDs are copied from the same fixed OnceCell before the
mutable self borrow. Error precedence, partial peer effects, deferred values,
cancellation and observation-before-completion-clear order are unchanged.
All source outside this impl, including the twelve historical tests, is unchanged.
Independent Codex source review accepts that boundary without findings.

| Function | Lizard CCN | Cognitive estimate | NLOC | Tokens |
| --- | ---: | ---: | ---: | ---: |
| Previous handle | 14 | 16 | 55 | 380 |
| Refactored handle | 9 | 3 | 35 | 207 |
| publish_new_reply | 4 | 2 | 22 | 168 |
| retry_pending_reply | 5 | 4 | 19 | 133 |

This reduces nesting and per-function burden. Total tokens/lines and summed CCN
can rise with named helper boundaries and per-function base counts; the report
does not claim a reduction in every aggregate or in the actual behavior paths.
The two extracted responsibilities remain independently meaningful.

## Rust and independent-consumer verification

The following commands pass on final Rust source:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
cargo test --locked --test callback_publication
cargo clippy --locked --test callback_publication -- -D warnings
git diff --check
```

RUSTDOCFLAGS is `-D warnings` for rustdoc. All 365 workspace and twelve focused
historical tests pass. Local Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and
Clippy 0.1.98 remain unchanged. No new Rust test or lint waiver is needed for
this refactor because the existing histories exercise the retained policy.

The [callback guide recipe](../CALLBACK_PUBLICATION.md#verify-the-independent-package)
runs at
`C:/Users/drrsm/AppData/Local/Temp/rff-callback-quality-87ba7013eb2a404bb63121e6ecd71eb5`.
With that absolute directory replacing `<consumer>`, these commands pass:

```text
cargo check --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets
cargo clippy --manifest-path <consumer>/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo test --manifest-path <consumer>/Cargo.toml --locked --offline
cargo metadata --manifest-path <consumer>/Cargo.toml --locked --offline --format-version 1
```

Twelve copied consumer tests and one separate Cargo template smoke test pass.
Metadata confirms one independent edition-2024 library member and sole framework
path dependency, two graph packages and zero framework dependencies. Exact
source bytes match: 27,882 bytes / 832 lines, SHA256
`1bfec27223cf28fe5c2f943b55a95830b67b0603ebfd7f71b0c64dbf45b60e1e`.

## Maintained report and review boundary

The developer tool combines modern Rust AST coverage/parameters/nesting with
pinned Lizard estimates and explicit Git history provenance. It emits named
functions and separately labeled closure rows, leaving unavailable standalone
Lizard metrics blank. Bodyless signatures cannot become fake function bodies.
Unexpected syntax, missing/ambiguous matches or unexpected package versions fail.
Mixed Boolean candidates are structural review prompts and do not fail the gate.

The hash-pinned installation and all eighteen maintained tests pass on Windows
CPython 3.14.5. Tests check golden branch/propagation definitions, tuple/generic/
receiver and comment-bearing closure parameters, test attributes with comments,
bodyless trait rows, syntax/missing/ambiguous/extra coverage, explicit grouping,
version/missing-dependency failures, output invalidation after errors/interruption,
committed versus working source, first-parent merges/renames/ref windows,
backdated ancestors, real shallow boundaries and cognitive gate rejection/success.
Two AST comment-handling bugs and the synthetic shallow-root counting issue are
found and corrected by independent review/regression tests before acceptance.

Exact maintained commands are:

```text
python -m pip install --require-hashes --only-binary=:all: --target target/code-quality-python -r tools/quality-requirements.txt
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --source-ref 310217593f2962048e0f695554b3ad6cd71efde2 --history-ref 310217593f2962048e0f695554b3ad6cd71efde2 --output target/review-2026-12-01-complexity/maintained-before --check
python tools/code_quality.py --history-ref 310217593f2962048e0f695554b3ad6cd71efde2 --output target/review-2026-12-01-complexity/maintained-after --check
```

The before check intentionally exits 1 for the single estimate 16; the after
check exits 0. Both complete all 66 files without syntax/coverage failures:
1,472 to 1,474 named functions, 270 closures each, three excluded bodyless
Lizard rows, zero mixed-boolean candidates and maximum estimate 16 to 15.
Schema version 1 records the same four analyzer-source hashes and package pins
in both reports. Committed LF blobs versus working files produce 24 differing
raw source hashes; normalized content differs only in callback_publication.rs.
Fingerprints are not a claim that 24 files were refactored.

Both reports use history anchor 310217593f2962048e0f695554b3ad6cd71efde2,
90 days from 2026-09-01T22:57:38Z through 2026-11-30T22:57:38Z, 76 selected
first-parent Rust-touch commits and nonshallow history. Each produces
functions.csv, hotspots.csv, expression-candidates.csv and metadata.json under
its exact output directory. Raw artifact hashes remain in
ignored target/review-2026-12-01-complexity/maintained-report-hashes.json.
Independent Codex rechecks all 66 hotspot counts, maxima and scores.

## Residual signals and review decision

The library's 240 named functions remain at maximum cognitive estimate 4,
CCN 7, NLOC 44, tokens 226, five parameters and control nesting two. After the
selected refactor there are zero cognitive-gate violations. Advisory prompts
remain: 174 token counts (163 in test scopes, eleven live examples), 21 CCN
counts (twenty examples and one integration consumer), four six-parameter
functions, nine nested finite-history enumerators and nine NLOC observations.
These are not silently waived or described as zero.

The six-argument host turn exposes runtime, IDs, two slots, timer and clock;
its test setup mirrors those explicit dependencies. Two oracle methods retain
error/item/count/trace context. A new parameter bag would obscure that context.
The nine nesting prompts are fixed-domain exhaustive enumerators, including the
five-loop messaging-event matrix; their dimensions and exact expected totals
remain visible. Longer test/oracle assertions and three existing fulfilled
Clippy expectations retain their reviewed chronology. Live example prompts are
mostly explicit propagation/scenario turns, including a 33-CCN/zero-cognitive
linear demonstration. Splitting these solely to reduce counts would hide the
sequence. The remaining combined hotspot leaders are command_session
(8 touches, maximum estimate 10, local score 80), host_progress (5/7/35) and
messaging_runtime (8/4/32); none exceeds the cognitive ceiling.

The local ceiling 15 is a project choice. Size/CCN/nesting/parameter signals
remain review aids. The matched AST rule finds zero candidates without claiming
absence of all confusing Rust expressions. Existing CI retains the Cargo
baseline and does not claim execution of the Python tool. No new suppression,
Cargo dependency, workflow, public API or behavioral contract is changed.

Root and independent Codex accept the refactor, core tool, eighteen tests and
raw before/after evidence without remaining findings. New Python source has no
physical line over 100, comment-only line over 80 or function over 60 physical
lines. Complete root and independent Codex review accepts the 21-file increment and
its actual source/tool/consumer evidence without remaining findings. All 14
changed documents pass rendered content/structure and manual content review;
151 Markdown files have 958 resolved relative paths, 104 fragments and 324 exact
Rust test references. The full Rust audit finds 66 files / 33,854 physical /
1,682 comment-only lines, zero width findings and three unchanged expectations.
The four maintained Python files have 1,004 physical lines / 52 functions,
maximum function span 59 and no width findings. No browser pixel QA is claimed.
The final narrow review-attestation prose receives document/diff reinspection
before commit. Publication and exact hosted Cargo evidence remain separate.


## Publication and exact hosted acceptance

Implementation `a191ee60fe301056a3acf0d413470eb0b650519f` matches accepted
staged tree `3400a897f8b8c5b7a8e00be0acb5ddb39c518016` and reaches origin/main
by ordinary fast-forward. Exact
[push run 46535406519](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46535406519),
job 142259900630, passes all 20 steps at the logged checkout: 365 workspace
tests, separate 14 adapter/five sample tests, warnings-denied rustdoc and both
whitespace checks. All 222 sample lines match quality input 3102175.
Connector step tuples agree with raw metadata/logs. Independent Codex accepts
the exact hosted evidence without findings.

Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100,
runner 2.338.2 and image 20261123.321.1 match input. Local Cargo remains
separately on 1.98.0; eighteen Python tests and metric reports are local evidence,
not a new CI step. The evidence-only completion receives its own document/diff
review and exact hosted inspection; final results remain in automation memory.
The requested tooling and focused refactor are complete; no further behavior
is added in this run.

## Evidence limits

Macros and conditional compilation are not expanded by this syntax inventory.
Tool estimates do not prove human comprehension, correctness, qualification,
real-time behavior or API stability. C/C++ atom evidence is not transferred to
Rust. Git first-parent counts do not reproduce CodeScene Code Health or measure
individual productivity. Ref/window/rename/shallow-history choices must remain
visible. Source/diff review and behavioral tests remain necessary.

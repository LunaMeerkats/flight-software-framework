# Review Rust complexity and change hotspots

Use the local report to find functions that deserve inspection. It combines
Lizard measurements with a current Rust syntax tree and Git history. The
[decision](adr/0052-measured-rust-source-quality.md) records why the C/C++ tools
and older Rust analyzer were not directly adopted.

## Install the pinned developer tools

The initial verified installation uses Windows x64 and CPython 3.14. Tool wheels
are separate from the Cargo dependency graph. From the repository root:

```powershell
python -m pip install --require-hashes --only-binary=:all: --target target/code-quality-python -r tools/quality-requirements.txt
if ($LASTEXITCODE -ne 0) { throw 'quality tool install failed' }
python -m unittest discover -s tools/tests -v
if ($LASTEXITCODE -ne 0) { throw 'quality tool tests failed' }
python tools/code_quality.py --output target/code-quality --check
if ($LASTEXITCODE -ne 0) { throw 'quality review failed' }
```

The report uses tracked Rust source files; generated build output and downloaded
tools are not inputs. Rust syntax errors, missing/ambiguous function coverage
or unexpected pinned package versions fail the run. Cargo remains responsible
for type checking, macro expansion and behavior. No source is uploaded.

## Read the signals

- Lizard CCN counts early `?` exits as well as decisions, and has a known false
  increment for `where`. Read it as the pinned tool's estimate.
- Lizard cognitive is a review estimate with different closure weighting from
  Clang/Sonar. The initial local check uses 15 as its review ceiling, a project
  choice rather than an agency standard or a proof of comprehension.
  CCN above 10, tokens above 300, NLOC above 60, more than five parameters
  and control nesting above three are advisory prompts, not automatic failures.
- Token/NLOC measurements and physical spans show different kinds of size.
  Existing Clippy's 60-line policy keeps its own definition. A linear scenario
  with many error-propagating calls does not automatically need fragmentation.
- AST parameter counts include the receiver and handle generic/tuple patterns.
  AST control nesting complements the cognitive estimate. Lizard ND and NS are
  unsuitable for Rust here and are not used as nesting gates.
- File hotspots retain change counts and the defined local attention score.
  Review frequently changed complex code first, while also inspecting isolated
  high-complexity functions. This score does not reproduce CodeScene Code Health.
- Mixed unparenthesized `&&`/`||` expressions are local review candidates.
  Parenthesized grouping is distinguished structurally. They are not established
  bugs or empirically validated Rust Atoms of Confusion.

Named functions and methods must be covered. Closures are identified separately;
unavailable standalone Lizard metrics must remain unavailable. Named-function
estimates include nested closure behavior as defined by Lizard. Inspect raw
locations and source rather than comparing unrelated tool definitions as equal.

## Compare a refactor

Keep the same tools and history window for both reports. Analyze a committed
source revision for the before snapshot and the working tree for the after
snapshot; record the separate source fingerprint and history anchor.

```text
python tools/code_quality.py --source-ref 310217593f2962048e0f695554b3ad6cd71efde2 --history-ref 310217593f2962048e0f695554b3ad6cd71efde2 --output target/code-quality-before
python tools/code_quality.py --history-ref 310217593f2962048e0f695554b3ad6cd71efde2 --output target/code-quality-after --check
```

The [focused review](verification/CODE_QUALITY_REVIEW.md) records exact report
files, versions, hashes, fixture checks and the first selected refactor. Keep
functional tests and ownership/error review alongside metrics. Revisit tool
pins and fixtures before analyzing new Rust syntax or changing a threshold.

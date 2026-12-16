# Host CI verification baseline

Date: **2026-09-12**
Status: **Hosted baseline passed at the exact revision below**

## Shared inbox head inspection — 2026-12-17

Implementation 0f552039570a7e01765ced07fbe8dc1abd2c1d7a passed
[run 49805180233](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/49805180233).
Both Windows job logs confirm that checkout, all 455 workspace tests and
warnings-denied rustdoc. Rust/Cargo 1.98.0 job 153447307322 passed all 11
steps. Stable job 153447307925 passed all 20 steps on Rust/Cargo 1.100.1,
rustfmt 1.11.0 and Clippy 0.1.100. It also passed the separate 14 adapter
and five sample tests and matched all 222 sample output lines from input
run 49548221343. Both used runner 2.338.2 and image 20261207.335.1.

The [focused review](INBOX_INSPECTION_REVIEW.md) records the exact tree,
local tooling, compiler probes and independent consumer. The documentation
record leaves Rust, workflow and tool inputs unchanged. Its separate hosted
result is recorded in automation memory and the end-of-run report.

## Finite head disposal — 2026-12-11

Implementation 70a37e2c8c0260ae91ff85ef54325303c3d96730 passes
[exact run 48666922554](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/48666922554).
Floor job 149582409988 passes all eleven steps/422 tests on Rust/Cargo 1.98.0.
Stable job 149582410160 passes all twenty steps/422 workspace tests plus
separate fourteen adapter/five sample tests on Rust/Cargo 1.100.1, rustfmt
1.11.0 and Clippy 0.1.100. Both runner versions are 2.338.2 and images are
20261129.326.1. Complete connector logs confirm exact checkouts, warnings-denied
rustdoc and all 222 sample lines equal input.

The [focused review](FINITE_WORK_DISPOSAL_REVIEW.md) records four identical
independent consumer tests/source/metadata on the floor, the full local baseline,
eighteen Python tests, pinned quality, zero width findings and thirteen rendered
documents. Root/independent Codex accepts implementation tree
43753abf7c5b079a2c02d067fcf6596d9bcfdc88; accepted/committed patches match.
This four-document evidence completion preserves source/tests/tools/workflow
and receives separate document/diff and exact published-head inspection; final
head/result remains in automation memory. No unchanged local suite is rerun for
completion prose; Python tooling remains outside hosted CI.

## Supported compiler amendment — 2026-12-10

[ADR-0059](../adr/0059-supported-rust-floor.md) supplements the original
single-job contract below. Stable retains its exact job name and commands.
A separate Rust 1.98.0 Windows job records checkout/compiler/Cargo and runs
locked all-target/all-feature check, workspace tests and warnings-denied
rustdoc. Both independent jobs must pass. Formatting/Clippy stay on stable;
permissions, checkout pin, event revision and twenty-minute timeouts remain.
The [focused review](RUST_SUPPORT_REVIEW.md) records actual results and limits.
Historical single-job/no-MSRV observations below retain their original scope.

Published implementation `78199b90f48e1b38a563a5d8e701a3b713823cd5` passes
[exact run 48408256480](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/48408256480).
Floor job 148676404480 passes eleven steps/418 workspace tests on Rust/Cargo
1.98.0 and image 20261129.326.1. Stable job 148676404924 passes twenty steps,
418 workspace tests, separate fourteen adapter/five sample tests and all
222 unchanged host-sample lines on Rust/Cargo 1.100.1, rustfmt 1.11.0,
Clippy 0.1.100 and newer image 20261207.335.1. Both runners are 2.338.2.
Connector job metadata/full logs confirm exact checkouts and all completed steps.
Local floor checks, four identical independent quickstart tests/source/metadata,
eighteen tool tests, unchanged quality metrics and source/document acceptance
are recorded in the focused review. The evidence completion preserves all
source/workflow inputs and receives its own exact published-head inspection;
final head/result is retained in automation memory.

## Command file input — 2026-12-09

Implementation 6f8176557113e1ecf493272ae072fc120ef66969 passes exact
[main push run 48159827879](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/48159827879),
job 147809045967: all twenty steps, 418 workspace tests, separate fourteen adapter/
five sample tests, warnings-denied rustdoc and both whitespace checks. The logged
checkout matches and all 222 sample lines equal input. Connector metadata/full-log
inspection agrees with raw logs. Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0,
Clippy 0.1.100, runner 2.338.2 and image 20261129.326.1 match input; local tooling
remains Rust/Cargo 1.98.0 and Python 3.14.5.

The [focused review](COMMAND_FILE_REVIEW.md) records root/independent acceptance
of the fourteen-file increment, identical independent source/35 tests/metadata,
actual files and unchanged 65-line default transcript. Source widths, three
unchanged expectations, relative links/testrefs and thirteen rendered documents
pass. Tool/lint/workflow policy is unchanged; eighteen Python tests and quality
reports remain local only. This five-document evidence completion receives its
own complete review and exact published-head inspection; final results remain in
automation memory.

## Command outcome guidance — 2026-12-08

Implementation 170388cb810781b473d8127e80734234723fbff2 passes exact
[main push run 47829981743](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/47829981743),
job 146666025363: all twenty steps, 407 workspace tests, separate fourteen adapter/
five sample tests, warnings-denied rustdoc and both whitespace checks. The logged
checkout matches; all 222 host-sample lines equal input. Raw and connector
metadata/log inspection agree. Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0,
Clippy 0.1.100, runner 2.338.2 and image 20261129.326.1 match input.

The [focused review](COMMAND_OUTCOMES_REVIEW.md) records thirteen-file root and
independent Codex acceptance, exact accepted/committed patch equality, unchanged
body/quality measurements and two identical independent binaries. The sole Rust
change is dispatch rustdoc; no execution, workflow, policy or waiver change.
Eighteen Python tests remain local only. This evidence completion receives
separate document/diff and exact published-head hosted inspection; final results
remain in automation memory.

## Consumer resource guidance — 2026-12-07

Documentation implementation 5f1088924c303e1cfeadb33355843b1542b26a64 passes exact
[main push run 47771247800](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/47771247800),
job 146467992385: all twenty steps, 407 workspace tests, separate fourteen adapter/
five sample tests, warnings-denied rustdoc and both whitespace checks. The logged
checkout matches; all 222 sample lines equal input. Connector metadata/full logs
and raw inspection agree. Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0, Clippy 0.1.100,
runner 2.338.2 and image 20261129.326.1 match input. Local tools remain separate.

The [focused review](RESOURCE_BOUNDS_REVIEW.md) records source/test claim mapping,
two identical independent binaries, exact commands/metadata/bytes/stdout and
complete source/document acceptance. Executable/configuration fingerprints and
the unchanged 71-file quality report match; eighteen Python tests remain local.
No executable source, policy, workflow or waiver changes. This evidence
completion receives separate document/diff and exact hosted review; final results
remain in automation memory.

## Finite work release — 2026-12-06

Implementation c145afd72b4a0d3dbce8862a328be9430f87ea44 passes exact
[main push run 47583501432](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/47583501432),
job 145873113396: all twenty steps, 407 workspace tests, separate fourteen
adapter/five sample tests, warnings-denied rustdoc and both whitespace checks.
The logged checkout matches; all 222 sample stdout lines equal input. Connector
job steps/full logs agree with raw metadata/log inspection.

Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100 and runner
2.338.2 match input. Actual image 20261129.326.1 differs from input
20261123.321.1. Local tools remain Rust/Cargo 1.98.0/Python 3.14.5.
The [focused review](FINITE_WORK_RELEASE_REVIEW.md) records eight identical
independent tests, complete guide fragment, metadata, bytes/SHA256, complete
source/diff acceptance and the 71-file quality report. All local width/link/
rendered-content checks and eighteen tool tests pass without new waivers.
Formatting/60-line Clippy/unsafe-code/warnings-denied policies are unchanged;
Python tooling remains outside hosted CI. This source-preserving completion
receives separate document/diff and exact hosted review; final results remain
in automation memory.

## Finite schedule inspection — 2026-12-05

Implementation 496fcaf89dd58681788276e1cdd948dd61efc806 passes exact
[main push run 47341425107](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/47341425107),
job 145069983599: all 20 steps, 399 workspace tests, separate 14 adapter/five
sample tests, warnings-denied rustdoc and both whitespace checks. The logged
checkout matches; all 222 sample stdout lines equal input. Connector job steps
and full logs agree with raw metadata/log inspection. A CLI watcher connection
failure required direct observation of the same successful run, not a rerun.

Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100 and runner
2.338.2 match input. Actual image 20261123.321.1 differs from input
20261129.326.1. Stable installation updates the image's 1.100.0 before running
the recorded baseline. Local tools remain Rust/Cargo 1.98.0/Python 3.14.5.

The [focused review](FINITE_SCHEDULE_REVIEW.md) records six identical independent
tests, complete guide fragment, metadata, exact bytes/SHA256 and complete
source/diff acceptance. Width/link/rendered-content checks and the 70-file
quality report pass locally, with eighteen tool tests and no new waivers.
Formatting/60-line Clippy/unsafe-code/warnings-denied policies are unchanged;
the Python tool remains outside hosted CI. This source-preserving completion
receives separate document/diff and exact hosted review; final results remain
in automation memory.

## Returned-start failure events — 2026-12-04

Implementation e38ef745ec7622e18848c398deeec3d32a7242f7 passes exact
[main push run 47282747934](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/47282747934),
job 144872053809: all 20 steps, 393 workspace tests, separate 14 adapter/five
sample tests, warnings-denied rustdoc and both whitespace checks. Logged
checkout and 222 sample stdout lines match the expected revision/input.
Connector job/step and full-log inspection agree with archived raw evidence.
Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100,
runner 2.338.2 and image 20261129.326.1 match input. Local tools remain 1.98.0.

The [focused review](START_FAILURE_EVENTS_REVIEW.md) records nine identical
independent-consumer histories, exact bytes/SHA256 and metadata, width/link/
rendered review and root/independent Codex acceptance. Eighteen tool tests
and the 69-file report pass locally; no Python CI, dependency, waiver or workflow
change is made. This source-preserving evidence completion receives separate
document/diff review and exact hosted inspection; final results are retained
in automation memory.

## Immutable host configuration inspection — 2026-12-02

Implementation 05ac61f3d58c88ccb6a6da7543ec16115468db5c passes exact
[main push run 46748817579](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46748817579),
job 143005937675: all 20 steps, 375 workspace tests, separate 14 adapter/five
sample tests, warnings-denied rustdoc and both whitespace checks. The logged
checkout matches the published source and all 222 sample lines match input.
Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100,
runner 2.338.2 and image 20261123.321.1 match input. Local Cargo remains 1.98.0.

The [focused review](HOST_CONFIGURATION_REVIEW.md) records six identical
independent-consumer tests, two inspected E0502 probes and corrected counterparts,
the standalone guide snippet, whole-tree source/link review and all twelve
rendered documents. Eighteen quality-tool tests and the 67-file report pass
locally; this adds no Python CI step, dependency, waiver or workflow change.
The evidence-only completion receives separate review and exact hosted inspection;
its final results remain in automation memory.

## Measured quality tooling and callback refactor — 2026-12-01

Implementation a191ee60fe301056a3acf0d413470eb0b650519f passes exact
[main push run 46535406519](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46535406519),
job 142259900630, all 20 steps: 365 workspace tests, separate 14 adapter/five
sample tests, warnings-denied rustdoc and both whitespace checks. All 222
sample lines match quality input 3102175. Raw metadata/logs identify the exact
checkout and connector step tuples agree; independent Codex accepts the evidence.
Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100,
runner 2.338.2 and image 20261123.321.1 match input. Local Cargo remains 1.98.0.

The [focused quality review](CODE_QUALITY_REVIEW.md) records eighteen local
Python tests, complete same-tool before/after reports, and twelve identical
independent callback-consumer tests. The Python tool is outside this CI job;
no dependency, workflow or toolchain change is made to the Cargo baseline.
Complete root/independent review accepts the 21-file increment. Outside CI,
66 Rust files/33,854 physical/1,682 comment-only lines have zero width findings
and three unchanged fulfilled expectations; all four Python files pass shape
review. Fourteen changed documents render correctly, and 958 relative paths,
104 fragments and 324 exact Rust test references resolve. The final evidence-only
head receives separate document/diff/hosted review in automation memory.

## Command-driven configuration checkpoint — 2026-12-01

Implementation 904115831292fac02c77b96e1a10baf0aa58d14d passes exact
[main push run 46531515613](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46531515613),
job 142246368210, all 20 steps: 365 workspace tests, separate 14 adapter/five
sample tests, warnings-denied rustdoc and both whitespace checks. All 222 sample
lines match input run 46378152685. Raw metadata/logs identify the exact checkout;
connector step tuples agree. Independent Codex accepts the hosted evidence.

Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100,
runner 2.338.2 and image 20261123.321.1 match input. Local checks remain
separately on Rust/Cargo 1.98.0. No toolchain/configuration change is needed.
The [focused review](CONFIGURATION_COMMANDS_REVIEW.md) records ten focused
and ten identical independent binary tests, source/metadata/hash and 16-line
stdout equality. Complete root/independent source/document review accepts the
14-file increment. Outside CI, 66 Rust files/33,831 physical/1,682 comment-only
lines have zero width findings and three unchanged fulfilled expectations.
All 12 changed documents pass rendered content/structure review; 942 relative
paths, 103 fragments and 324 exact test references resolve. Final evidence-only
publication receives separate review/hosted inspection in automation memory.

## Dispatch-time configuration checkpoint — 2026-11-30

Implementation fd89f3d6c4fbe15da5c25b612236f35712503c5e passes exact
[main push run 46377541536](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46377541536),
job 141708502324, all 20 steps: 355 workspace tests, separate 14 adapter/five
sample tests, warnings-denied rustdoc and both whitespace checks. All 222
combined-sample stdout lines match input run 46148968742. Raw metadata/logs
confirm the exact checkout; connector step tuples agree.

Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0-stable, Clippy 0.1.100,
runner 2.338.2 and image 20261123.321.1 match input. Local checks remain
separately on Rust/Cargo 1.98.0. No toolchain, workflow, lint or dependency
change is needed.

The [focused review](MESSAGE_CONFIGURATION_REVIEW.md) records seven focused
and identical independent consumer tests, exact source/metadata/hash, negative
and corrected borrowing probes and full Codex source/diff acceptance. Outside
CI, whole-tree review finds 65 Rust files/32,986 physical/1,675 comment-only
lines with zero width findings and three unchanged expectations. All 12 changed
documents pass rendered content/structure review; 922 relative paths,
102 fragments and 314 exact test references resolve. This evidence-only
completion receives separate complete review and exact hosted inspection;
final results remain in automation memory.

## Configuration-input checkpoint and toolchain re-audit — 2026-11-29

Implementation `b76e50a4e39113d756ac229968e7d8cbf4f91be6` passes exact
[main push run 46148646179](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46148646179),
job 140990126697, all 20 steps: 347 workspace tests, separate 14 adapter/five
sample tests, warnings-denied rustdoc and both whitespace checks. All 222
combined-sample stdout lines match input run 46005732663. Connector steps agree
with raw metadata/logs and the exact logged checkout.

Hosted Rust advances from 1.100.0 to 1.100.1, compiler
`20ddd0171 2026-11-25`; Cargo is 1.100.1 `3acc79c0c 2026-11-05`, rustfmt
1.11.0-stable and Clippy 0.1.100 use `20ddd01716 2026-11-25`.
Runner 2.338.2 and image `20261123.321.1` match input. Local checks remain
separately on Rust/Cargo 1.98.0; no local 1.100.1 execution is claimed.

The required configuration and whole-tree re-audit retains stable
max_width = 100, comment-only width 80, Clippy's denied 60-line trigger,
unsafe prohibition, warnings-denied rustdoc and all three unchanged fulfilled
item expectations. Hosted all-target formatting/build/Clippy checks pass on
the new toolchain. Manual source/configuration review and the repeated audit
cover 64 Rust files / 32,191 physical lines / 1,643 comment-only lines, with
zero width findings. No source, waiver, lint configuration or workflow change
is needed for the upgrade.

The [focused review](CONFIGURATION_INPUT_REVIEW.md) records exact public-only
source, eight focused/independent tests, metadata, bytes/SHA256, seven-line
stdout and four actual-file cases in both binaries. Root and independent
Codex accept the complete 14-file implementation. Its 12 rendered documents,
900 relative paths, 102 fragments and 307 exact test references pass review
outside CI. This evidence-only completion receives separate complete review
and exact hosted inspection; final results remain in automation memory.

## Startup/cleanup consumer checkpoint — 2026-11-28

Implementation `df30c44b9201e74f56904da4d4f23cadbd2fb156` passes exact
[main push run 46005118740](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/46005118740),
job 140526235236, all 20 steps: 339 workspace tests, separate 14 adapter/five
sample tests, warnings-denied rustdoc and both whitespace checks. All 222
combined-sample stdout lines match input run 45933553084. Hosted Rust/Cargo
1.100.0, rustfmt 1.11.0-stable, Clippy 0.1.100, runner 2.338.2 and image
`20261123.321.1` match input. Local execution remains on Rust/Cargo 1.98.0.
Connector job steps agree with saved raw metadata/logs and exact checkout.

The [focused review](STARTUP_CLEANUP_REVIEW.md) records identical public-only
independent source, seven focused/independent tests, metadata, exact bytes/
SHA256 and ten-line stdout. Root and independent Codex accept the complete
14-file increment. Whole-tree review covers 63 Rust files / 31,617 physical
and 1,637 comment-only lines, zero width findings and three unchanged fulfilled
expectations. All 12 changed documents pass rendered content/structure review;
880 relative paths, 101 fragments and 299 unique exact test references resolve.
These reviews remain outside CI. No library API, dependency, lint or workflow
change is introduced. Evidence-only completion receives separate complete
review and exact hosted inspection; final results remain in automation memory.

## Host elapsed-clock checkpoint — 2026-11-27

Implementation `94db1becd473fe597d69ab2feed4671c0dbf4a94` passes exact
[main push run 45933189182](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/45933189182),
job 140290281493, all 20 steps: 332 workspace tests, 14 adapter/five sample
tests, warnings-denied rustdoc and both whitespace checks. All 222 combined-
sample stdout lines match input run 45783611865. Hosted Rust/Cargo 1.100.0,
rustfmt 1.11.0-stable, Clippy 0.1.100, runner 2.338.2 and Windows image
`20261116.315.1` match that input. Local tooling remains Rust/Cargo 1.98.0.

The [focused review](HOST_CLOCK_REVIEW.md) records independent public-consumer
tests/run/metadata, exact source bytes/SHA256 and complete Codex review. The
whole-tree audit covers 62 Rust files / 31,021 physical and 1,625 comment-only
lines, zero width findings and three unchanged fulfilled expectations. All 12
implementation documents pass rendered content/structure review. These checks
remain outside CI; no new dependency, checker, lint or workflow policy is added.
The live binary is verified locally and independently; hosted workspace tests
cover the same source's three tests. Evidence-only completion receives separate
review and exact hosted inspection, with final results in automation memory.

## Returned-stop diagnostics checkpoint — 2026-11-26

Implementation `a81111c3e0293b6581931aa17745e633aeefdb56` passes exact main
[push run 45783032972](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/45783032972),
job 139782868369, all 20 steps: 324 workspace tests, 14 adapter/five sample
tests, warnings-denied rustdoc and both whitespace checks. Combined sample
stdout matches all 222 input lines. Hosted Rust/Cargo 1.100.0, rustfmt
1.11.0-stable, Clippy 0.1.100 and runner 2.338.2 match input run 45556097802;
the Windows image advances from `20261116.315.1` to `20261123.321.1`.
Local tooling remains separately on Rust/Cargo 1.98.0. Configuration and
whole-tree review preserve the existing source policy without new waivers.
The [focused review](STOP_FAILURE_EVENTS_REVIEW.md) records public-consumer,
source-form, complete diff and rendered-document evidence outside CI. This
record-only completion receives separate review and exact hosted inspection.

## Runnable command-session checkpoint — 2026-11-05

Implementation 3d171dc22d9c2661baf4d077871ebc60cad83003 is published by ordinary
fast-forward to origin/main; the committed patch equals the accepted staged
patch exactly. Exact [push run 41855764215](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/41855764215),
job 126663830711, passes all 20 steps: 253 workspace tests including ten new session
cases and unchanged earlier consumers, 14 adapter/five sample tests,
warnings-denied rustdoc, both whitespace checks and the unchanged 222-line sample.
Root and independent verification_support accept actual checkout/log/source
metadata and the hosted result. Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable,
Clippy 0.1.99, runner 2.338.2 and windows-2025-vs2026 image 20261030.294.1
match the input run. Local tools remain separate on 1.98.0. This record-only
completion changes no source or configuration and receives separate complete
review, publication and exact hosted inspection in automation memory/report.

Whole-tree source/configuration review retains the existing policy: 55 Rust
files, 25,153 physical/1,371 comment-only lines, zero width findings and three
unchanged fulfilled expectations. Source/waiver/link/test-reference and the
implementation's 12 rendered-document content/structure reviews remain outside
CI; see
[the focused record](COMMAND_SESSION_REVIEW.md). The example is test-enabled,
so the existing workspace command executes its ten tests without workflow
changes. No library API, dependency or lint-policy change is introduced.

## Bounded command-result checkpoint — 2026-11-04

Implementation 4ee3c5091ff49e85b9c9595958e040c051f8bec5 passes exact main push
[run 41641979417](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/41641979417),
job 125937510804. All 20 steps pass: 243 workspace tests including 14 correlated
consumer cases and 12 unchanged callback tests, 14 adapters/five sample tests,
warnings-denied rustdoc, both whitespace checks and unchanged 222-line sample.
Root and independent verification_review inspect raw checkout/log/source evidence.
Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99 and runner 2.338.2
match input run 41451380499. The windows-2025-vs2026 image advances from
20261021.278.1 to 20261030.294.1; an additional image-equality probe fails on
that drift while the baseline passes. Local tools remain 1.98.0/rustfmt
1.9.0-stable/Clippy 0.1.98. The whole-tree source/waiver/link/test-reference,
rendered-document and complete root/independent review remain outside CI; see
[the focused result record](COMMAND_RESULTS_REVIEW.md). No workflow, library API
or dependency changes. Record-only completion receives its own exact hosted
inspection in automation memory/report.

## Correlated-command checkpoint — 2026-11-03

Implementation 34514bd98bb671fadb2863f5d12492b54297e37c passes exact main push
[run 41450862997](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/41450862997),
job 125295426494. All 20 steps pass: 236 workspace tests including seven new
correlation regressions and 12 original callback tests, 14 adapter/five sample
tests, warnings-denied rustdoc, both whitespace checks and unchanged 222-line
sample. Root raw metadata/log inspection confirms the actual checkout/results.
Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99, runner 2.338.2
and windows-2025-vs2026 image 20261021.278.1 match input run 41310258543.
Local tools remain 1.98.0/rustfmt 1.9.0-stable/Clippy 0.1.98. Whole-tree source,
waiver/link/test-reference/rendered-document and complete root/independent Codex
review remain outside CI; see [the focused record](CORRELATED_COMMANDS_REVIEW.md).
No workflow, library API or dependency changes. Record-only completion receives
its own exact hosted inspection in automation memory/report.

## Callback-cancellation checkpoint — 2026-11-02

Implementation 38e1d9ab8c5548ce5cabf2356b5af161ec2e044b passes exact main push
[run 41309924576](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/41309924576),
job 124857958410. All 20 steps pass: 229 workspace tests including five new
cancellation regressions and seven retained callback tests, 14 adapter/five
sample tests, warnings-denied rustdoc, both whitespace checks and unchanged
222-line sample. Root raw metadata/log inspection confirms checkout and results.
Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99, runner 2.338.2
and windows-2025-vs2026 image 20261021.278.1 match input run 41204977193.
Local tools remain 1.98.0/rustfmt 1.9.0-stable/Clippy 0.1.98. Source/waiver/link/
rendered-document and complete root/independent Codex diff review remain outside
this CI job; see [the focused record](CALLBACK_CANCELLATION_REVIEW.md).
Record-only completion receives exact hosted inspection in automation memory.

## Callback-publication checkpoint — 2026-11-01

Implementation e2ad3484530091e9b51e5f61ead43318187e802e passes exact main push
[run 41204737701](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/41204737701),
job 124547413239. All 20 steps pass: 224 workspace tests including seven new
callback-publication regressions, separate 14 adapter/five sample tests,
warnings-denied rustdoc, both whitespace checks and unchanged 222-line sample.
Root raw checkout/result/tool/image logs and connector summaries agree.
Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99 and runner 2.338.2 match
the input run at 3d547b75cdae424b123927fde09a915299b940a8. This job's
windows-2025-vs2026 image is 20261021.278.1; input used 20261030.294.1. Local
Rust 1.98.0 remains separate. No workflow/dependency/waiver change. Full source
and rendered-document review retains the source policy. The
[focused record](CALLBACK_PUBLICATION_REVIEW.md) gives source identities,
independent consumer verification and actual Codex review. Record-only completion
receives its own hosted inspection, with implementation source unchanged.

## Development branch direction — 2026-10-31

The user selected `main` for continued development and verified ordinary source
publication. The workflow push filter changes from codex/nightly to main;
pull-request/manual triggers, permissions, actions and all command bodies remain
unchanged. Existing exact-revision records below retain their original scope.
Reviewed actionlint 1.7.12 passes; the retained archive matches the recorded
SHA256. All 16 nonempty PowerShell bodies parse as unchanged single native
commands, preserving existing wrapper failure propagation. The locked local
baseline passes 217 workspace tests, including warnings-denied Clippy/rustdoc.
Whole-tree source and changed rendered documents pass review. Configuration
0de96233f8a3dec98b347ba93e942ff4f0160387 is published by ordinary fast-forward
to origin/main; exact main push
[run 41136002509](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/41136002509),
job 124338483258 passes all 20 steps: 217 workspace/14 adapter/five sample tests,
warnings-denied rustdoc, both whitespace checks and unchanged 222-line sample.
Root raw metadata/logs and connector steps agree. Rust/Cargo 1.99.1, rustfmt
1.10.0-stable, Clippy 0.1.99 and image 20261021.278.1 match prior evidence;
runner is now 2.338.2. See [the plan](../../PLANS.md) for ancestry, actual Codex
review and automation-setting preservation. Record-only completion receives its
own exact hosted inspection in automation memory/report, with source unchanged.

## Selective-publication checkpoint — 2026-10-31

Implementation f57819985c3f0320f992c9b237324edc83874733 passes exact
[run 41061628585](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/41061628585),
job 124082536243. All 20 steps pass: 217 workspace tests including nine new
selective-publication tests, separate 14 adapter/five sample tests, warnings-denied
rustdoc, both whitespace checks and unchanged 222-line combined sample. Root
actual raw checkout/result/tool/image logs and connector steps agree.
Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99, runner 2.338.0 and
windows-2025-vs2026 image 20261021.278.1 match input. Local Rust/Cargo 1.98.0
checks remain separate. Source-quality configuration/whole-tree review retains
policy without waiver changes. No workflow or dependency changes. The
[focused review](SELECTIVE_PUBLICATION_REVIEW.md) records source identity,
independent consumer, complete Codex review and limits. Evidence-only completion
receives its own exact hosted inspection; it changes no implementation.

## Execution contract

[ADR-0023](../adr/0023-host-ci-baseline.md) selects one
[workflow](../../.github/workflows/ci.yml) for the existing Windows host
baseline. The job uses stable Rust, explicit rustfmt/Clippy installation,
warnings-denied rustdoc, and one native command per PowerShell step.

The initial unlocked AGENTS.md baseline passed before changes. These workflow
command bodies also passed locally with `RUSTUP_TOOLCHAIN=stable` and
`RUSTDOCFLAGS=-D warnings`:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo test --locked --test host_adapters
cargo test --locked --test host_sample
cargo doc --locked --workspace --all-features --no-deps
cargo run --locked --example host-echo
git show --format= --check --diff-merges=first-parent HEAD
git diff --check
```

The suite has 115 passing tests, including 14 adapter and five sample tests;
the focused reruns do not increase that total. The executable prints the three
documented command/telemetry records and its structured scenario report.
`--locked` checks the tracked dependency resolution without selecting an MSRV
or freezing the compiler. Cargo.toml, Cargo.lock, and all Rust source are
unchanged from `634941453be2503371d962f5d80ec865448a730a`.

`git rev-parse HEAD`, `rustc --version --verbose`, `cargo --version`,
`cargo fmt --version`, and `cargo clippy --version` passed. Local replay uses
the already-installed stable rustc/cargo 1.98.0, rustfmt 1.9.0-stable, and
Clippy 0.1.98. The hosted rustup installation command is syntax/help-reviewed,
not executed locally; this run does not upgrade the user's toolchain.

## Workflow validation

Use the upstream actionlint 1.7.12 standalone executable to check this workflow:

```text
actionlint -color .github/workflows/ci.yml
```

The temporary Windows amd64 release archive is verified against the upstream
SHA256 checksum
`6e7241b51e6817ea6a047693d8e6fed13b31819c9a0dd6c5a726e1592d22f6e9`.
Its source/version provenance is recorded in
[the source register](../research/SOURCES.md). This is a local workflow
maintenance check, not a new CI action, runtime dependency, Rust source-shape
gate, or proof that GitHub will execute a job. PowerShell parsing and bounded
failure/whitespace probes complement static workflow validation; exact results
are recorded in the
[completed CI plan at c472c57](https://github.com/LunaMeerkats/flight-software-framework/blob/c472c57c1aa241d821b891674ba25f42b25ae723/PLANS.md).
This immutable reference preserves the evidence as the active plan advances.

The committed whitespace command checks a root or tip commit, or a merge
against its first parent. A push containing multiple commits does not get
per-intermediate-commit whitespace coverage. The separate working-tree check
does not inspect unchanged committed content. No branch protection or required
check policy is configured by adding this file.

## First hosted acceptance — 2026-09-12

The source and CI workflow were published by ordinary fast-forward push under
the user's standing permission. The first
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/34697541024)
completed successfully with one Windows job and all 20 steps successful.

- Event: `push`; workflow and logged checkout revision:
  `abb1293790136128d5f27d8c48c1e3d98a355540`.
- Workflow label: `windows-2025`. Actual setup log image:
  `windows-2025-vs2026`, image version `20260907.229.1`, runner `2.337.0`.
- rustc 1.98.1 (`48a229cea`, 2026-09-01), Cargo 1.98.1
  (`797e8a9bc`), rustfmt 1.9.0-stable, Clippy 0.1.98.
- Checkout, stable installation, version logging, format, check, Clippy,
  workspace tests (115), adapter tests (14), sample tests (five), rustdoc,
  executable sample, both whitespace checks, and runner cleanup all passed.
- The sample log has the exact documented 0, 42, and 100 command/telemetry
  records. The shared-driver tests establish the structured scenario outcomes.

The hosted toolchain is newer than the unchanged local 1.98.0 installation.
The all-target hosted fmt/Clippy/check baseline revalidates the selected
configuration. Companion whole-tree review covers all 32 Rust files, no physical
or comment-only width findings, and three unchanged fulfilled expectations.
No new source-form debt, suppression, dependency, or toolchain pin is introduced.
Conditional ADR-0018/0019 probes are unchanged and not separately rerun.

This is exact-revision CI evidence, not human code review or a v0.1 release.
The later documentation commit records the result without changing Rust,
Cargo files, lint configuration, or the workflow. Its CI result must still be
assessed separately rather than inherited from this run.

## Hosted toolchain re-audit — 2026-10-03

The returned-stop checkpoint at
`cd7318e0bfdcedb33610e887cfd794f90d6f16cf` passes
[push run 37018451102](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/37018451102).
The workflow is the unchanged tracked `.github/workflows/ci.yml` at that
revision, and the `Record checkout` log contains that exact SHA. Its single
Windows job and every configured step complete successfully: 135 workspace
tests including the new regression, 14 focused adapter tests, five focused
sample tests, warnings-denied documentation, the sample executable, and both
whitespace steps. Focused reruns do not increase the workspace total.

Runner 2.337.0 uses `windows-2025-vs2026` image `20260925.250.1`. Stable now
resolves to rustc 1.99.0 (`b940084d7`, 2026-09-28), cargo 1.99.0
(`5f94df478`, 2026-08-27), rustfmt 1.10.0-stable, and Clippy 0.1.99. Local
execution remains on Rust/Cargo 1.98.0, rustfmt 1.9.0-stable, and Clippy
0.1.98; no local 1.99.0 execution or toolchain installation is claimed.

AGENTS.md requires a configuration and whole-tree source re-audit when the
active toolchain changes. The re-audit retains the existing policy:

- `rustfmt.toml` still contains stable `max_width = 100`; the exact hosted
  `cargo fmt --all -- --check` accepts every existing target's formatting.
- `clippy.toml` still sets the local 60-line threshold. All targets inherit
  the workspace `too_many_lines = "deny"` policy; hosted Clippy with warnings
  denied passes, including all three unchanged item-level expectations.
- The separate manual review covers all 33 handwritten Rust files and their
  module organization, names, progressive reading order, and invariants.
  Physical/comment-width review finds zero violations and no block comments.
  No `allow` attribute, broad waiver, threshold change, or exclusion is added.
- Safe-Rust policy remains `unsafe_code = "forbid"`. No production, manifest,
  lockfile, lint configuration, or workflow change is needed for this re-audit.

The [stop-failure review](STOP_FAILURE_REVIEW.md) records behavior and limits.
This is exact-revision hosted and autonomous source-review evidence, not an
MSRV, toolchain pin, human v0.1 acceptance, or operational suitability claim.

## Evidence for subsequent hosted runs

The initial configuration checkpoint was local only. The user's subsequent
2026-09-12 approval authorizes verified source pushes without per-push human
review, as recorded in AGENTS.md. To close the hosted CI gate, record:

1. The run URL, event, workflow revision, and logged checkout SHA. For a PR,
   identify the tested merge SHA and its base/head; do not project that result
   onto another head or a later merge.
2. Runner image identity from the setup log, compiler/tool versions, and the
   conclusion of every required step, including the full test count and sample.
3. Any toolchain drift re-audit of the whole source tree required by AGENTS.md.
4. Failures, skipped/cancelled checks, fork approval holds, or absent jobs as
   incomplete evidence. A successful local command replay is not a hosted run.

The CI job automates Cargo checks, the sample, and whitespace only. Relative
Markdown links, rendered-document inspection, physical/comment-only Rust
widths, naming/cohesion, reasoned expectations, and complete-diff review remain
local review responsibilities. ADR-0018/0019 standalone probes remain required
when those decisions or probes change; Cargo does not discover them, and this
workflow does not claim to execute them. Recorded entry-point, dependency,
scope, and architecture reviews remain host v0.1 evidence gates. The user's
2026-10-08 [delegation](../adr/0024-autonomous-host-review-authority.md) permits
routine entry-point/architecture acceptance through documented autonomous
review; it does not establish human review or authorize releases/deployment.

## Autonomous host milestone review — 2026-10-09

The [completed host review](HOST_V0_1_REVIEW.md) uses input
`ba42f800d0b74637b28c833a55192fc541912fe5`. Fresh local locked checks pass
141 workspace tests, 14 focused adapters, five focused sample tests, the sample
executable, and warnings-denied documentation. Codex reviews source form,
resource/failure/API contracts, provenance, dependencies, and entry-point scope.
These local/manual reviews remain distinct from hosted execution.

[Input run 37675969512](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/37675969512)
is freshly confirmed successful at its exact logged checkout: one Windows job
and all 20 reported steps. Runner 2.337.0, image `windows-2025-vs2026`
`20260925.250.1`, Rust/Cargo 1.99.0, rustfmt 1.10.0-stable, and Clippy 0.1.99
match the prior policy re-audit. Local tools remain on 1.98.0. The actual review
closes routine host milestone gates; it does not create human-reviewed or
release-ready status. The review's documentation revisions need their own CI.

Review checkpoint `44f85edd4ae8fdcfb6fbcb34b59cea7478d496cb` is published.
[Push run 37782350928](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/37782350928)
passes its exact logged checkout, all 20 reported steps, 141 workspace tests,
14 focused adapters, five sample tests, warnings-denied documentation, the
executed sample and whitespace. Runner/image/tools match the reviewed input.
This follow-up records that exact checkpoint; its own later revision must be
assessed separately, rather than inheriting the checkpoint's pass.

## Finite message-sequence checkpoint — 2026-10-10

The [sequence review](MESSAGE_SEQUENCE_REVIEW.md) records checkpoint
`82078b3656481ec9527aaa059e159ca446c54aec` and its finite-domain limits.
[Push run 37935055379](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/37935055379)
passes the exact logged checkout, one Windows job 113834907623 and all 20
reported steps. Logs confirm 142 workspace tests, including the new
publication/dequeue model, separate 14 adapter/five sample tests,
warnings-denied rustdoc, executed sample and both whitespace checks.

Runner 2.337.0, windows-2025-vs2026 image 20260925.250.1, Rust/Cargo 1.99.0,
rustfmt 1.10.0-stable and Clippy 0.1.99 match the existing reviewed source
baseline. Fresh local checks remain on 1.98.0, with zero source-policy drift.
The workflow is unchanged. The dated ADR-0023 default-branch revisit confirms
main contains the same workflow while nightly push/PR triggers remain intact.
No manual dispatch or settings change was performed in this run. This evidence
follow-up needs its own exact-head CI; it does not inherit this checkpoint pass.

## Runtime lifecycle sequence checkpoint — 2026-10-11

The [runtime sequence review](RUNTIME_MESSAGE_SEQUENCE_REVIEW.md) records
checkpoint `c3eaa10cb013d1d4f5dbd11f6f0c4a3d4d98d37b` and its successful-callback
finite domain. It adds one integration target without changing production or CI.
[Push run 38054603275](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38054603275)
passes the exact logged checkout, one Windows job 114220376706 and all 20
reported steps. Logs confirm 143 workspace tests including the new lifecycle
model, separate 14 adapters/five sample tests, warnings-denied rustdoc, the
executed sample and both committed-tip/working-tree whitespace checks.

Runner 2.337.0, windows-2025-vs2026 image 20260925.250.1, Rust/Cargo 1.99.0,
rustfmt 1.10.0-stable and Clippy 0.1.99 match the prior reviewed hosted baseline.
Fresh locked local checks remain on 1.98.0. Source review finds no width,
configuration or waiver drift. Conditional ADR probes and actionlint are
unchanged and not triggered; the hosted job still runs both focused host
targets and the sample. This evidence follow-up needs separate exact-head CI,
and does not inherit the checkpoint's pass or establish human review.

## Runtime ordinary-work failure sequence checkpoint — 2026-10-12

The [failure sequence review](RUNTIME_WORK_FAILURE_SEQUENCE_REVIEW.md) records
checkpoint `d40cd8f3810e41dc5b97e895c21df5bb9635de57` and both-role finite limits.
[Push run 38141934356](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38141934356)
passes its exact logged checkout, Windows job 114477390027 and all 20 steps.
Logs confirm 144 workspace tests including the new model, separate 14 adapters/
five sample tests, warnings-denied rustdoc, the complete executed sample report
and both whitespace checks. Root and parallel Codex final_review inspect raw
logs and job JSON separately from local verification; source/document/diff
review remains a local obligation.

Runner 2.337.0, windows-2025-vs2026 image 20260925.250.1, Rust/Cargo 1.99.0,
rustfmt 1.10.0-stable and Clippy 0.1.99 match the existing hosted baseline.
The companion local source review covers 36 Rust files/13,935 lines with no width,
configuration or waiver changes. Local execution remains on 1.98.0. Production,
dependencies and workflow are unchanged. Conditional ADR probes and actionlint
are not triggered; the hosted job still executes both focused host targets and
the sample. This later evidence follow-up requires its own exact-head hosted
result rather than inheriting the checkpoint's pass.

## Runtime message-callback failure sequence checkpoint — 2026-10-13

The [message-failure sequence review](RUNTIME_MESSAGE_FAILURE_SEQUENCE_REVIEW.md)
records checkpoint `fe40d592eb434a0730eac8c14744361e9d685200`, both fault roles
and its separate reduced dispatch domain. It adds one integration target without
changing production, dependencies or workflow.
[Push run 38253819562](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38253819562)
passes exact logged checkout, Windows job 114826598201 and all 20 reported steps.
Logs confirm 145 workspace tests including the new model, separate 14 adapters/
five sample tests, warnings-denied rustdoc, the exact unchanged full sample report
and both whitespace checks. Root and parallel Codex evidence_review inspect
raw logs/job JSON separately from local verification.

Runner 2.337.0, windows-2025-vs2026 image 20260925.250.1, Rust/Cargo 1.99.0,
rustfmt 1.10.0-stable and Clippy 0.1.99 match the existing hosted baseline.
The companion whole-tree review covers 37 Rust files/14,480 physical lines, no
width/configuration/waiver drift and three unchanged fulfilled expectations.
Local execution remains on 1.98.0. Conditional ADR probes and actionlint are
unchanged and not triggered; hosted CI still executes both focused host targets
and the sample. This later evidence follow-up requires its own exact-head hosted
result rather than inheriting the checkpoint's pass.

## Messaging-owned schedule sequence checkpoint — 2026-10-14

The [schedule sequence review](MESSAGING_SCHEDULE_SEQUENCE_REVIEW.md) records
checkpoint `0ca95560041f249911eb9d107cedd06f731ea159`: both fault positions,
fixed physical agenda, manual-time/publication/attempt histories through length
eight and supplemental healthy work/FIFO observations. Production, dependencies
and workflow are unchanged.
[Push run 38403821340](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38403821340)
passes its exact logged checkout, Windows job 115318053007 and all 20 steps.
Raw logs confirm 146 workspace tests including the new model, separate
14 adapters/five sample tests, warnings-denied rustdoc, the exact unchanged
full sample report and both whitespace checks. Root and parallel Codex
baseline_review inspect raw JSON/logs separately from local verification.

Runner 2.337.0, windows-2025-vs2026 image 20260925.250.1, Rust/Cargo 1.99.0,
rustfmt 1.10.0-stable and Clippy 0.1.99 match the reviewed input. Companion
whole-tree source/configuration review covers 38 Rust files/15,084 lines, zero
width findings and three unchanged fulfilled expectations. Local execution
remains on 1.98.0. Conditional ADR probes/actionlint are unchanged and not
triggered; hosted CI still executes both focused host targets and the sample.
Any later documentation revision requires its own completed exact-head hosted
result; inspect the current branch head rather than inheriting this checkpoint.

## Standalone configuration sequence checkpoint — 2026-10-15

The [configuration sequence review](CONFIGURATION_SEQUENCE_REVIEW.md) records
checkpoint `56a68a0c7c860dee02ac42e441f9857421aad164`: one table with bound two,
accepted/rejected replacement and consume-once rollback histories through length
six, plus distinct retained-history/revision probes. Production, dependencies
and workflow are unchanged.
[Push run 38569938802](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38569938802)
passes exact logged checkout, Windows job 115872183297 and all 20 steps.
Raw logs confirm 147 workspace tests including the model, separate 14 adapters/
five sample tests, warnings-denied rustdoc, all 222 unchanged sample report lines
and both whitespace checks. Root and parallel Codex baseline_review inspect
raw JSON/logs separately from local checks and source/document/diff review.

Runner 2.337.0, windows-2025-vs2026 image 20260925.250.1, Rust/Cargo 1.99.0,
rustfmt 1.10.0-stable and Clippy 0.1.99 match the reviewed input. Companion
whole-tree source/configuration review covers 39 Rust files/15,333 lines, zero
width findings and three unchanged fulfilled expectations. Local execution
remains on 1.98.0. Conditional ADR probes/actionlint are unchanged and not
triggered; hosted CI still executes both focused host targets and the sample.
This later evidence follow-up preserves source and requires its own completed
exact-head hosted result rather than inheriting the checkpoint's pass.

## Direct-runtime configuration/work sequence checkpoint — 2026-10-16

The [runtime configuration sequence review](RUNTIME_CONFIGURATION_SEQUENCE_REVIEW.md)
records checkpoint `283b07c280746dd6ac7c26b60bdaf0ab14e5bad3`: two initially
Running applications, bound-two configuration, selected/peer work and selected
stop/restart through length five for both selected indices, plus separate
terminal probes. Production, dependencies and workflow are unchanged.
[Push run 38739984030](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38739984030)
passes exact logged checkout, Windows job 116438836697 and all 20 steps.
Raw logs confirm 148 workspace tests including the model, separate 14 adapters/
five sample tests, warnings-denied rustdoc, all 222 unchanged sample report lines
and both whitespace checks. Root and parallel Codex baseline_review inspect
raw JSON/logs separately from local checks and source/document/diff review.

Runner 2.337.0, windows-2025-vs2026 image 20260925.250.1, Rust/Cargo 1.99.0,
rustfmt 1.10.0-stable and Clippy 0.1.99 match the reviewed input. Companion
whole-tree review covers 40 Rust files/15,912 lines, zero width findings and
three unchanged fulfilled expectations. Local execution remains on 1.98.0.
Conditional ADR probes/actionlint are unchanged and not triggered; hosted CI
still executes both focused host targets and the sample. This later evidence
follow-up preserves source and requires its own completed exact-head hosted
result rather than inheriting the checkpoint pass.

## Standalone event history and toolchain checkpoint — 2026-10-17

The [event sequence review](EVENT_QUEUE_SEQUENCE_REVIEW.md) records checkpoint
`7137e924819b8cc35f0c4f3464f80c3d8df1b149`: capacities one, two and three,
mixed emission/dequeue histories through length eight, separate terminal drains
and selected compiling fault sensitivity. Production, dependencies, lint and
workflow remain unchanged.
[Push run 38905783350](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38905783350)
passes exact logged checkout, Windows job 116988877022 and all 20 reported steps.
Raw logs confirm 149 workspace tests including the new model, separate 14 adapter/
five sample tests, warnings-denied rustdoc, all 222 unchanged sample report lines
and both whitespace checks. Root and independent Codex source_review inspect
raw JSON/logs separately from local checks and source/document/diff review.

Hosted Rust/Cargo changes from 1.99.0 to 1.99.1; compiler commit 58cf8f9c3 is
dated 2026-10-13. Rustfmt is 1.10.0-stable and Clippy 0.1.99 at that compiler
commit. Runner 2.337.0 uses windows-2025-vs2026 image 20261007.264.1 instead of
20260925.250.1. The required configuration and whole-tree source re-audit accepts
stable max_width=100, comment-only review at 80, too-many-lines-threshold=60,
unsafe_code=forbid and the individually selected too_many_lines deny lint.
All-target hosted Clippy completes with warnings denied and three fulfilled
existing expectations. No new lint group, waiver, exclusion or source change is
needed. The companion source audit covers 41 Rust files/16,117 physical lines/
1,120 comment-only lines with zero width findings. This retains the current
policy without claiming toolchain pinning or a minimum supported Rust version.

Local tools remain Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and Clippy 0.1.98;
there is no local 1.99.1 execution claim. Conditional ADR probes/actionlint are
unchanged and not triggered; hosted CI executes its configured host/sample
checks. Ignored raw evidence remains under target/review-2026-10-17-events.
This documentation follow-up preserves Rust/configuration/workflow blobs and
requires its own exact-head hosted result rather than inheriting this checkpoint.

## Direct-runtime failure-event history checkpoint — 2026-10-18

The [runtime event sequence review](RUNTIME_EVENT_SEQUENCE_REVIEW.md) records
checkpoint `9fc7e0240b36f7eca76f81c5b48030ff8904a338`: two distinct first-work
failures, a healthy peer, event capacities one/two with an older diagnostic, and
mixed work/time/dequeue/explicit rejected-event retry histories through length
five. Production, dependencies, lint and workflow remain unchanged.
[Push run 39035017652](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39035017652)
passes exact logged checkout, Windows job 117402970574 and all 20 steps. Raw logs
confirm 150 workspace tests including the model, separate 14 adapter/five sample
tests, warnings-denied rustdoc, all 222 unchanged sample report lines and both
whitespace checks. Root and independent Codex records_review inspect raw JSON/logs
separately from local checks and complete source/document/diff acceptance.

Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99, runner 2.337.0 and
windows-2025-vs2026 image 20261007.264.1 match the reviewed input. Companion
whole-tree review covers 42 Rust files/16,520 physical lines/1,129 comment-only
lines, zero width findings and three unchanged fulfilled expectations. Local
execution remains on 1.98.0. Conditional ADR probes/actionlint are unchanged and
not triggered; hosted CI executes its configured host/sample checks. Ignored raw
evidence remains under target/review-2026-10-18-work-events. This documentation
follow-up preserves source/configuration/workflow blobs and requires its own
exact-head hosted result rather than inheriting the checkpoint pass.

## Messaging-owned event history checkpoint — 2026-10-19

The [messaging event history review](MESSAGING_EVENT_SEQUENCE_REVIEW.md) records
checkpoint `27194287b8670b75efac05f3a3f0a7de38a312d5`: two initially Running
applications, inbox capacities [1,2], both fault roles, event capacities one/two
with an older diagnostic, and mixed publication/work/peer-dispatch/time/event-
dequeue/explicit retry histories through length five. Production, dependencies,
lint and workflow are unchanged.
[Push run 39130580285](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39130580285)
passes exact logged checkout, Windows job 117684735602 and all 20 steps. Raw logs
confirm 151 workspace tests including the model, separate 14 adapter/five sample
tests, warnings-denied rustdoc, all 222 unchanged sample report lines and both
whitespace checks. Root and independent Codex records_review inspect raw metadata/
logs separately from local source/document/diff acceptance.

Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99, runner 2.337.0 and
windows-2025-vs2026 image 20261007.264.1 match the reviewed input. Companion
whole-tree review covers 43 Rust files/17,101 physical lines/1,138 comment-only
lines, zero width findings and three unchanged fulfilled expectations. Local
execution remains on 1.98.0. Conditional ADR probes/actionlint are unchanged and
not triggered; hosted CI executes its configured host/sample checks. Ignored raw
evidence remains under target/review-2026-10-19-messaging-events. This later
documentation follow-up preserves source/configuration/workflow blobs and requires
its own exact-head hosted result rather than inheriting the checkpoint pass.

## Practical-library direction checkpoint — 2026-10-19

[ADR-0025](../adr/0025-practical-library-development.md) records the practical
reusable-library objective and autonomous progression beyond the v0.1 baseline.
Checkpoint `1e1dd96043494872dbf463642ad8e8d2becca61f` reconciles active guidance,
charter, roadmap and crate documentation; runtime behavior and APIs are unchanged.
The existing nightly prompt is updated and exactly read back with other settings
preserved. This is direction and documentation evidence, not consumer readiness.

[Push run 39247706648](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39247706648)
passes its exact logged checkout, Windows job 118043591010 and all 20 steps. Raw
logs confirm 151 workspace tests, separate 14 adapter/five sample tests,
warnings-denied rustdoc, the unchanged 222-line sample and both whitespace checks.
Root and independent Codex library_direction_review inspect raw hosted metadata/
logs separately from local source/diff review.

Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99, runner 2.337.0
and windows-2025-vs2026 image 20261007.264.1 match input. Local checks remain on
Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and Clippy 0.1.98. Whole-tree review
covers 43 Rust files/17,104 physical lines/1,138 comment-only lines, zero width
findings and three unchanged fulfilled expectations. Unchanged host/experiment/
workflow sources do not trigger extra conditional local probes; hosted CI runs
its configured host targets/sample. This documentation follow-up preserves source
and requires its own complete review and exact-head hosted result.

## Public-API quickstart checkpoint — 2026-10-20

[ADR-0026](../adr/0026-public-api-quickstart.md) selects one public-only example
and actual independent Cargo path-dependency verification. The manifest opts
three behavioral example tests into the existing workspace command; workflow
commands are unchanged. [The focused review](QUICKSTART_REVIEW.md) records exact
source identity, external-package evidence, actual Codex reviewers and limits.

Checkpoint `c772dd960fe45b8cbc440dd1101587e101d1244d` has successful
[push run 39258022861](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39258022861)
at the exact logged checkout, Windows job 118078130174 and all 20 steps. Raw logs
confirm 154 workspace tests including the three quickstart tests, separate 14
adapter/five sample tests, warnings-denied rustdoc, unchanged 222-line sample and
both whitespace checks. Hosted tools/image match input: Rust/Cargo 1.99.1,
rustfmt 1.10.0-stable, Clippy 0.1.99, runner 2.337.0 and windows-2025-vs2026
20261007.264.1. Local execution remains on 1.98.0. External consumer compilation,
tests and quickstart executable are local evidence, separate from hosted tests.
This documentation-only follow-up preserves source/manifest/workflow blobs and
receives its own review and exact-head CI rather than inheriting a hosted pass.

## Independent application composition checkpoint — 2026-10-21

[ADR-0027](../adr/0027-independent-application-composition.md) selects a public-only
consumer with two independently implemented applications and mission enum/error
composition. Its test-enabled example adds four regressions to the unchanged
workspace CI command. [The focused review](COMPOSITION_REVIEW.md) records actual
independent-package commands, matching source identity, Codex review and limits.

Checkpoint `d63d4f88d23a70cfd0fd4badf3efeba88ca3bb8d` has successful
[push run 39429032917](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39429032917)
at its exact logged checkout, Windows job 118648900866 and all 20 steps. Raw logs
confirm 158 workspace tests including all four new regressions, separate 14
adapter/five sample tests, warnings-denied rustdoc, both whitespace checks and
the unchanged 222-line sample output.

Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99 and runner 2.337.0
match input. The windows-2025-vs2026 image changes from 20261007.264.1 to
20261018.275.1. Fresh configuration/whole-tree review retains existing policy:
45 Rust files, 17,991 physical/1,155 comment-only lines, zero width findings and
three unchanged fulfilled expectations. Local execution remains Rust/Cargo
1.98.0; it does not establish a local 1.99.1 run. External consumer tests and
the new composition executable are local evidence; hosted workspace tests cover
the shared source through its four regressions. This documentation-only evidence
follow-up preserves source/manifest/workflow and receives its own complete
review and exact-head CI.

## Ordinary-work output consumer checkpoint — 2026-10-22

[ADR-0028](../adr/0028-host-mediated-work-output.md) selects ordinary-work
production through a bounded caller-owned pending record and explicit host
transfer to exactly one subscriber. The test-enabled standard example adds ten
regressions to the unchanged workspace CI command. The
[focused review](WORK_OUTPUT_REVIEW.md) records independent-package commands,
source identity, actual root/independent Codex review and evidence limits.

Checkpoint `f354ba2ad0061ce7687855cb8f166f0c543edd08` has successful
[push run 39605633954](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39605633954)
at its exact logged checkout, Windows job 119240975638 and all 20 steps. Raw logs
confirm 168 workspace tests including all ten new regressions, separate 14
adapter/five sample tests, warnings-denied rustdoc, both whitespace checks and
an exactly unchanged 222-line sample report compared with input run 39429862057.
Root and independent Codex independent_review separately inspect raw metadata/logs
and match the accepted source blob to the committed checkpoint.

Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable and Clippy 0.1.99 match input.
Runner changes from 2.337.0 to 2.338.0; windows-2025-vs2026 image 20261007.264.1
is unchanged. Local tools remain Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and
Clippy 0.1.98. Whole-tree source/configuration review retains existing policy:
46 Rust files, 18,794 physical/1,164 comment-only lines, no width findings and
three unchanged fulfilled expectations. External consumer compilation/tests/run
are separate local evidence; hosted workspace tests execute the shared example
source. No workflow, runtime API, dependency or licence change is introduced.
This documentation-only evidence follow-up receives its own review and exact
hosted inspection; no later revision inherits an unobserved pass.

## Runtime-issued ordinary-work identity checkpoint — 2026-10-24

[ADR-0029](../adr/0029-ordinary-work-identity.md) adds a read-only selected
identity to the existing work context. Eight public-only diagnostic consumer
tests run in the unchanged workspace command. The
[focused review](WORK_IDENTITY_REVIEW.md) records actual independent consumer
commands, source hashes, ownership/error scope, complete Codex review and limits.

Checkpoint `b3ebba331e73d2d4b46189accfc75e9ef9a6281b` passes exact
[push run 39959273438](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39959273438)
at its logged checkout, Windows job 120432846468 and all 20 steps. Raw logs
confirm 176 workspace tests including all eight new tests, separate 14 adapter/
five sample tests, warnings-denied rustdoc, both whitespace checks and the
222-line sample report exactly matching input run 39606324526. External-package
check/Clippy/test and metadata/hash inspection remain separate local evidence.

Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99 and runner 2.338.0
match input. Windows image changes from 20261018.275.1 to 20261021.278.1 under
windows-2025-vs2026. Source/configuration review retains existing policy across
47 Rust files, 19,499 physical/1,176 comment-only lines, no width findings and
three unchanged fulfilled expectations. Local tools remain Rust/Cargo 1.98.0,
rustfmt 1.9.0-stable and Clippy 0.1.98; no local hosted-toolchain pass is claimed.
Root and independent context_review inspect exact hosted evidence and unchanged
reviewed source identities. This six-document evidence follow-up preserves
source, manifest, lockfile, licences and workflow, receives complete document/
diff review and its own exact hosted inspection, and inherits no unobserved pass.

## Host-owned periodic release checkpoint — 2026-10-25

[ADR-0030](../adr/0030-host-owned-periodic-releases.md) adds an inline host-owned
release cursor without modifying either ordinary-work owner or finite one-shot
scheduling semantics. Ten public-only integration tests execute in the unchanged
workspace command. The [focused review](PERIODIC_WORK_REVIEW.md) records actual
independent-package commands, source hashes, Codex review and release/execution
boundaries.

Checkpoint `53ac9cb7a41af36a6f123be884399562db2ee245` passes exact
[push run 40097187490](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/40097187490)
at its logged checkout, Windows job 120881785371 and all 20 steps. Raw logs
confirm 186 workspace tests including all ten new regressions, separate 14
adapter/five sample tests, warnings-denied rustdoc, both whitespace checks and
the unchanged 222-line sample report compared with input run 39959863270.
Connector job/step summaries agree; root and independent Codex inspect actual
evidence and committed source identities. The controlled external consumer's
check/Clippy/ten tests and metadata/hash inspection remain separate local evidence.

Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99, runner 2.338.0
and windows-2025-vs2026 image 20261021.278.1 match input. Configuration/whole-tree
review retains existing policy across 49 Rust files, 20,260 physical and 1,241
comment-only lines, no width findings and three unchanged fulfilled expectations.
Local tools remain Rust/Cargo 1.98.0, rustfmt 1.9.0-stable/Clippy 0.1.98; no local
hosted-toolchain execution is claimed. This six-document completion/evidence
follow-up preserves source, manifests, lockfile, licences and workflow, receives
complete document/diff review and its own exact hosted inspection, and inherits
no unobserved pass.

## Explicit optional-event filtering checkpoint — 2026-10-27

RFF-LIB-REQ-006 and ADR-0031 add opt-in per-attempt severity admission, preserving
unfiltered queue outcomes and runtime failure reporting. The
[focused review](EVENT_FILTERING_REVIEW.md) records exact source identity,
local 193-test baseline, seven focused/seven identical external-consumer tests,
one guide doctest, metadata/hashes and complete autonomous source/diff review.

Checkpoint db994e776c68fb5432e646afb2ae5344cb2444e5 passes exact
[push run 40329281385](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/40329281385)
at its logged checkout, job 121594066549 and all 20 steps. Raw logs and connector
steps agree: 193 workspace tests including all seven new regressions, separate
14 adapter/five sample tests, warnings-denied rustdoc, both whitespace checks
and the unchanged 222-line sample compared with input run 40195931334.

Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99, runner 2.338.0
and windows-2025-vs2026 image 20261021.278.1 match input. Whole-tree source review
covers 50 Rust files, 20,707 physical and 1,271 comment-only lines, zero width
findings and three unchanged fulfilled expectations. The same source-quality
configuration remains appropriate; no dependency or workflow change is made.
Local tools remain 1.98.0 and no local hosted-toolchain execution is claimed.
The completion changes only evidence documents and receives separate complete
review and exact hosted inspection; the final revision/result is retained in
automation memory rather than claiming an inherited pass.

## Bounded host event presentation checkpoint — 2026-10-28

RFF-LIB-REQ-007 and ADR-0032 compose the public event APIs into a tested example
with fixed line storage and retained partial-write progress. The
[focused review](EVENT_OUTPUT_REVIEW.md) records the exact source, final local
201-test baseline, eight focused/eight identical independent-consumer tests,
metadata/hashes, runnable output and complete autonomous source/document review.

Checkpoint a47c5eafd7d822d53684dfa9f777da0d9f4b39b0 passes exact
[push run 40510502171](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/40510502171)
at its logged checkout, job 122210821488 and all 20 steps. Root raw logs and
connector step summaries agree: 201 workspace tests including all eight new
regressions, separate 14 adapter/five sample tests, warnings-denied rustdoc,
both whitespace checks and the unchanged 222-line combined sample compared with
input run 40329895459. Independent Codex output_review inspects actual logs,
metadata, source and remote head with no findings. Staged and committed patches
match exactly.

Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99, runner 2.338.0
and windows-2025-vs2026 image 20261021.278.1 match input. Whole-tree source review
covers 51 Rust files, 21,222 physical and 1,284 comment-only lines, zero width
findings and three unchanged fulfilled expectations. Configuration retains the
existing source-quality policy. Local tools remain on 1.98.0; no local hosted-
toolchain execution is claimed. This seven-document evidence completion changes
no source, manifest, lockfile, licence or workflow and receives complete review
and its own exact hosted inspection. Final head/result remain in automation
memory; no later revision inherits an unobserved pass.

## Recurring host coordination checkpoint — 2026-10-29

RFF-LIB-REQ-008/ADR-0033 extends the existing work_output consumer with bounded
host turns and paused polling under backpressure. The
[focused review](HOST_COORDINATION_REVIEW.md) records the final source hash,
208-test locked baseline, 17 focused/17 identical independent tests, metadata,
runnable FIFO output and complete root/independent Codex source/document review.

Implementation beb1d1294aebac190956b6d9ba7bdc2080c123d3 passes exact
[push run 40694345405](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/40694345405),
job 122837012923 and all 20 steps. Root raw metadata/logs and connector summaries
agree: 208 workspace/14 adapter/five sample tests, warnings-denied rustdoc, both
whitespace checks and the unchanged 222-line sample versus input run 40511047519.
Source SHA256 and reviewed staged/committed patch identity are retained.

Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99, runner 2.338.0
and windows-2025-vs2026 image 20261021.278.1 match input. Configuration/whole-tree
review covers 51 Rust files, 21,739 physical and 1,290 comment-only lines, zero
width findings and three unchanged fulfilled expectations. No source-quality,
dependency or workflow policy changes. Local tools remain 1.98.0; no local
hosted-toolchain execution is claimed. This evidence-only completion preserves
source/configuration and receives complete review and its own exact hosted
inspection; final head/result remains in automation memory.

## Developer onboarding and hosted toolchain re-audit — 2026-11-13

Commit `3de84fe9a22aba3533f6ba9674ff8510ea9d1529` shortens the
[README](../../README.md) from 505 to 38 lines and adds an
[examples and guides index](../README.md) and
[contribution guide](../../CONTRIBUTING.md). Codex ran the quickstart from
a fresh clone, built local API documentation and verified the README's
path dependency in a separate Cargo binary. Both binaries emitted the
same seven lines. The four quickstart tests passed in both packages.
The locked local baseline passed 268 workspace tests with Rust/Cargo
1.98.0, rustfmt 1.9.0-stable and Clippy 0.1.98. GitHub rendered all three
published documents and recognised the contribution guide.

[Exact push run 43367203967](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/43367203967),
job 131694320547, passed all 20 steps at that checkout SHA. The run passed
268 workspace tests, 14 adapter tests, five sample tests, warnings-denied
rustdoc and both whitespace checks. The combined sample matched all 222
lines from the preceding verified run. Runner 2.338.2 used image
`windows-2025-vs2026` version `20261103.298.1`. Stable resolved to rustc
1.100.0 (`0ef1bc386`), Cargo 1.100.0 (`3acc79c0c`), rustfmt
1.11.0-stable and Clippy 0.1.100.

The configuration review confirms `max_width = 100`, the 60-line
Clippy threshold, warnings-denied CI and the workspace unsafe-code policy.
The audit covers 56 Rust files, 26,331 physical lines and 1,402 comment-only
lines with zero width findings. The hosted Clippy run accepts all three
existing item-level expectations. The complete diff preserves the Rust
source, Cargo files, lint settings and workflow. This toolchain result
records one hosted execution. Local tooling remains on the version above.

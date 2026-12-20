# Independent application composition review

Date: **2026-10-21**
Status: **Complete: consumer/review and exact published checkpoint CI passed**

## Shared inbox limit — 2026-12-21

RFF-LIB-REQ-037 replaces the saved relay capacity and the pre-intake
count comparison with `!runtime.is_inbox_full(relay_id)?`. This is the
only change to the example. All 15 tests passed in both packages.
The [independent commands](../COMPOSING_APPLICATIONS.md#verify-the-independent-package)
ran with `cargo +1.98.0` and `$env:TEMP/rff-composition-full-xf9fddrt/consumer`.
The binary was the sole edition-2024 workspace member. Its only dependency
was this checkout. The two-package graph had no further dependencies.

Both source copies matched at 35,654 bytes, 994 lines, Git blob
`96a6e57b8263dde10e3f6038e1bcdd42026e4add`, SHA256
`760f90304a4dfa4f2d8067801ccde9faae59575ef3ce21c1e341524b4384437f`.
The default, burst and six-command stdout matched the input revision
exactly at 193, 578 and 789 bytes. The same 18 cases in the table below
matched across the new binaries, including exit status and stderr.
The [joint review](INBOX_INSPECTION_REVIEW.md#inbox-fullness--2026-12-21)
records the revision, checks, command paths and scope.

## Command admission — 2026-12-20

Codex reviewed RFF-LIB-REQ-002 revision 3 under
[ADR-0067](../adr/0067-composition-admission.md). Clean main
`98001adfe6929fb1fa915a738d83698706c71ff8` matched live origin/main.
[Run 50302671320](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50302671320)
passed both Windows jobs with all 466 local input test names. A temporary
copy of the example with just 53 appended to the burst exited 1 with
`InboxFull` after four rows. The plan, requirement and decision preceded
the tracked Rust changes.

### Intake behavior

Only `main` and `run_burst` changed among existing Rust functions.
Both sequence modes use `run_commands`. A full relay still permits
downstream work. Each successful action completes one of three steps
per command. With both applications Running and one fixed subscriber,
a full relay implies outstanding work. With an empty pipeline and
input remaining, the host can admit one command before dispatch.
The driver checks the drain total and both stop discard counts.

One of the [five additional tests](TRACEABILITY.md#stage-5-composition-admission--2026-12-20)
observes the pull count whenever a trace row ends. In the six-command
case the iterator advances on turns 1, 2, 3, 4, 7 and 10. The trace writer
observes one flush. The 64 lengths use prefixes of a repeating sequence,
including equal neighbours and both endpoints. The overflow case uses
a synthetic iterator length with an immediate error if polled.

An invalid fifth value returns `InvalidInput` before publication, after
six rows and one drain. The sixth argument remains unconsumed. Three
older commands are abandoned. A caller needing whole-batch validation
or recovery must choose another policy. The CLI may already own the
arguments. No bound on process memory, blocking time or durable output
follows. The original short-writer test still passes.

### Local verification

Rust/Cargo 1.98.0, rustfmt 1.9.0-stable, Clippy 0.1.98 and Python 3.14.5.
Set `CARGO_INCREMENTAL=0` and `RUSTDOCFLAGS=-D warnings`. The input and
final baselines used the same input HEAD for history.

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
git diff --check
git diff --cached --check
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --source-ref HEAD --history-ref HEAD --output target/review-2026-12-20/quality-input --check
python tools/code_quality.py --history-ref HEAD --output target/review-2026-12-20/quality-final --check
cargo test --locked --example composition
cargo clippy --locked --example composition -- -D warnings
cargo run --locked --example composition
cargo run --locked --example composition -- --burst
cargo run --locked --example composition -- --commands 9 42 7 100 53 0
```

All passed. The final 471 workspace passes retain all 466 input tests,
including 12 doctests. Both Python runs passed 18 tests. Git emitted
working-copy line-ending notices on Windows.

### Independent consumer and command lines

The [independent commands](../COMPOSING_APPLICATIONS.md#verify-the-independent-package)
ran with `cargo +1.98.0` and `$env:TEMP/rff-composition-intake-xj71acbc/consumer`.
The verification script copied the source byte for byte. Locked offline
all-target check, Clippy, 15 matching tests, three runs and metadata
passed. The edition-2024 binary was the only workspace member. Its sole
dependency was this checkout. Metadata and the lockfile showed two
packages and no framework dependencies.

Both copies matched at 35,724 bytes and 995 lines. Git blob
`b0e118518e2f9144b941e2e636fe45492199c8fa`, SHA256
`e88d0d5caeebf3205b1e1a7f5723e2bf9447691a0339bc23f5e73682dcf62c23`.
Direct execution matched stdout, stderr and status across 18 cases.

| Cases | Result in each binary |
| --- | --- |
| Default and fixed burst | Exit 0, original 193 and 578 bytes unchanged. |
| One padded value, five and six values, duplicates, all percentages 0 through 100 | Exit 0, three rows per value, exact drain order and empty final queues. Six values produced 789 bytes. |
| Unknown mode, extra burst argument, missing percentages | Exit 1 with usage and empty stdout. |
| Empty, space-prefixed, negative, plus-prefixed, 101, four digits, flag as first percentage | Exit 1 naming command 1, only the two scope lines on stdout. |
| 101 in position five | Exit 1 naming command 5, exact six-row prefix after scope. |

### Source review

The 90-day history and four tool hashes match. The other 74 Rust files
match after LF normalization, with unchanged hotspot and 2,029 function
and closure rows apart from byte hashes. The final report covers 75 files,
1,804 named functions and 291 closures. Maximum Lizard cognitive estimate
15, no gate violations or expression candidates. The example's maximum
moved from 10 to 11 and its attention score from 20 to 22.

Codex reviewed the CCN estimates for `main` (15) and `run_commands` (28).
They include linear error propagation. The latter's 397 tokens and 46
Lizard code lines keep admission, action, drain count and shutdown in
one sequence with control nesting at most two. Extracting the trace
match would separate the counted drain from the slot transfer. Clippy's
60-line check passed. No new waivers, dependencies or workflow changes.

All 40,821 Rust lines including 2,033 comment-only lines met the width
policy. Three previous expectations remain. Across 190 Markdown files,
1,399 relative paths, 161 fragments and 423 exact test references resolved.
All 11 changed documents passed rendered text, heading, link, code block,
table and nesting inspection. This check covers content and structure only.

Local logs and temporary review aids are under ignored
`target/review-2026-12-20`. This is autonomous Codex review of a controlled
consumer. It provides no evidence of human review or external adoption.

### Admission publication and Windows verification

Codex accepted the complete implementation diff at tree
`df91bde908b5a508d04e7e7fdc827e5da28b3fd5`. Staged and committed
`git diff --no-ext-diff --full-index --binary` patches from input matched
byte for byte with SHA256
`665715b10b173c74e87b9646a2d6d2b6e81a150c6f24caefabb143083a989f77`.
All Rust source hashes matched and
`git show --format= --check --diff-merges=first-parent HEAD` passed.
The ordinary push advanced origin/main to
`300a3a632d9ec0e1e74bfc8ece18fb7deafbe028`.

[Run 50491923463](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50491923463)
passed both Windows jobs at that logged checkout. Both matched all 471
local test names and passed warnings-denied rustdoc. Job 155796206729
passed 11 steps with Rust/Cargo 1.98.0. Job 155796206880 passed 20 steps
with stable Rust/Cargo 1.100.1, rustfmt 1.11.0 and Clippy 0.1.100. Stable
also passed 14 adapter tests and five sample tests and reproduced all
222 sample lines from the input run. Runner 2.338.2 and image
20261213.340.1 matched input. Python and independent consumer checks ran
locally. The nightly report records the separate evidence commit's CI.

## Composition burst — 2026-12-19

Codex reviewed RFF-LIB-REQ-002 revision 2 under
[ADR-0066](../adr/0066-composition-burst.md). Clean main
`9373cee203b7222ef7827039116a54c1b382dd6f` matched live origin/main.
[Input run 50061890261](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50061890261)
passed both Windows jobs with all 460 local input test names. The
requirement, plan and decision preceded the Rust edits.

### Behavior and review

The original four tests passed before and after the change. Direct
dispatch into a full sink still yields `WhollyUndelivered` with one
`InboxFull` outcome. The relay fails and loses its second queued command.
Direct sink dispatch with occupied output still fails and retains the
earlier value. The [six additional tests](TRACEABILITY.md#stage-5-composition-burst--2026-12-19)
exercise the host policy and both concrete error types.

Only the example's entry point changed among existing Rust functions.
The host reads the actual sink slot and checks the fixed subscriber's
state before forwarding. With a queued sink it either selects that sink
or requests a drain. No callback runs during the wait. The host takes
one value outside the callback. Once forwarded, a command is never
replayed even if stop clears the accepted copy. The driver checks four
drains and zero stop discards before its final flush.

The slot, both inbox bounds and the callbacks are unchanged. The command
array is fixed input. There is no retry queue. A full slot may delay
input validation. Allocation, callback and trace failures can still end
the run. The short writer accepted seven bytes before returning
`WriteZero`. That test covers a partial trace, with no flush fault
injection or evidence of durable output.

### Local checks

Rust/Cargo 1.98.0, rustfmt 1.9.0-stable, Clippy 0.1.98 and Python 3.14.5.
Set `CARGO_INCREMENTAL=0` and `RUSTDOCFLAGS=-D warnings`. The input and
final local baselines used the commands below. Both quality reports
used the input HEAD, the first with committed source and the second with
working source.

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
git diff --check
git diff --cached --check
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --source-ref HEAD --history-ref HEAD --output target/review-2026-12-19/quality-input --check
python tools/code_quality.py --history-ref HEAD --output target/review-2026-12-19/quality-final --check
cargo test --locked --example composition
cargo clippy --locked --example composition -- -D warnings
cargo run --locked --example composition
cargo run --locked --example composition -- --burst
```

An intermediate format check flagged import wrapping. Running
`rustfmt --edition 2024 examples/composition.rs` fixed it. The final
commands passed. All 460 input tests remain in the 466 final passes,
including 12 doctests. Both Python runs passed 18 tests. Git reported
working-copy newline conversion notices on Windows. Neither whitespace
check found a defect.

### Identical independent binary

The [independent commands](../COMPOSING_APPLICATIONS.md#verify-the-independent-package)
ran with `cargo +1.98.0`, this checkout as the framework and
`$env:TEMP/rff-composition-burst-sjr7pqko/consumer` as the package.
The temporary verification script copied the exact source bytes in
place of the guide's PowerShell copy. Locked offline all-target check,
Clippy, ten matching tests, both runs and metadata passed. The package
is an independent edition-2024 binary with the sole framework path
dependency. Metadata showed two packages, Rust 1.98 on the framework
and no further dependencies.

Both copies matched at 30,599 bytes, 858 lines, Git blob
`bd4c72c3408a039b47093dd2199e4df334c1948b` and SHA256
`13fe7d0140592012f4078147f4b3cd48603532f695618cd6aa0b2e9fc250c769`.
Running each executable directly with no arguments and with `--burst`
returned zero with identical output and empty stderr. Default stdout
matches the original 193 bytes. Burst stdout contains the two scope lines
and twelve turns, 578 bytes with SHA256
`9aa8d632aad0d661981dfc9ea441afa7a70b2f14c7f38dfcbe73a1b849654084`.
Both `--unknown` and `--burst extra` returned one with empty stdout and
the same usage error in both binaries.

### Source quality and limits

The 90-day history and four tool hashes match. The other 74 Rust files
match after LF normalization, with unchanged hotspot and 2,029 function
and closure rows apart from byte hashes. Across 75 files, 1,795 named
functions and 280 closures, the maximum Lizard cognitive estimate remains
15. No expression candidates or gate violations appeared. The example's
maximum estimate and attention score moved from nine to ten.

Codex reviewed CCN estimates of 22 for the driver and 13 for dispatch.
These include early error propagation at each fallible call. Both have
control nesting at most two. The driver's 353 tokens keep the bounded
loop, count checks and shutdown together. The two additional test token
prompts (402 and 324) keep the queue and sink failure histories in order.
Clippy's 60-line rule passes. All 40,684 physical Rust lines including
2,031 comment-only lines meet the width policy. Three previous lint
expectations remain. No library API, dependency, workflow or lint changes.

An interim link check flagged two references to this pending section.
After adding it, all 1,376 relative paths, 151 fragments and 418 exact
test references resolved across 189 Markdown documents. The eleven
changed documents passed rendered text, structure, code, table and link
checks. This inspection did not include browser layout or pixel checks.

Local logs and temporary review aids are under ignored
`target/review-2026-12-19`. This is Codex review of one downstream
composition. It establishes no independent human review, general adoption,
timing guarantee or operational suitability.

### Burst publication and Windows verification

Codex accepted the complete implementation diff at tree
`d0f7b17d23055fbebe1a4106c0cbdf06882e9d31`. The staged and committed
`git diff --no-ext-diff --full-index --binary` patches from input matched
byte for byte with SHA256
`1096118374ef6559d9803e7738e201455f99dde70fa4dcbcfc877a80eda85989`.
All Rust fingerprints and `git show --format= --check --diff-merges=first-parent HEAD`
passed. The ordinary push fast-forwarded origin/main to
`fc81c84990b596e2a24d2459d261570c70acb4fa`.

[Run 50302333395](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50302333395)
passed both jobs. Their logs confirmed that checkout, all 466 local
workspace test names and warnings-denied rustdoc. Job 155159221827 passed
11 steps on Rust/Cargo 1.98.0. Job 155159222104 passed 20 steps on stable
Rust/Cargo 1.100.1, rustfmt 1.11.0 and Clippy 0.1.100. Stable also passed
14 adapter and five sample tests and reproduced all 222 sample lines from
the input run. Both jobs used runner 2.338.2 and image 20261213.340.1.
Independent binary checks and Python verification ran locally.

This three-document evidence commit changes no tested source. Its own
hosted result belongs to the nightly report.

## Command outcome guidance follow-up — 2026-12-08

The guide links [command outcome policy](../COMMAND_OUTCOMES.md), preserving its
deliberately strict relay/output error behavior and original source. Four focused
tests and the three-line run pass. The fresh identical independent binary at
C:/Users/drrsm/AppData/Local/Temp/rff-composition-outcomes-cd8aa2626ccd4cce93566d61b3bde73d
passes locked offline check/Clippy/four tests/run/metadata. Exact bytes/SHA256 and
stdout agree, with one independent binary member and the sole framework path
dependency. The [focused review](COMMAND_OUTCOMES_REVIEW.md#commands-and-results)
records actual commands and observations separately from historical evidence.

## Resource inventory follow-up — 2026-12-07

The [resource reference](../RESOURCE_BOUNDS.md#count-an-existing-composition)
inventories the unchanged composition. `cargo test --locked --example composition`
passes four tests and `cargo run --locked --example composition` retains the
three-line stdout. The identical independent package at
C:/Users/drrsm/AppData/Local/Temp/rff-composition-resources-0dd9f7f3a2fb414c982009629410e7c4
passes locked offline check/Clippy/four tests/run. Exact bytes/SHA256/stdout and
one-member, two-package metadata match; the actual
[commands and evidence](RESOURCE_BOUNDS_REVIEW.md#commands-and-results) preserve
these observations separately from the original checkpoint below. Logical
record counts are source-reviewed inventory, not a measured byte or stack budget.

## Objective and input

RFF-LIB-REQ-002 revision 1 enables a consumer to compose two independently
implemented applications through public APIs, preserving distinct concrete
message errors. Clean input f539755e50b0f15aaa4361cba2e2eae4e7b3dca9 matches
refreshed origin. Exact [input run 39258514095](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39258514095)
passes its logged checkout, job 118079807809 and all 20 steps. Fresh required
locked local baseline passes 154 workspace tests and both whitespace checks.

Root Codex and independent consumer_assessment identify an undocumented public
composition pattern: the private sample's inner application structs do not
independently implement the framework traits. [ADR-0027](../adr/0027-independent-application-composition.md)
compares explicit mission enum forwarding, a public sum adapter, trait objects
and broader ordinary-work service access. The selected consumer requires no
new runtime API. Official Rust enum/Error and Cargo example documentation is
registered under SRC-RUST-TYPED-COMPOSITION and SRC-CARGO-CONSUMER-RECIPE.

## Implementation and evidence boundary

[composition.rs](../../examples/composition.rs) independently defines Relay and
Sink, each implementing Application and MessagingApplication. MissionApplication
forwards all five callbacks. Infallible lifecycle/work methods use the same
associated error; distinct RelayError and SinkError map to MissionError variants
and concrete Error::source causes. The host selects all operations.

Two records have relay inbox capacity two, sink capacity one, one-byte payloads
and one borrowed host output slot. A command traverses relay publication, sink
dispatch and host drain. Stop/restart retains this composition and it processes
42 then 7. Small caller-owned status flags make delegated lifecycle/work effects
observable; they are not authoritative runtime lifecycle state.

The failure cases distinguish a relay's rejected callback publication from a
sink's occupied host output. Selected failure/cleanup preserves healthy peer
progress. The source and guide explicitly retain terminal Failed, immediate
nontransactional publication and in-process observation limits. No upstream code,
new dependency, library behavior or previous test is changed.

## Verification and review

Source Git blob: `8fb7dbfc8b793f23dd96d042cd3fb6eaf1049073`.
Source SHA256:
`12eb88546081c9c0a67de4186cec0e73a9f9f6c893693df237db350bc7d8aef1`.

The test-enabled example runs four regressions in the unchanged CI workspace
command:

- `distinct_applications_forward_lifecycle_work_and_messages`: caller-owned
  flags observe each delegated start/work/stop/restart, retained work observation,
  message delivery and the complete 42/7 scenario.
- `relay_failure_preserves_typed_source_and_peer_delivery`: a full sink rejects
  the relay publication. The exact report identifies that peer and InboxFull;
  the relay enters Failed and one additional queued command is discarded,
  excluding the in-flight item. The healthy sink still dispatches retained 9.
- `sink_failure_preserves_older_output_and_leaves_relay_operable`: full host
  output returns the distinct SinkError, retains 9, and leaves relay work and
  stop/restart available. No additional sink input is discarded in this case.
- `both_applications_reject_invalid_input_before_output`: empty and [101] input
  each fail through both application variants before publication/output effects;
  exact errors, terminal selected state and healthy peer state are observed.

Both saturation regressions downcast the actual framework wrapper's source chain
through MessageDispatchError, MissionError and the concrete application error,
while separately checking the selected runtime-local application identity.

Required local commands pass:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
git diff --check
git show --format= --check --diff-merges=first-parent HEAD
cargo test --locked --example composition
cargo run --locked --example composition
cargo test --locked --example quickstart
cargo run --locked --example quickstart
```

Rustdoc uses RUSTDOCFLAGS=-D warnings. Initial/final workspace totals are 154/158;
focused composition passes four, quickstart three, and both executables pass.
The composition's three stdout lines exactly match the guide. Local tools remain
Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and Clippy 0.1.98. Combined host source,
workflow and ADR-0018/0019 probes are unchanged, so their extra conditional local
commands do not apply. The quickstart source and setup commands are unchanged;
its guide receives only a navigation link. Existing hosted checks remain separate.

Actual external package:
`C:/Users/drrsm/AppData/Local/Temp/rff-composition-e744314ae7d44639b0b0c178e04c3700`.
The [guide's independent commands](../COMPOSING_APPLICATIONS.md#verify-the-independent-package)
are executed with $framework set to this checkout and $consumer set to that
unused temporary path:

```powershell
cargo new --bin --edition 2024 --vcs none $consumer
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
Copy-Item -LiteralPath "$framework/examples/composition.rs" -Destination "$consumer/src/main.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo run --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
Get-FileHash -Algorithm SHA256 "$framework/examples/composition.rs", "$consumer/src/main.rs"
```

All commands pass, including four independent tests. Metadata inspection confirms
one independent workspace member, two graph packages, the consumer's sole path
dependency edge and no library dependencies. Source hashes match byte for byte;
both stdout forms match all three guide lines. This generated package is not
another maintained framework crate.

Root Codex reviews the complete source, metadata/hashes and raw local logs.
Independent Codex composition_review accepts the exact source blob above,
independently runs its four focused tests and accepts external manifest/lockfile,
metadata, matching source hashes and raw check/Clippy/test/run logs. Review requests
for full outer-cause assertions, malformed-input coverage and exact inbox limits
are resolved before acceptance. This is autonomous Codex review, not human review.

Whole-tree audit covers 45 Rust files, 17,991 physical and 1,155 comment-only lines,
zero width findings and three unchanged fulfilled expectations. Rendered Markdown
content/structure inspection checks full text, headings, code blocks, links,
tables and HTML nesting. Generated crate entry-point documentation is inspected.
All 429 relative links and 122 exact traceability test references resolve.
Twelve run-changed rendered documents pass full content/structure review; this
does not claim pixel or human review. Root and independent composition_review
accept the complete source/document/diff and raw local evidence with no blocking
findings. The final module-comment clarification preserves behavior; its source
identity and copied consumer are checked again. Exact published hosted results
are recorded separately below.

Raw logs and temporary review aids are under
`target/review-2026-10-21-composition`. These are generated review output, not a
new adopted checker. An early in-progress inventory correctly flagged two
overlong comments and not-yet-created record links; both are resolved. An early
consumer inspector ran before the workspace run log existed and was rerun after
completion. Final whitespace review caught an extra plan EOF blank line; it was
removed and both whitespace checks pass. These were review-aid/document findings,
not suppressed runtime failures.

## Source publication and hosted evidence

Ordinary fast-forward publishes checkpoint
`d63d4f88d23a70cfd0fd4badf3efeba88ca3bb8d` on codex/nightly after local checks
and root/independent Codex complete review. Exact
[push run 39429032917](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39429032917)
passes its logged checkout, Windows job 118648900866 and all 20 steps. Raw logs
confirm all four composition and three quickstart regressions in 158 workspace
tests, separate 14 adapter/five sample tests, warnings-denied rustdoc, both
whitespace checks and the unchanged 222-line combined sample output.

Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99 and runner 2.337.0
match input. The windows-2025-vs2026 image changes to 20261018.275.1. Root checks
exact metadata and raw logs independently of local acceptance; the fresh whole-
tree source/configuration review retains the same policy without new findings,
waivers or exclusions. Local execution remains on Rust/Cargo 1.98.0.

Independent Codex composition_review separately accepts the exact hosted checkout,
all step/test results, source blob and ordered comparison of all 222 sample lines.
The follow-up resolves all 431 relative links/122 exact test references and all
thirteen run-changed rendered documents pass content/structure inspection.

The documentation-only evidence follow-up preserves source/manifest/workflow
blobs and receives its own complete review and exact-revision hosted result.
This records engineering evidence, not human review, release or operational use.

## Limits and next candidate

This is a controlled fixed mission, not external adoption or general readiness.
Topic and payload vocabulary is shared; different lifecycle/work error mapping,
dynamic registration and arbitrary third-party interoperability remain untested.
Logical capacities do not bound allocator use or callback duration. Panics/hangs,
physical output and general recovery remain outside the evidence. Current
consequential authorization gates remain unchanged.

Assess a concrete ordinary-work producer next if host-mediated output materially
obstructs its use; compare it with a narrow public service capability. This run
does not implement that separate objective or establish a generic adapter need.

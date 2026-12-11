# Selective publication review

Status: Implementation and exact hosted checkpoint verified — 2026-10-31

## Current callback guidance correction — 2026-12-12

At input f02e785d2059fb128fae2d713e116384021e7de2, the current host guide still
said ApplicationMessageContext supported only all-subscriber publication.
RFF-LIB-REQ-010/ADR-0035 and the existing callback context/consumer contradict
that sentence. Root Codex and independent consumer_assessment selected a linked
correction: distinguish host per-call lifecycle inspection from the callback's
pre-dispatch snapshot and point to the application-owned reply ledger/explicit
host retry commands. Ordinary broadcast and the standalone/host consumer retain
their contracts. RFF-LIB-REQ-009/010 and historical evidence below are unchanged.
Deleting the sentence alone would not direct host-guide readers to the existing
callback recipe; duplicating it would add another maintenance surface.
SRC-RFF-SELECTIVE-GUIDANCE records the actual repository sources consulted.

Input main was clean and matched refreshed origin/main. Exact
[run 48667877451](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/48667877451)
passes floor job 149585785816 (eleven steps) and stable job 149585786556
(twenty steps). Complete connector logs confirm both exact checkouts and 422
workspace tests; stable also runs fourteen adapter and five sample tests.
Local Rust/Cargo 1.98.0 and Python 3.14.5 remain separate evidence.

All following input-baseline commands completed successfully; the harness sets
RUSTDOCFLAGS=-D warnings for rustdoc:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
git diff --check
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --output target/review-2026-12-12/input-quality --check
```

Actual logs show 422 workspace tests in 57 result groups and eighteen Python
tests, with no failures. Independent Codex log/CSV/metadata review confirms
72 Rust files, 1,666 named functions, 278 closures, maximum cognitive estimate
15, zero gate violations and zero expression candidates. Advisory counts are
204 token, 23 CCN, nine NLOC, four parameter and nine nesting findings.
The recorded ninety-day history window gives command_session/host_progress/
messaging_runtime/periodic_peer attention scores 90/35/32/30. Existing cohesive
test histories and fallible example drivers retain their reviewed limitations.
All source and four tool fingerprints match the input report.

Both focused consumers pass after the correction:

```text
cargo +1.98.0 test --locked --test selective_publication
cargo +1.98.0 test --locked --test callback_publication
```

The existing independent-package recipes also pass on named Rust 1.98.0. Actual
paths, with CARGO_MANIFEST_PATH below meaning each path plus /Cargo.toml:

```text
C:/Users/drrsm/AppData/Local/Temp/rff-selective-publication-vu56d2y3/consumer
C:/Users/drrsm/AppData/Local/Temp/rff-callback-publication-mr8rsdtn/consumer
```

For each package, the recorded command vectors are cargo +1.98.0 new --lib
--edition 2024 --vcs none with that unused destination, followed by cargo
+1.98.0 add --manifest-path CARGO_MANIFEST_PATH rust-flight-framework --path
"E:/Projects/flight software framework" --offline. The identical corresponding
test file is copied to tests/. All commands below pass for both actual manifests:

```text
cargo +1.98.0 check --manifest-path CARGO_MANIFEST_PATH --locked --offline --all-targets
cargo +1.98.0 clippy --manifest-path CARGO_MANIFEST_PATH --locked --offline --all-targets -- -D warnings
cargo +1.98.0 test --manifest-path CARGO_MANIFEST_PATH --locked --offline
cargo +1.98.0 metadata --manifest-path CARGO_MANIFEST_PATH --locked --offline --format-version 1
```

The selective consumer passes nine tests, and the callback consumer twelve;
each package's generated cargo-new smoke test passes separately. Metadata shows
one independent 2024 library workspace member, two graph packages, the sole
framework path dependency, Rust floor 1.98 and no framework dependencies.
Copied source bytes match exactly. SHA256 and byte counts:

```text
selective_publication.rs: 18671 bytes / 551 lines
c2faf1e6515c601b23738543d7fc1da8bf49d167d4b2fcb6ba2e8140c6ae515f
callback_publication.rs: 27882 bytes / 832 lines
1bfec27223cf28fe5c2f943b55a95830b67b0603ebfd7f71b0c64dbf45b60e1e
```

Root Codex and independent consumer_assessment accept the six-document change
after source, consumer, evidence and complete-diff review. All six rendered
documents preserve text, headings, code, tables and links, with no malformed
structure or replacement characters; this is content/structure inspection,
not pixel QA. The final inventory resolves 1,248 relative paths, 120 fragments
and 377 exact traceability test references across 177 Markdown files.
All 37,693 Rust physical lines and 1,903 comment-only lines meet their width
limits; the three existing reasoned expectations are unchanged. Review corrected
one overly absolute discoverability claim before acceptance.

Ignored target/review-2026-12-12 retains complete command vectors, logs,
metadata, source checks, rendered HTML and independent audit summaries. Source,
tests, tools, requirements, workflow and lint policy remain unchanged, so the
input baseline remains applicable; unchanged suites are not rerun for prose.
This verifies the existing controlled consumers and guidance only. Retry remains
host initiated; acceptance does not establish processing or durable delivery.
Final commit, exact hosted results and stopping state belong in automation
memory and the end-of-run report, avoiding a self-referential record commit.

## Selected consumer and decision

RFF-LIB-REQ-009/ADR-0034 precede source changes. Root Codex and independent
consumer_assessment selected one host-targeted subscribed destination because
ordinary broadcast retry can duplicate an earlier fan-out acceptance. Separate
destination topics change routing vocabulary; subset/report-driven APIs add
unneeded validation/provenance questions. Official Rust 1.99.1 slice/VecDeque
documentation informs checked lookup and FIFO reuse only. The source register
records locally chosen semantics and unavailable version-prefixed page fetches.

MessageBus and MessagingRuntime expose publish_to(application_id, &message),
with typed UnknownApplication/NotSubscribed before lifecycle/capacity inspection.
A valid attempt reuses existing enqueue, affects only the selected subscriber
and creates no report or retry history. Existing all-destination publication and
callback context are unchanged. The test-only fixed mission retains one message,
two IDs and two acceptance flags; its partial scenario uses two slots per inbox
and one host observation cell per sink. It holds the next message until both
accept, then explicitly retries only unaccepted destinations.

## Input evidence

Started clean on codex/nightly at
986ffd82a7a909d10bc2e6cbd50875c98410e2e4, matching refreshed origin. Live exact
[run 40694990149](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/40694990149),
job 122839265392 passes all 20 steps, 208 workspace tests, 14 separate adapter
and five sample tests. Root inspected actual raw checkout/test/tool/image/sample
logs; connector step summaries agree. The combined sample has 222 unchanged
lines. Local Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and Clippy 0.1.98 are
unchanged. Hosted input Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99,
runner 2.338.0, windows-2025-vs2026 image 20261021.278.1 remain distinct evidence.

## Local commands and actual results

Initial/final locked baseline passes with 208/217 workspace tests. All commands
below pass. Source publication and exact hosted evidence are recorded below:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
git diff --check
git show --format= --check --diff-merges=first-parent HEAD
cargo test --locked --test selective_publication
```

Both documentation invocations use RUSTDOCFLAGS=-D warnings. The nine focused
public-API tests pass. They cover selected routing/peer exclusion, exact full
retention/FIFO, membership/subscription error precedence, current lifecycle,
selected stop/failure clearing, healthy peers, repeated full/unavailable retry,
next-record gating and the difference between acceptance and processing. A
separate regression confirms repeated selected calls can enqueue duplicates.
Original regressions remain unchanged. No benchmark, fuzzing, timing guarantee,
allocator-exhaustion probe or broad model is claimed.

## Actual independent consumer

Actual package outside the checkout:

```text
C:/Users/drrsm/AppData/Local/Temp/rff-selective-cf471a9c14294281ae8128a670452f5b
```

The guide's new/add/copy commands succeeded. With consumer set to that actual
path, these exact command forms pass:

```text
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
Get-FileHash -Algorithm SHA256 tests/selective_publication.rs,"$consumer/tests/selective_publication.rs"
```

All nine copied integration tests pass; cargo new's separate generated smoke
test also passes and is not new framework evidence. Normalized metadata confirms
one independent workspace member, two graph packages, sole framework path
dependency and no framework dependencies. Byte equality and SHA256 match:

```text
tests/selective_publication.rs
11e68ba00b7fdb69afe0eb225b12cb8e621cab862b6a0f96d6c91646d22f8d0a
src/messaging.rs
2451b8d7f2c9808392ce0dd3599bb6555e8ae1a0175424ff0d10382bb7954914
src/messaging_runtime.rs
dbc7c9f82d4725ec69e7e981df426593ed70d53902ec22cca1a952ae3556cc93
src/lib.rs
6d88c161888735f016676d40efd3b8979419b2a5dc928c3983933527cf58a912
```

These are working-file hashes, distinct from the normalized Git blobs below.
No second maintained crate or new example target.

## Source, document and review boundary

Whole-tree audit currently inspects 52 Rust files, 22,398 physical lines and
1,333 comment-only lines: zero width findings and three unchanged fulfilled
item expectations. Function-size acceptance is supplied by warnings-denied
Clippy, not the lexical inventory. Relative links and exact traceability test
references resolve: 99 Markdown files, 563 relative links and 181 exact test
references. All 13 run-changed documents are rendered and checked for matching
text, headings, code, tables, links and malformed markup; this is content and
structure inspection, not pixel or human acceptance. Generated MessageBus and
MessagingRuntime method/error documentation and PublishToError variant content
are inspected. Root and independent consumer_assessment accept the complete
16-file implementation, test, document and evidence diff with no remaining
findings. Review is by Codex under ADR-0024/0025, not human acceptance.

Root and independent consumer_assessment reviewed the implementation and all
nine tests. One guide capacity description was corrected to match the actual
one/two-slot scenarios before acceptance. Independent consumer logs, metadata,
bytes and hashes agree. Final local/evidence/diff acceptance passes. The committed
implementation patch exactly equals the accepted staged diff.
Raw commands/logs and temporary review aids remain in ignored
target/review-2026-10-30-selective-retry (UTC run date); they are not adopted
repository gates. No workflow, dependency, licence or source-quality policy
change is made.

## Exact source publication and hosted acceptance

Ordinary fast-forward publication produced implementation revision
f57819985c3f0320f992c9b237324edc83874733. Refreshed origin and live remote match;
the tree was clean after publication. Root and independent consumer_assessment
accept that exact implementation and evidence under ADR-0024/0025 with Codex
provenance and no remaining findings. Normalized source Git blobs:

```text
src/messaging.rs 785b4e1a1ec4b7c76d0e8f0ca2dd14df77b78761
src/messaging_runtime.rs 70a36a16c65d16ec25da0e5fcac432bd5c0d3753
src/lib.rs f546f6a3703b387b100f71de6964c96d5e15831c
tests/selective_publication.rs af815bb08cc5528057ceb467e00b2ed579121f00
```

Exact [hosted run 41061628585](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/41061628585),
job 124082536243 passes all 20 steps. Root inspected the logged checkout, all
217 workspace tests including the nine new tests, separate 14 adapter/five sample
tests, warnings-denied rustdoc, both whitespace checks and unchanged 222-line
sample output. Connector step summaries agree. Hosted tools, runner and image
match input exactly; no toolchain policy change or local 1.99.1 execution is
claimed. No workflow change requires actionlint in this checkpoint.

This documentation-only completion records actual evidence and receives its
own complete document/diff review, ordinary publication and exact hosted
inspection. Source and consumer bytes remain unchanged. Final completion-head
inspection is recorded in automation memory and the end-of-run report, avoiding
an endless chain of commits recording their own hashes. No further capability
is included in this run.

## Limits and next assessment

A fixed acceptance ledger is mission policy, not a library retry service.
Acceptance is enqueue only: stop/failure can discard accepted copies without
processing. Repeated calls can duplicate; IDs can alias foreign same-position
owners; subscription is routing rather than authentication. No transaction,
eventual processing, fairness, callback-time bound, physical/durable output,
crash recovery, external adoption, API stability or qualification is established.
Separate consequential gates remain. Stop after this one checkpoint. A later
assessment may compare concrete multi-producer coordination or callback feedback
needs with existing public APIs before adding another abstraction.

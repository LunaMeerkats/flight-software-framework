# Runnable command-session review

Date: 2026-11-05 Australia/Sydney
Scope: RFF-LIB-REQ-014 revision 1 and ADR-0039
Status: Verified implementation checkpoint; complete Codex review and exact hosted pass

## Pending replies — 2026-12-23

Codex reviewed RFF-LIB-REQ-014 revision 1 and ADR-0039 against clean
main `982d756de8301c3d80b8445c3de97dc22eebca1d` matching origin.
Both Windows jobs in [run 50807309960](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/50807309960)
passed. The [local contracts](../research/SOURCES.md#src-rff-pending-replies)
already support explicit abandonment. The only Rust changes are two
tests and a helper in the example. Existing requirements, production
code, dependencies, lints and workflow remain unchanged.

The first history injects a zero-ID reply before New. The full second
inbox rejects the new copy, then its malformed head fails dispatch with
InvalidFrame and zero discarded tail. The first subscriber drains its
copy once. Retry preserves the flags. The next request gets Busy and
its result gates the matching Cancel. Only after dispatching Cancel can
the host resubmit the same request successfully to the healthy peer.
The second history stops the first subscriber and clears the second's
accepted copy by stopping it. Restarting both in turn permits completion
without replaying the cleared copy. Both tests use explicit slot takes.

In an isolated consumer copy, clearing pending state after any
Unavailable response while preserving returned flags failed exactly
these two tests. New ran instead of returning Busy and Retry returned
NoMatch. All 35 older histories passed that mutation.

### Local and independent checks

On Windows with Rust and Cargo 1.98.0, rustfmt 1.9.0, Clippy 0.1.98,
Python 3.14.5 and `RUSTDOCFLAGS=-D warnings`, these passed before and
after the Rust change.

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
git diff --check
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --output target/code-quality --check
```

All 478 input tests remain among 480 passing tests. The 18 tool tests
and pinned report passed locally. Metadata hashes matched. The report
covers 75 files, 1,818 named functions and 291 closures with no gate
violations or expression candidates. The example remains the leading
hotspot with maximum cognitive estimate 10. Two new token advisories
(408 and 309) reflect explicit chronological assertions. The tests span
50 and 32 lines with no control nesting. The 24-line helper isolates
the occupied-result sequence. No new waiver.

`cargo test --locked --example command_session` passed 37 tests.
`cargo run --locked --example command_session` and its
`-- "$commandInput"` form passed. All commands in the
[independent recipe](../COMMAND_SESSION.md#verify-the-identical-independent-binary)
passed at
`C:/Users/drrsm/AppData/Local/Temp/rff-command-session-bcb77b1e9e3143368295b97b4414ce96`.
Metadata showed one independent edition 2024 binary with only the
dependency-free framework by path. The same 37 tests passed. Both
sources matched at 98,624 bytes, Git blob
`16459fe8ff24a776d37e11509e349fcf5588585a`, SHA256
`0976e3e37521e63f8ffd5655d8d7ed3ff8a80a8809be1bcff75de5de44393dc8`.

Both default outputs matched the original 65 lines byte for byte.
Direct executable comparisons matched exit status, stdout and stderr
for the [file review](COMMAND_FILE_REVIEW.md#identical-independent-binary-and-actual-files)
cases. Valid, empty and maximum produced 13, 3 and 1,278 lines.
Malformed and truncated tails preserved seven lines. Exhaustion kept
1,277 lines without completion. Missing input and extra arguments
failed before stdout. File mode retains its exit policy. Enqueue
history cannot establish processing, delivery or recovery.

### Published verification

Codex accepted the complete source and documentation diff at
`234102279e0170649952d01adf1004133f96d0f0`. The reviewed tree
`5149610eef9188b13b5fb4424e88e8340b1905ee` and patch matched the
commit. Staged and committed whitespace checks passed. The local audit
found no Rust width violations or changes to the three expectations.
A draft encoding error broke four fragments. After correction all
1,447 paths, 187 fragments and 431 test references resolved. Rendered
text and structural checks passed for seven changed documents.

[Run 51064448369](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/51064448369)
logged that checkout in both Windows jobs. Job 157668819666 passed
11 steps on Rust 1.98.0. Job 157668820175 passed 20 on stable 1.100.1
with rustfmt 1.11.0 and Clippy 0.1.100. Both passed the same 480 test
names as the local suite and warnings-denied rustdoc. Stable also
passed 14 separate adapter tests, five sample tests and the host
sample. Python checks and the independent binary ran locally.

## Actual file input follow-up — 2026-12-09

RFF-LIB-REQ-014 revision 8 / ADR-0058 connects the existing reader/session to an
optional file path. The [focused file review](COMMAND_FILE_REVIEW.md) records
current source, actual files, identical independent verification and precise
limits. Earlier scenarios and their historical evidence remain unchanged.

## Selection and input evidence

Root Codex and independent consumer_assessment selected the missing executable
composition of ingress, local results and reply output. Requirements, plan and
ADR precede source edits. Independently author a public-only tested example;
preserve historical callback/correlation test sources exactly. Extracting the
asserting fixture would couple operational guidance to test instrumentation;
existing public APIs suffice without a new framework service.

Official Cargo targets and Rust Cell/Rc/checked_add documentation inform target
placement, copied serial slots and checked exhaustion. See
SRC-RUST-COMMAND-SESSION. Grammar, capacities and host policy are local choices;
no upstream implementation or dependency is reused.

Clean input main faab18be2fb06a4bec43f0889338409c5b71b26a matches fetched origin.
Initial locked format/check/Clippy/243 workspace tests/warnings-denied rustdoc and
both whitespace checks pass. Local tools remain Rust/Cargo 1.98.0,
rustfmt 1.9.0-stable and Clippy 0.1.98. Independent verification_support inspects
raw logs/metadata and connector summaries for exact input run 41642653583,
job 125939797733: all 20 steps, 243 workspace/14 adapter/five sample tests, rustdoc
and whitespace pass. The 222-line sample equals prior run 41451380499.
Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99, runner 2.338.2 and
windows-2025-vs2026 image 20261030.294.1 remain separate from local evidence.

Initial whole-tree review: 54 Rust files/24,240 physical/1,362 comment-only lines,
zero width findings and three existing expectations; 109 Markdown files/625 relative
links/207 exact test references resolve. Temporary review scripts and raw logs
are under target/review-2026-11-05-command-session, outside maintained source.

## Commands and acceptance

Initial baseline commands completed successfully, with
$env:RUSTDOCFLAGS = "-D warnings" before rustdoc:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
git diff --check
git show --format= --check --diff-merges=first-parent HEAD
```

## Executable consumer evidence

The new standalone examples/command_session.rs imports only public framework
APIs and std. Borrowed host Cell slots avoid shared-slot heap ownership. The
producer is registered after its two subscribers, supplying known destinations
without late-bound shared routing storage. Command inbox capacity is two; both
subscriber inboxes have capacity one; message payload bound is three bytes.
Every host turn dispatches at most one callback and pauses on its occupied slot.

These focused commands pass, including ten tests and a 24-line finite transcript:

```text
cargo fmt --all
cargo test --locked --example command_session
cargo run --locked --example command_session
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
```

The tests are:

- `finite_session_prints_exact_results_and_separate_subscriber_observations`.
- `occupied_result_preserves_command_fifo_and_rejected_host_request`.
- `occupied_output_preserves_older_reply_and_gates_next_subscriber_dispatch`.
- `malformed_ingress_is_rejected_before_queue_or_result_effects`.
- `malformed_callback_bypass_retains_peer_effect_and_reports_exact_cleanup`.
- `direct_producer_bypass_preserves_result_before_terminal_cleanup`.
- `direct_subscriber_bypass_preserves_old_output_and_peer_reply`.
- `matching_cancel_preserves_accepted_copy_and_stale_control_preserves_new_operation`.
- `restart_retains_result_operation_and_issuer_while_clearing_queued_command`.
- `session_issuer_uses_all_nonzero_ids_and_rejects_repeated_exhaustion`.

The exact transcript observes partial acceptance, queued busy New behind the
occupied result gate, explicit drain, Busy feedback, rejected-only retry and
same-ID resubmission. Separate tests observe ingress/result/output saturation,
FIFO, malformed ingress versus defensive callback failure, full-slot bypass
cleanup, correlation/cancellation, restart retention and all 255 IDs plus repeated
exhaustion. No test-only pending observation controls operational host policy.
Both tests/callback_publication.rs and tests/correlated_commands.rs retain exact
input source, including all earlier histories.

During implementation, the compiler rejected the initial wrong InboxEmpty enum
spelling and a width review found an 81-column comment; both were corrected.
Root and independent consumer_assessment found two driver enqueue calls ignoring
DeliveryStatus. Shared admit now checks/prints every admission; the final exact
transcript covers those paths. No open finding remains. No threshold, waiver,
library source, dependency, lockfile, licence or CI workflow changes.

## Independent binary

Actual package:
C:/Users/drrsm/AppData/Local/Temp/rff-command-session-992b65f2ad074bdab39b0fc34e4cc44c.
The guide's exact recipe was executed with $consumer set to that package and
$framework to this checkout, stopping after each command failure:

```powershell
cargo new --bin --edition 2024 --vcs none $consumer
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
Copy-Item -LiteralPath "$framework/examples/command_session.rs" -Destination "$consumer/src/main.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo run --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
```

All pass, including ten identical tests and exact 24-line stdout equality with
the workspace example. Metadata confirms one independent workspace member, two
packages, sole framework path dependency and no framework dependencies. Exact
source bytes match; SHA256:
3214993a9396f63e2016263a343956ff9e0087bff935de76d75c6fbb0e4395b4.
Canonical source blob: 3d79febf338feff3b395aec8d6a4e28749ca7d54.
Copy-Item/Get-FileHash also confirm the identical independent main source and
both SHA256 values; the temporary runner compares exact bytes directly. This verifies this consumer only.

## Final local baseline and review

The seven baseline commands above pass again on final source: 253 workspace tests,
including the ten new example tests, and warnings-denied rustdoc. Both prior
consumer sources remain unchanged. Conditional host-adapter/sample and standalone
ADR probes are not required by unchanged components; hosted CI retains its
configured separate host checks.

Root Codex and independent consumer_assessment accept the complete example at the
hash/blob above after reading all behavior/tests and source form. The independent
reviewer does not rerun Cargo and distinguishes root/implementation execution
evidence from source review. Root and independent verification_support accept
the complete 14-file source/document/evidence diff with no open findings.
Whole-tree review passes: 55 Rust files, 25,153 physical/1,371 comment-only
lines, zero width findings and three unchanged fulfilled expectations; 112
Markdown files, 643 relative links and 217 exact test references resolve.
All 12 changed documents render and pass content/structure inspection: headings,
code blocks, links, tables, prose, nesting and encoding match source. This is
rendered-content review, not pixel or human review. Source configuration retains
the reviewed local policy; no toolchain change or new waiver is introduced.
Minor prose wrapping is corrected before staging. Independent final staged
review accepts patch SHA256
5f5a4c66f572c429acd1db5e83a65337368a3c82212117128f614b4e945c167b.
The actual committed implementation patch compares byte-for-byte equal.

## Publication and hosted acceptance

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

Completion rechecks preserve the source/hash/metadata boundary, with the same
55 Rust files and three fulfilled expectations; 112 Markdown files, 644 relative
links and 217 exact test references resolve. All 13 run-changed documents pass
rendered content/structure inspection. Only seven evidence documents change;
Cargo is not rerun locally for this record-only patch because its authenticated
source/configuration inputs are unchanged. Exact final hosted CI executes the
full baseline again; final revision/result remain in automation memory/report.

## Limits

Serial trusted host policy; local results describe command handling and inbox
acceptance snapshots. Subscriber callback output and host printing are separate
observations. No durable/physical delivery, duplicate suppression, persistence,
authentication, concurrency, timing or process-memory guarantee. The example is
controlled integration evidence rather than external adoption, API stability,
qualification, operational suitability or release readiness. Separate
consequential authorization gates remain unchanged.

## Subscription inspection follow-up

RFF-LIB-REQ-015 and [ADR-0040](../adr/0040-read-only-subscription-inspection.md)
add a startup check for required routes. The input is clean main
`ee1a8ed6cd6dacefc43835caf14d9d013dd5111b`. The initial locked local
baseline passes. Independent Codex rechecked [input hosted run 41856418810](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/41856418810)
against the actual checkout and raw job log. All 20 steps, 253 workspace tests,
14 adapter tests, five sample tests and the unchanged 222-line host sample pass.

The new public API inspects the copied topics of one inbox. The detached test
checks membership, absence, an unknown ID and preservation of a queued message
after the caller changes its topic array. The runtime test observes membership
before start, with a full running inbox, after stop/restart and after terminal
work failure. The command session rejects both a producer/subscriber swap and
a missing route on the second subscriber before any application starts. All
three inboxes remain empty. The original successful transcript and historical
callback/correlated consumers are preserved.

The check relies on the host's required-route list and its pairing of IDs
with the issuing runtime. A match describes configuration only. Availability,
capacity and eventual subscriber processing remain separate observations.

### Local and independent verification

On local Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and Clippy 0.1.98, all of
the following pass. The focused command runs 13 detached bus, 13 runtime
messaging and 11 command-session tests. The workspace runs 256 tests.

```powershell
cargo fmt --all -- --check
cargo test --locked --test message_bus --test runtime_messaging --example command_session
cargo test --locked --example command_session
cargo run --locked --example command_session
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
$env:RUSTDOCFLAGS = "-D warnings"
cargo doc --locked --workspace --all-features --no-deps
git diff --check
```

The independent binary is at
`C:/Users/drrsm/AppData/Local/Temp/rff-command-session-1f095dcc645040e3ac10d574a220f29c`.
The guide's locked offline check, Clippy, test, run and metadata commands pass.
Metadata reports one independent binary workspace member and its sole framework
path dependency. The framework has no dependencies. Exact source bytes match
with SHA256 `090008b9ece268d7123d7ceb4121531aa8d9d8fa2fb0a41da43a066cb13a9215`.
The independent package passes all 11 tests. Both executables emit byte-identical
24-line stdout, with the same transcript as the earlier example.

Root Codex and an independent Codex reviewer accept the Rust source and tests.
The audit finds no width violations in 55 Rust files and retains the three
fulfilled lint expectations. All 653 relative Markdown paths and 220 exact
traceability test references resolve. All nine changed Markdown documents pass
rendered content and structure checks. This review examines rendered HTML
structure and text.

### Hosted verification and disposition

Implementation `97296afda530bd721c4421bd2aa97d35f6be7ce3` was published
by ordinary fast-forward to `origin/main`. Its committed diff matches the
reviewed staged diff. Exact
[push run 42032781940](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/42032781940),
job 127263132675, passed all 20 steps. The raw log confirms the exact checkout,
256 workspace tests, 14 focused adapter tests, five focused sample tests,
warnings-denied rustdoc, both whitespace checks and the same 222-line host
sample. Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable, Clippy 0.1.99, runner
2.338.2 and windows-2025-vs2026 image 20261030.294.1 match the input run.

Root Codex and independent Codex review accept this bounded checkpoint. The
implementation fixes pre-start detection of the demonstrated missing routes.
The follow-up record changes only documentation. Its own exact hosted result
is tracked separately in the automation run record.

## Retained command result follow-up

2026-11-08. Codex reviewed RFF-LIB-REQ-014 revision 2 under
[ADR-0039](../adr/0039-runnable-command-session.md#retained-command-result-follow-up).
The original take-before-write could lose the only host record after a
partially accepted diagnostic. The selected serial host policy keeps the typed
record in its existing slot, with one fixed 128-byte line and one byte offset.
Holding the scoped writer across explicit turns lets the host resume from the
accepted prefix without resubmitting the command. The fixed driver exits on an
error. Writer acceptance, flush and physical or durable delivery are separate.

Input `fb2d728954980e042b7ca1d6af4278ed3b958767` matches local, fetched and live
origin. Codex independently inspected [hosted run 42222654426](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/42222654426),
job 127908227152. All 20 steps passed, with 257 workspace, 14 adapter and five
sample tests and the unchanged 222-line combined host sample. The locked local
input baseline also passed.

### Local and downstream evidence

All commands passed on Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and Clippy 0.1.98.

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
cargo test --locked --example command_session
cargo run --locked --example command_session
git diff --check
```

Rustdoc used `RUSTDOCFLAGS=-D warnings`. The workspace passes 258 tests and the
example passes 12. The new history
`result_write_retry_preserves_the_slot_and_resumes_at_the_accepted_prefix`
checks positive short progress, WouldBlock, WriteZero, InvalidData and an exact
suffix. The queued command stays behind the occupied slot, then dispatches
once. A further turn on the completed presenter leaves the new result intact.

The independent binary is at
`C:/Users/drrsm/AppData/Local/Temp/rff-command-session-05c2e129e6b84459abd63f589fa6afbb`.
`$consumer` below denotes that path and `$framework` denotes the checkout path.

```powershell
cargo new --bin --edition 2024 --vcs none $consumer
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
Copy-Item -LiteralPath "$framework/examples/command_session.rs" -Destination "$consumer/src/main.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo run --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
Get-FileHash -Algorithm SHA256 "$framework/examples/command_session.rs", "$consumer/src/main.rs"
```

The independent binary passes 12 tests. Metadata shows one independent
workspace member, one binary, the sole local framework dependency and zero
framework dependencies. Source files match byte for byte with SHA256
`708aba56d8945633a0a53c51a704dcc1f6a09564bd948a501dea509beaaaeb47`
and Git blob `92e9225c30db5ffc3cc42ea45810d68307b91ad5`.
The input, workspace and independent stdout match byte for byte at 24 lines,
1,469 bytes, SHA256
`051de58c94bccc798114af77fc2c935c5f501d24edcef28a2ee580281cea2787`.
Raw local evidence is in ignored `target/review-2026-11-08-command-result-output`.

### Source and document acceptance

Root and independent Codex accepted the full source and documentation diff.
The whole-tree audit covered 55 Rust files, 25,526 physical lines and 1,398
comment-only lines, with zero width findings and three unchanged Clippy
expectations. All 222 traceability test references and 668 relative Markdown
links resolve. The nine changed documents pass rendered text and structure
review.

### Hosted implementation acceptance

The reviewed implementation `7918362f6a8da0701eaa1b0b0fcac431ee0f3a13`
was fast-forward pushed to `main`. The committed tree matches the reviewed
stage and its example bytes match the independent binary source.
[Exact hosted run 42375736424](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/42375736424),
job 128412806896, passes all 20 steps, with 258 workspace tests including all
12 command-session tests, 14 focused adapter tests, five focused sample
tests, warnings-denied rustdoc and both whitespace checks. The 222-line
host sample matches the input run. Hosted Rust/Cargo 1.99.1, rustfmt
1.10.0-stable and Clippy 0.1.99 ran on runner 2.338.2, image
`windows-2025-vs2026` version `20261103.298.1`.

Codex accepts this bounded host-consumer checkpoint. This record revision
receives its own exact hosted inspection, tracked in the nightly run record.

## Retained subscriber output follow-up

2026-11-09. [ADR-0039](../adr/0039-runnable-command-session.md#retained-subscriber-output-follow-up)
and RFF-LIB-REQ-014 revision 3 extend the existing result presenter to each
subscriber's typed slot. One active 128-byte line holds the mutable writer
borrow across turns. The peer can stage output independently. Finishing the
active line clears only its slot and allows the next selected delivery to run.

### Input and local verification

Input `785c6610260c05c66b3c52207487084eb085a715` matches refreshed origin.
The locked local baseline passes. Independent Codex inspected
[hosted run 42375973171](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/42375973171),
job 128413499054, with 20 successful steps, 258 workspace tests, 14 adapter
tests, five sample tests and the 222-line combined host sample.

The following checks use Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and Clippy
0.1.98. Rustdoc uses `RUSTDOCFLAGS=-D warnings`.

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
cargo test --locked --example command_session
cargo run --locked --example command_session
git diff --check
```

The new `subscriber_write_retry_preserves_independent_gates_and_line_order`
history exercises short progress, WouldBlock, zero progress and an invalid
count. It observes peer callback staging during the interrupted line, a
second reply queued behind the selected gate, and exact suffix acceptance.
It then verifies release of the selected gate, retention of the peer's older
output, and two ordered lines on one writer. The earlier result retry and
transcript tests still pass. The initial draft exceeded the 60-line Clippy
limit. Removing redundant assertions restores the warnings-denied check
without a new expectation.

### Independent consumer

The independent package is
`C:/Users/drrsm/AppData/Local/Temp/rff-command-session-6ab469a585a1467cbc25911996a1b058`.
The following commands from the [guide](../COMMAND_SESSION.md#verify-the-identical-independent-binary)
pass with `$consumer` set to that package and `$framework` to the checkout.

```powershell
cargo new --bin --edition 2024 --vcs none $consumer
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
Copy-Item -LiteralPath "$framework/examples/command_session.rs" -Destination "$consumer/src/main.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo run --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
Get-FileHash -Algorithm SHA256 "$framework/examples/command_session.rs", "$consumer/src/main.rs"
```

Metadata shows one independent workspace member, one binary, the sole local
framework dependency and zero framework dependencies. Both example test runs
pass 13 tests. Source files match byte for byte with SHA256
`38ac2009d8f98114e6b026f4ffb679ad251a2b65fc3c619995b1fffce70117e6`
and Git blob `b72e045daddba8f401daad2ba89100236da98e08`.
Input, workspace and independent stdout match byte for byte at 24 lines,
1,469 bytes, SHA256
`051de58c94bccc798114af77fc2c935c5f501d24edcef28a2ee580281cea2787`.
Raw logs are under ignored `target/review-2026-11-09-subscriber-output`.

### Scope

The fixed script exits on writer error. Recovery requires keeping the same
live presenter and writer. A pending line delays further writes through that
writer object while peer staging remains bounded. Writer acceptance measures
local progress, independently of flush and external delivery.

### Source and document acceptance

Root and independent Codex reviewed the complete implementation diff. The
audit covered 55 Rust files, 25,598 physical lines and 1,397 comment-only lines,
with zero width findings and three unchanged Clippy expectations. All 223
traceability test references, 671 relative Markdown links and 27 fragments
resolve. Ten changed Markdown documents pass rendered text and structure
review. The staged tree equals the committed tree and its example blob matches
the independent binary source byte for byte.

### Hosted implementation acceptance

Implementation `70180da0af12745b666962def0202f655a76ced4` was published to
`origin/main` by ordinary fast-forward.
[Exact hosted run 42483458584](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/42483458584),
job 128740148623, passes all 20 steps, including 259 workspace tests, 14 adapter
tests, five sample tests, warnings-denied rustdoc and both whitespace checks.
The 222-line host sample matches the input run. Hosted Rust/Cargo 1.99.1,
rustfmt 1.10.0-stable and Clippy 0.1.99 ran on runner 2.338.2 with
`windows-2025-vs2026` image `20261103.298.1`, matching the input.

Codex accepts the bounded host-consumer checkpoint. This record changes only
documentation and receives its own exact hosted inspection. The nightly run
record retains the result for that revision.

## Retained ingress follow-up

Root Codex and independent Codex reviewed RFF-LIB-REQ-014 revision 4 against
[ADR-0039](../adr/0039-runnable-command-session.md#retained-ingress-follow-up).
Input `9dbab6ad0432902f319af304d64c35232bc2a2ea` matched refreshed origin.
[Exact input hosted run 42483635231](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/42483635231)
passed 20 steps, 259 workspace tests, 14 adapter tests, five sample tests,
warnings-denied rustdoc, both whitespace checks and the 222-line sample.
The local input baseline passed after rerunning the workspace tests.
Windows Application Control returned OS error 4551 before the first run
could execute the existing message bus test binary. The same binary passed
on focused replay and the full replay completed without configuration changes.

Root Codex ran the following against the implementation on Windows with
Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and Clippy 0.1.98:

```powershell
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
$env:RUSTDOCFLAGS = '-D warnings'
cargo doc --locked --workspace --all-features --no-deps
git diff --check
cargo test --locked --example command_session
cargo run --locked --example command_session
```

All passed, with 260 workspace tests and 14 focused tests.
`finite_session_prints_exact_results_and_separate_subscriber_observations`
covers the appended `InboxFull`, occupied result gate, explicit retry and
exact FIFO results before separate replies. The new test
`pending_ingress_survives_stop_and_clears_only_after_admission` covers
`Unavailable`, same-command admission after restart, an empty turn, and
separate callback execution. The existing 13 test histories remain.
Independent source review found that the typed error propagates before slot
mutation. The normal configured session does not exercise that error branch.

Root Codex ran the complete
[independent binary recipe](../COMMAND_SESSION.md#verify-the-identical-independent-binary)
with `$framework` set to `E:/Projects/flight software framework` and
`$consumer` set to
`C:/Users/drrsm/AppData/Local/Temp/rff-command-session-8de3393b048644ba9df903b235a1abaa`:

```powershell
cargo new --bin --edition 2024 --vcs none $consumer
cargo add --manifest-path "$consumer/Cargo.toml" rust-flight-framework --path $framework --offline
Copy-Item -LiteralPath "$framework/examples/command_session.rs" -Destination "$consumer/src/main.rs"
cargo check --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets
cargo clippy --manifest-path "$consumer/Cargo.toml" --locked --offline --all-targets -- -D warnings
cargo test --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo run --manifest-path "$consumer/Cargo.toml" --locked --offline
cargo metadata --manifest-path "$consumer/Cargo.toml" --locked --offline --format-version 1
Get-FileHash -Algorithm SHA256 "$framework/examples/command_session.rs", "$consumer/src/main.rs"
```

All succeeded. Metadata confirms one independent binary member and one
framework path dependency. The framework has no dependencies. The source
bytes match, with SHA256
`80550edaa9d667a5f4d2a5b9020c65ea65f43c559a46d27448872cce254a0818`
and Git blob `cfb9febe7be6baf038d074379d52461bf5ee4c4e`. The independent
binary passed the same 14 tests. Both executable stdout captures match
byte for byte at 40 lines and 2,333 bytes. Their first 24 lines and 1,469
bytes match input stdout exactly. Raw local logs and captures are under
`target/review-ingress-recovery`.

The caller owns intake and may retry or abandon the saved command.
Admission is an inbox enqueue. Later stop or failure can discard that
copy. The scenario uses one trusted serial host and demonstrates local
results and reply observations.

Root and independent Codex reviewed the complete diff, including rendered
content and structure for ten changed documents. The implementation review
covered 55 Rust files, 25,708 physical lines and 1,398 comment-only lines,
with zero width findings and three unchanged fulfilled Clippy expectations.
All 679 relative paths, 34 fragments and 224 exact test references resolved.
The reviewed staged tree matches the published implementation. Its
command-session blob matches the verified source.

Implementation `b5e5ce0c0b48e23f4668fb512f3eab2094f4fc31` was pushed to
`origin/main` by ordinary fast-forward.
[Exact hosted run 42622185103](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/42622185103)
and job 129176860796 pass all 20 steps, including 260 workspace tests,
14 focused adapter tests, five focused sample tests, warnings-denied
rustdoc and both whitespace checks. The 222-line combined host sample
matches the input run. Hosted Rust/Cargo 1.99.1, rustfmt 1.10.0-stable and
Clippy 0.1.99 ran on runner 2.338.2 with Windows image 20261103.298.1,
matching input.

Codex accepts the bounded checkpoint. This record changes only documentation
and receives its own exact hosted inspection. The nightly run record
retains that result.

## Framed input follow-up

Root Codex and independent Codex reviewed RFF-LIB-REQ-014 revision 5 and
[ADR-0039](../adr/0039-runnable-command-session.md#framed-input-follow-up).
Input `aaf4b92a15a7a53448e0a59169f87890931fee24` matched refreshed origin.
[Exact input run 42622569988](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/42622569988),
job 129178163857, passed all 20 steps and 260 workspace tests. The input
local baseline and focused example passed.

Root Codex ran these checks on Windows with Rust/Cargo 1.98.0,
rustfmt 1.9.0-stable and Clippy 0.1.98:

```powershell
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
$env:RUSTDOCFLAGS = '-D warnings'
cargo doc --locked --workspace --all-features --no-deps
git diff --check
cargo test --locked --example command_session
cargo run --locked --example command_session
```

All passed, with 264 workspace tests and 18 focused tests. The four added
tests in [traceability](TRACEABILITY.md#stage-5-framed-input--2026-11-11)
verify short reads and returned errors, the gated next record during
inbox rejection, validation before issuing an ID, clean end of input,
truncation and defensive handling of an impossible count. The fixed
saturation scenario now stages the saved New from an in-memory cursor
and preserves the previous 40-line, 2,333-byte stdout exactly.

Root Codex ran every command in the
[independent binary recipe](../COMMAND_SESSION.md#verify-the-identical-independent-binary)
with framework `E:/Projects/flight software framework` and consumer
`C:/Users/drrsm/AppData/Local/Temp/rff-command-session-608e87afd5e940a6bf396dacfbaa51fe`.
Creation, offline dependency setup, copy, locked offline check, warnings-denied
Clippy, 18 tests, run, metadata and hashing all passed. Metadata shows one
independent binary workspace member, one framework path dependency and
no framework dependencies. The example and independent main match byte
for byte with SHA256
`66986420c0de2c005f623f6ef2da58f85edcd5ec7ce50916175b4b268e37e354`
and Git blob `03e5221cc89a002f0eab52ea692e3e7bdc5b27f9`.
The independent and workspace stdout captures match exactly.

The same reader and session own frame progress and ID issuance through
each turn. An admission result describes enqueue. This test domain uses
finite in-memory input and injected errors. Blocking and transport policy
depend on the caller's reader.

### Source and hosted acceptance

Root Codex reviewed the complete diff. Independent Codex reviewed the
source, decisions, tests and all 12 changed Markdown documents. Rendered
content and structure match their Markdown. All 688 relative paths, 42
fragments and 228 exact test references resolve. The audit covers 55
Rust files, 25,949 physical lines and 1,399 comment-only lines with zero
width findings and three unchanged fulfilled Clippy expectations. The
staged tree matches the committed tree and its example blob matches the
verified consumer source.

Implementation `12931b7e936b35bd0f4c9ffd15510213a6629efe` was pushed to
`origin/main` by ordinary fast-forward.
[Exact hosted run 42822018637](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/42822018637),
job 129849666161, passes all 20 steps, including 264 workspace tests, 14
adapter tests, five sample tests, warnings-denied rustdoc and both
whitespace checks. All 18 example tests appear in the workspace job.
The 222-line combined sample matches input. Hosted Rust/Cargo 1.99.1,
rustfmt 1.10.0-stable and Clippy 0.1.99 ran on runner 2.338.2 with
`windows-2025-vs2026` image `20261103.298.1`, matching input.

Codex accepts the bounded host-consumer checkpoint. The documentation
record revision receives a separate exact hosted inspection.

## Command clearing follow-up

RFF-LIB-REQ-014 revision 6 and
[ADR-0039](../adr/0039-runnable-command-session.md#command-clearing-follow-up)
use the existing stop count and the host's complete knowledge of the
producer's inbox admissions. Input `e3884ae1ec883178a01ef9c658dbddb439660e21`
matched refreshed origin.
[Exact input run 42822345190](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/42822345190),
job 129850769992, passed all 20 steps. The locked input baseline passed
264 workspace tests and the example ran successfully.

The 2026-11-12 local checks ran on Windows with Rust/Cargo 1.98.0,
rustfmt 1.9.0-stable and Clippy 0.1.98:

```powershell
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
$env:RUSTDOCFLAGS = '-D warnings'
cargo doc --locked --workspace --all-features --no-deps
git diff --check
cargo test --locked --test host_adapters
cargo test --locked --test host_sample
cargo run --locked --example host-echo
cargo test --locked --example command_session
cargo run --locked --example command_session
```

All passed, with 265 workspace tests, 14 adapter tests, five sample tests
and 19 focused example tests. The new transcript segment records the Retry
callback, two distinct New admissions cleared by successful stop, the
Retry result retained through restart and the empty restarted inbox. The
added backlog test verifies that the scenario leaves an unexpected earlier
command available for normal dispatch. Attribution requires complete
knowledge of admissions to the selected inbox.

Independent Codex ran every command in the
[independent binary recipe](../COMMAND_SESSION.md#verify-the-identical-independent-binary)
using consumer
`C:/Users/drrsm/AppData/Local/Temp/rff-command-session-151dfca7b3fd4e9aa4abd2e5179679df`.
Creation, dependency setup, source copy, locked offline check, Clippy with
warnings denied, 19 tests, run, metadata and hashing all passed. Metadata
shows one independent binary workspace member and one framework path
dependency. The framework has no dependencies. The two source files match
byte for byte with SHA256
`e6fcb31b2e41b651b24fcbe258a655f9c5cfc2b6066327a51ea10b9b588d8be0`
and normalized Git blob `52b083ee3636a0283f7e8163e54c805f86cf4797`.
Both executables emitted the same 51 lines and 2,904 bytes, including the
exact 40-line, 2,333-byte input prefix.

Root and independent Codex reviewed the complete implementation diff.
The audit covers 55 Rust files, 26,042 physical lines and 1,400
comment-only lines with no width findings and three unchanged fulfilled
Clippy expectations. All 699 relative paths, 48 fragments and 229 exact
test references resolve. All nine changed Markdown documents passed
rendered content and structure review.

Implementation `1b746222d535eb467236c85c69170f7888576f58` matches the
reviewed staged tree and was published by an ordinary fast-forward push.
[Exact hosted run 43045074920](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/43045074920),
job 130606750782, passed all 20 steps. The job ran 265 workspace tests,
including all 19 command-session tests, 14 adapters and five sample tests.
Warnings-denied rustdoc and both whitespace checks passed. The 222-line
combined sample matched the input run. Hosted Rust/Cargo 1.99.1, rustfmt
1.10.0-stable and Clippy 0.1.99 ran on runner 2.338.2 with
`windows-2025-vs2026` image `20261103.298.1`.

Codex accepts this bounded serial host checkpoint. The evidence covers
successful stop with known admissions and a retained earlier callback
result. The record revision receives a separate hosted check.

## Message-failure diagnostics follow-up

RFF-LIB-REQ-014 revision 7 and the
[ADR-0039 follow-up](../adr/0039-runnable-command-session.md#message-failure-diagnostic-follow-up)
compose the completed message-failure API into the existing executable.
Input `d252d50d77230de7299ed3ed20d6d4fcda5f0d27` was clean on main and
matched refreshed origin/main. Exact input
[run 45329451567](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/45329451567),
job 138226818201, passes all 20 steps and logs the expected checkout.

The 2026-11-25 locked input baseline passes 311 workspace tests,
format/check/Clippy, warnings-denied rustdoc and whitespace. Both the
command session and combined sample run successfully. The source-policy
input audit covers 60 Rust files, 29,418 physical and 1,550 comment-only
lines with zero width findings and three unchanged expectations. All 803
relative paths, 88 fragments and 271 exact test references in 130 Markdown
files resolve. No source-quality policy, dependencies or workflow change.
Local Rust/Cargo 1.98.0, rustfmt 1.9.0-stable and Clippy 0.1.98 remain;
input hosted tools are Rust/Cargo 1.100.0, rustfmt 1.11.0-stable and Clippy
0.1.100 on runner 2.338.2/image `20261116.315.1`.

Required completion commands:

```powershell
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
$env:RUSTDOCFLAGS = '-D warnings'
cargo doc --locked --workspace --all-features --no-deps
git diff --check
cargo test --locked --example command_session
cargo run --locked --example command_session
cargo test --locked --test host_adapters
cargo test --locked --test host_sample
cargo run --locked --example host-echo
```

All completion commands above pass: 316 workspace tests, 24 focused example
tests, 14 adapter tests and five sample tests. All 222 combined sample stdout
lines match input. Five new histories cover admitted failure/cleanup and
peer replies, saturated original-timestamp retry, occupied-result suppression,
FIFO/suffix recovery with peer progress and maximum supported render fields.
All 19 previous command histories remain. An initial expected-error-string
mismatch, must-use warning and test function-size/drop findings were corrected
before the accepted runs; no waivers or policy thresholds changed.

The identical independent binary recipe passes creation, offline path
dependency setup, all-target locked offline check/Clippy, 24 tests, run and
metadata at
`C:/Users/drrsm/AppData/Local/Temp/rff-command-session-adb43dd155dc467b99fc623c3dbef877`.
Metadata shows one edition 2024 binary workspace member, its sole framework
path dependency and a two-package graph. The framework has no dependencies.
Exact source equality covers 77,697 bytes and 2,155 lines, SHA256
`14b0690e4b64afbd2a9b32aa5fc9fd331255476ab2e8f1a7a75be6b8e5e785d4`
and Git blob `b01d2741825ec0e14feea121d81e506628c9d616`. Both executables
emit the same 65 lines/3,764 bytes, SHA256
`97d7e69bee76be53459b8c521daa1cb56edfd03aaba7c56a688820e00541d354`,
including the exact 51-line/2,904-byte input prefix.

Root Codex and independent Codex accept the complete implementation source
and documentation diff without findings. The final audit covers 60 Rust
files, 29,932 physical and 1,552 comment-only lines with zero width findings
and three unchanged fulfilled expectations. All 817 relative paths, 100
fragments and 276 exact test references in 130 Markdown files resolve.
All 12 changed Markdown documents pass rendered content/structure review;
this is not browser pixel QA.

The reviewed staged tree `567b732f9a355845f57bf3eb3cca844796d93102`
matches implementation `04521873273b581a3e6b529ff3e5a14f8e4aff34`,
published to origin/main by ordinary fast-forward. Root and independent
Codex inspect exact
[run 45555614969](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/45555614969),
job 139006820729: all 20 steps pass at the logged implementation SHA,
including 316 workspace tests, all 24 command histories, 14 separate
adapter tests, five separate sample tests, warnings-denied rustdoc and
both whitespace checks. All 222 combined sample stdout lines match input.
Hosted tools, runner and Windows image match the input versions above.
Codex accepts this bounded public-consumer checkpoint. This evidence-only
completion receives its own complete review and exact hosted inspection;
final record-head evidence remains in automation memory.
Temporary raw logs, source hashes, metadata, audits and hosted evidence are saved under
`target/review-2026-11-25-command-diagnostics` and are not maintained gates.
The bound is one terminal producer failure; further roles or recovery need
a new retention policy. Callbacks, clocks and writers must return. Event
admission, subscriber handling and writer acceptance remain distinct local
observations without physical/durable delivery or recovery guarantees.

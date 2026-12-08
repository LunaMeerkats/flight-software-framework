# Command file input review

Date: 2026-12-09. Reviewer: Codex, with independent Codex source/diff review.
Scope: RFF-LIB-REQ-014 revision 8 / ADR-0058. Local verification passed;
complete review and exact published-revision verification recorded separately.

## Input and decision

Clean input main a6c955f3685d69f074c19619137717efa62ff205 matches refreshed
origin/main. Exact input run 47830987608/job 146669513141 passes twenty steps.
Locked local format/check/Clippy/test/warnings-denied rustdoc pass 407 tests;
eighteen Python tests and pinned quality pass. Local Rust/Cargo 1.98.0,
rustfmt 1.9.0-stable, Clippy 0.1.98 and Python 3.14.5 are separate from hosted
1.100.1. Raw command logs/reports are under target/review-2026-12-09.

The current executable only selects fixed input. Root and independent Codex
source assessment found that existing NewInput, Session and SlotOutput can
compose actual file input without a new public API. ADR-0058 compares a duplicate
example, a library runner, unbounded intake and automatic retry. The source
register records official File/Read/Write/args_os contracts and local policies.

## Implementation and local verification

One optional OS-string file path selects the same example's serial input driver.
Argument count is checked before opening input. Each staged New request has a
separate admission turn, guarded producer/result observation and two guarded
subscriber/output observations. Only then can another record be read. Normal
EOF stops producer, second subscriber and first subscriber, checks zero discarded
deliveries, prints completion and flushes. Returned errors exit without host
retry or extra cleanup. Final output/flush can fail after normal stops. Default
formatted diagnostics retain standard Write::write_fmt internal Interrupted
retry; direct reader and presenter calls propagate the original error.

All commands below completed successfully from the repository root:

```text
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo doc --locked --workspace --all-features --no-deps
cargo test --locked --example command_session
cargo run --locked --example command_session
python -m unittest discover -s tools/tests -v
python tools/code_quality.py --history-ref a6c955f3685d69f074c19619137717efa62ff205 --output target/review-2026-12-09/final-quality --check
python tools/code_quality.py --output target/code-quality --check
git diff --check
```

RUSTDOCFLAGS=-D warnings precedes rustdoc. Workspace tests total 418; focused
tests total 35, retaining the earlier 24 and adding eleven. Tool tests total 18
and remain local only. Final quality covers 71 Rust files, 1,644 named functions,
278 closures and zero expression candidates or cognitive estimates above 15.
Independent CSV/metadata inspection confirms all source/tool fingerprints and
same input history anchor. New advisory findings are the two serial driver
functions: run_input_session CCN 14/cognitive 7/nesting 2 and run_input_command
CCN 16/tokens 333/cognitive 8/nesting 2. Their linear propagation and explicit
guarded turns remain coherent; extraction would scatter the selected policy.
No function-size waiver is needed. Advisory totals: 200 token, 23 CCN, nine
nesting, four parameter and nine NLOC prompts. Existing main changes cognitive
0 to 1/CCN 1 to 4/tokens 32 to 94; shared banner extraction reduces run_session
CCN 29 to 28/tokens 372 to 360/NLOC 37 to 30. Other files' body metrics and
hotspot rankings/maxima are unchanged. Source, dependencies, workflow, lints
and waivers outside the single example remain unchanged.

The new tests exercise exact ordered multi-record output, three-byte short writes
with a shared read/output observer, one-byte short reads, empty input, original
owned reader/presenter/flush error identity, no later read after presenter failure,
malformed/truncated tails preserving earlier output, overreported input, argument
parsing and rejected admission/occupied result guards. Exhaustion accepts IDs
1..=255, rejects record 256 after exactly 512 one-byte reads and leaves record
257 unread. The normal maximum is separately exercised with an actual file.
A draft error-fixture coercion failed three identity tests; corrected explicit
trait-object boxing precedes every final passing run. No waiver was added.

## Identical independent binary and actual files

Actual package:
`C:/Users/drrsm/AppData/Local/Temp/rff-command-file-480b14239ecb4143a1779c06f6f72eaa`.
The guide's cargo new/add/copy recipe and these commands pass (substitute that
absolute path for CONSUMER):

```text
cargo new --bin --edition 2024 --vcs none CONSUMER
cargo add --manifest-path CONSUMER/Cargo.toml rust-flight-framework --path "E:/Projects/flight software framework" --offline
cargo check --manifest-path CONSUMER/Cargo.toml --locked --offline --all-targets
cargo clippy --manifest-path CONSUMER/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo test --manifest-path CONSUMER/Cargo.toml --locked --offline
cargo run --manifest-path CONSUMER/Cargo.toml --locked --offline
cargo metadata --manifest-path CONSUMER/Cargo.toml --locked --offline --format-version 1
```

All 35 identical tests pass. Metadata confirms one edition-2024 binary/workspace
member, sole framework path dependency and two packages; the library has no
dependencies. Exact copied source: 94,157 bytes / 2,618 lines, SHA256
`92afb6d0184be2f54c800f9c1ab7e53aebe24d4554bb72185ea0347a74fc185e`.
The no-argument stdout matches the input revision byte-for-byte, all 65 lines.

Both cargo run commands also pass the same valid-file argument after `--`.
Direct repository/independent executable invocations exercise six actual binary
files: valid [1,3,1,40], empty, malformed [1,3,9,8,1,40], truncated [1,3,1],
255 valid [1,255] records and 257 [1,0] records. Valid/empty/maximum succeed with
13/3/1,278 output lines and normal completion; malformed/truncated stop after
the earlier command's seven-line prefix. Exhaustion retains 255 commands'
observations (1,277 lines) without completion. Both binaries return identical
stdout/stderr and success/failure outcomes in every case. Missing input and
extra arguments fail before any stdout; extra-argument InvalidInput precedes
opening the deliberately missing path.

Exact invocation arrays/results are in consumer-commands.json; raw stdout/stderr,
metadata, files and source summary are beside it under target/review-2026-12-09.
The ignored verification harness completed all 25 invocations. These executable
checks verify this consumer, not filesystem snapshotting or general transport.

## Complete review and publication

Root and independent Codex source/diff review find no blocking design defect.
Independent evidence review corrected the metric comparison above; no code
correction was needed. Whole-tree audit covers 71 Rust files, 37,274 physical and
1,884 comment-only lines with zero width findings and three unchanged fulfilled
expectations. All 1,199 relative paths, 118 fragments and 373 exact test references
resolve across 172 Markdown files. All thirteen changed documents pass rendered
content/structure inspection: prose, headings, code, links and tables agree without
malformed nesting or replacement characters. This is not browser pixel QA.
Root and independent Codex accept implementation tree
9c5e5043dd7b3a734dc7b5d7ce96504e1d34694d without unresolved findings.
Accepted and committed binary patches match exactly. Ordinary fast-forward push
publishes 6f8176557113e1ecf493272ae072fc120ef66969; that checkpoint is clean.

Exact [push run 48159827879](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/48159827879),
job 147809045967, passes all twenty steps: 418 workspace tests, separate fourteen
adapter/five sample tests, warnings-denied rustdoc, sample execution and both
whitespace checks. The logged checkout matches. All 222 combined-sample lines
equal input. Connector job/full-log inspection agrees with raw metadata/logs on
the revision, test count and sample. Hosted Rust/Cargo 1.100.1, rustfmt 1.11.0,
Clippy 0.1.100, runner 2.338.2 and image 20261129.326.1 match input. Python checks
remain local only; no workflow change is introduced.

The exact default guide quality command also passes at the implementation head.
Its function/expression CSV bytes equal the fixed-history report. Current-history
command-session touches increase eight to nine and attention 80 to 90; other
hotspot leaders/maxima are unchanged. This is expected provenance, not increased
source complexity. Both reports retain identical source/tool fingerprints.

This five-document completion preserves executable/tool/configuration source and
receives separate rendered-document/diff acceptance and exact published-head CI
inspection. Final commit/result remains in automation memory after those checks.
No implementation work remains. Stop after this one consumer increment.

## Limits

This is one controlled public-API consumer, not general adoption or stability.
Earlier command/output effects survive later failure. Error teardown drops the
session without proving callback cleanup. Calls must return. Logical slots and
read-call limits establish neither whole-process memory nor deadlines. Explicit
flush establishes neither durable nor physical delivery, and observed EOF is
not an atomic filesystem snapshot. No tag, release, crate publication or
deployment is authorized by this evidence.

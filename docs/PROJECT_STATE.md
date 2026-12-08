# Project state

## Current milestone

Stage 5 practical-library development. RFF-LIB-REQ-014 revision 8 / ADR-0058
connects the command consumer to an actual binary input file. Existing public
APIs support separate bounded intake, admission, dispatch and output turns.
The default scenario remains unchanged; library APIs and dependencies do not grow.

## Verified baseline

Clean input main a6c955f3685d69f074c19619137717efa62ff205 matches refreshed
origin/main. Exact input CI 47830987608/job 146669513141 passes twenty steps,
407 workspace tests and separate fourteen adapter/five sample tests. Locked
local input format/check/Clippy/test/warnings-denied rustdoc passes 407 tests;
eighteen Python tests and pinned quality pass. Local Rust/Cargo 1.98.0 and Python
3.14.5 remain separate from hosted Rust/Cargo 1.100.1. Final locked Cargo baseline
passes 418 tests, static checks and warnings-denied rustdoc. All 35 command-session
tests and identical independent check/Clippy/test/run/metadata pass. Actual valid,
empty, malformed, truncated, maximum and exhausted files agree across binaries;
the 65-line default stdout is unchanged. Eighteen tool tests and final pinned
quality pass. Whole-tree widths, three unchanged expectations, links/testrefs and
thirteen rendered documents pass. Root/independent review accepts implementation
tree 9c5e5043dd7b3a734dc7b5d7ce96504e1d34694d. Published implementation
6f8176557113e1ecf493272ae072fc120ef66969 passes exact CI 48159827879 /
job 147809045967, all twenty steps, 418 workspace and separate fourteen adapter/
five sample tests; all 222 sample lines equal input. Connector/raw inspection
agrees; hosted toolchain/runner/image match input. Default quality also passes
at the implementation head with identical function/expression measurements.

## Current architecture

One unpublished package retains synchronous lifecycle/work, bounded messaging,
clocks, schedules, events and validated configuration. Optional file mode serially
finishes each New request's result and both replies before another read. Existing
reader and presenter retry primitives retain their contracts; this driver performs
no host retry after a returned error. Standard formatting keeps its own behavior.

## Work in progress

Implementation and local verification are complete. The
[guide](COMMAND_SESSION.md), [decision](adr/0058-command-file-input.md) and
[focused review](verification/COMMAND_FILE_REVIEW.md) record bounds, error policy
and actual evidence. No implementation remains. This five-document evidence
completion receives separate review and exact published-head CI inspection;
final commit/result remains in automation memory.

## Highest risks and uncertainties

- Earlier callbacks/output remain observable after a later input or writer error.
- Error teardown adds no cleanup callbacks; final output can fail after stops.
- Calls must return. Reader-call bounds prove no deadline or total-memory limit.
- EOF is not an atomic snapshot; writer acceptance/flush proves no durability.

## Important unresolved decisions

Dynamic agendas, schedule cancellation, broader orchestration, MSRV and persistence
remain undecided. Release, platform, security and other consequential decisions
retain their gates.

## Most likely next task

Assess concrete developer friction after the actual-file consumer is verified.
Choose a demonstrated capability/error/resource gap before adding runner services,
protocol machinery or automatic recovery.

## Latest run

2026-12-09. Selected optional finite file input, reusing the existing command
reader/session/output boundaries. Local and identical independent checks pass;
root/independent acceptance and exact implementation CI pass. Stop after this
one coherent increment; the evidence completion retains its own exact checks.

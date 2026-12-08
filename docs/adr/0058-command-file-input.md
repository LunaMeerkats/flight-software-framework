# ADR-0058: Bounded command session from a host file

- Status: Accepted; verification recorded separately
- Date: 2026-12-09
- Scope: Public-only command consumer, RFF-LIB-REQ-014 revision 8

## Context

The executable selects a fixed scenario. Its NewInput already stages two-byte
records with checked IDs and a saved command, but receives fixed Cursor bytes.
A developer needs an actual file-to-command-to-output composition.

## Decision

One optional file path selects a serial driver in the same example. No argument
preserves the original scenario. Reject extra arguments before opening input.
Each complete [1, value] record stages one New command. Its separate admission,
producer dispatch, result output and both subscriber observations finish before
another record is read. Reuse existing gates and bounded presenters. Retry and
Cancel remain typed host decisions.

Accept empty input. Fail on the first invalid/truncated record, exhausted issuer,
I/O error returned to the driver or unexpected turn. Do not perform host retries.
Reader and bounded presenter turns propagate Interrupted and WouldBlock;
incidental formatted diagnostics retain standard Write::write_fmt behavior,
which can retry Interrupted internally. Existing primitives retain explicit
retry capabilities. Normal EOF
selects stop on all three applications and explicitly flushes output. Errors
return and drop the local session without adding cleanup callbacks. Final output
or flush failure can occur after normal stops.

At most 255 commands complete. Each positive read supplies at least one of two
record bytes. EOF after 255 records needs at most 511 calls; a rejected 256th
record needs at most 512 calls. Bad records/errors terminate sooner. Storage
retains existing finite slots and one 128-byte line. These are logical/read-call
bounds, not process-memory or blocking-time guarantees.

## Alternatives considered

- New example: duplicates the mission; extend its single-file copy recipe.
- Generic runner/transport: no missing public capability is established.
- Read-to-end or line input: unnecessary allocation and framing surface.
- Continue after bad records/retry all errors: requires additional limits and
  policy. Select immediate failure, retaining earlier observable effects.
- Interactive/network input: defer blocking, authentication and transport policy
  until a separately scoped concrete need exists.

## Evidence and consequences

SRC-RFF-COMMAND-FILE records project contracts and official Rust I/O sources.
The command guide and focused review record actual independent/file evidence.
No library API, dependency, upstream code or compatibility is introduced.

## Risks and revisit conditions

Later failure cannot undo earlier callbacks or accepted output. A writer can
accept a prefix before error; flush proves no physical delivery or durability.
Files may change during reading. Calls must return. IDs are session-local;
this is no authenticated protocol or deduplication scheme. Revisit for recovery,
more operations, different framing or multiple in-flight requests.

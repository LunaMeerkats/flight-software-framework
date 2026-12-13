# ADR-0062: One configuration command from a host file

- Status: Accepted; implemented, verified and reviewed by Codex
- Date: 2026-12-14
- Scope: RFF-LIB-REQ-026 revision 2

## Context

ADR-0051 stages a command-owned request for a later host activation turn but
its executable uses only fixed commands. ADR-0049 reads real configuration
input and replaces directly, bypassing command admission and result ownership.
The current APIs already compose this missing integration; another library
primitive is unnecessary.

## Decision

Extend configuration_commands with one optional file path and preserve the
no-argument scenario. Read one [correlation, schema, percent] frame into four
inline bytes. Require an observed zero-length read before returning the owned
request; reject the fourth byte immediately. Check reported counts before
indexing, preserve I/O error sources and propagate every error without retry.
Conforming readers require at most four calls, each with a nonempty buffer.

Reading has no runtime access. The serial driver admits the complete request,
dispatches the controller, activates on a separate turn, takes/presents the
local result and observes the active snapshot through the peer. Complete
semantic-invalid frames reach the retained validator and normal rejection
result; malformed files fail before admission. Normal completion stops both
applications and flushes the writer. Other errors propagate; no automatic
retry or guaranteed error teardown is introduced.

## Alternatives

- Directly reuse the configuration-input loader: it activates during reading
  and omits the command/request/result path this consumer needs to demonstrate.
- Read exactly three bytes: accepts a valid prefix without detecting trailing
  data; a byte limit does not establish EOF.
- Read the whole file into a Vec: unnecessary unbounded input ownership for a
  fixed three-byte contract.
- A generic input service or new example: adds an abstraction or duplicate
  mission before consumers establish common policies. Keep the reader local.

## Evidence and consequences

The existing application/shared-take/activation contracts remain authoritative.
Official Rust Read/Write documentation informs short reads, count validation,
EOF observations and explicit flush, as recorded in the source register.
The [focused configuration-command review](../verification/CONFIGURATION_COMMANDS_REVIEW.md#one-command-file-input--2026-12-14)
records passing input/final checks, fault readers, real files, identical
independent binary and source/diff review.
No library API, dependency, unsafe code or workflow change is selected.

## Risks and revisit conditions

EOF describes the reader's observation, not an atomic file snapshot. Every I/O
call, callback and validator must return. The driver takes results before
printing; output errors can lose the local presented result and leave effects.
Printing/flushing establishes neither durable activation nor physical delivery.
Correlation bytes add no authentication or duplicate suppression. Revisit for
multiple commands, persistent results, recoverable partial output, concurrent
hosts or a shared input policy supported by more than one actual consumer.

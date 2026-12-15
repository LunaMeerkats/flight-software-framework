# ADR-0063: Retain configuration results across explicit output turns

- Status: Accepted; implemented and locally verified 2026-12-16
- Date: 2026-12-15
- Scope: RFF-LIB-REQ-035

## Context

ADR-0062's file driver takes a typed result before printing. Its tested policy
propagates output failure after activation and can lose the taken result. This
is a documented consumer limit, not a defect in configuration replacement.
A downstream serial host needs to keep its result and output progress while
choosing whether to attempt another write. Existing event and command presenters
already demonstrate an owned writer and accepted-byte cursor.

## Decision

Add one separate public-only integration consumer, configuration_result_output.
It owns one application request, one typed host result, one fixed render buffer,
one accepted-byte cursor and one writer. Controller dispatch and activation
defer while the result is occupied; healthy peer work remains selectable.
Each output turn performs at most one write. Every error retains the exact
result and previous progress. Complete acceptance moves the original result
to the caller; flush is a separate host operation. Preserve the existing
configuration-command example and its intentionally terminal driver policy.

No framework sink service, new library API, dependency or automatic retry is
needed. This tests composition of existing configuration, messaging and shared
application-inspection APIs rather than changing their contracts.

## Alternatives

- Extend the original file driver: viable, but changes its documented error
  policy and broadens a one-file sample. Keep its existing evidence intact and
  make the different host output policy independently usable and testable.
- Borrow a writer on each retry: permits accidental stream changes between
  accepted prefixes. Keep writer ownership with cursor ownership.
- Generic framework output service: result types, formatting, flushing and
  retry decisions remain mission policy; no common service boundary is shown.
- Repeat the whole rendered line after an error: duplicates any previously
  accepted prefix. Retain the unwritten suffix instead.

## Evidence and consequences

The source register records current repository evidence and official Rust Write
and Cursor documentation. The [focused review](../verification/CONFIGURATION_RESULT_OUTPUT_REVIEW.md)
records seven focused/identical-independent histories, the 446-test local
baseline and source review. Result ownership remains bounded
without a queue of responses. A second command can wait in its existing inbox;
completion permits another explicit dispatch and activation.

## Risks and revisit conditions

Calls must return; one call per turn establishes no deadline. The writer must
honour Write's accepted-count/error contract. An invalid count is detected but
its external effects cannot be inferred or undone. Acceptance and flush prove
neither remote processing nor durability. Dropping the host abandons retained
state; restart-safe replay, multiple outputs, concurrency and durable results
need separate contracts. Revisit if real consumers establish shared policy.

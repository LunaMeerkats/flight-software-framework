# ADR-0054: Conditional configuration request consumer

- Status: Implemented; local and independent-consumer evidence reviewed by Codex
- Date: 2026-12-03
- Scope: RFF-LIB-REQ-028 revision 1

## Context

A command can derive its configuration candidate from the snapshot observed
during dispatch, then wait in an application-owned slot for host activation.
Another explicit host replacement can make that observation stale. ADR-0051
intentionally demonstrates unconditional replacement. ADR-0053 now supplies
the current host view needed to express a different mission policy.

## Decision

Add a separate public-only integration consumer. A message callback captures
the current acceptance revision in one non-Copy controller request with its correlation
byte and fixed candidate. The host retains one typed result. On an exclusive
serial activation turn, it checks both local gates and Running lifecycle before
taking the request. It compares the saved revision with the active revision
and immediately delegates replacement only on equality. A mismatch becomes a
retained conflict containing expected/current revisions and correlation; no
validator call or configuration operation occurs. Replacement results retain
the existing exact typed error.

The guard means "the expected accepted snapshot is active now." Equal-byte
replacement changes acceptance identity and conflicts. Rejected replacement
does not. Replacement followed by rollback to the expected revision permits
activation deliberately. Dispatch captures the expectation, not enqueue time.
No application, host callback or other mutation intervenes between comparison
and replacement in this consumer's host turn.

## Alternatives

- Keep unconditional replacement: preserve the original example, but it does
  not protect this consumer's snapshot-dependent request.
- Compare bytes: misses a fresh acceptance of identical bytes. The selected
  policy concerns accepted snapshot identity rather than content equality.
- Add a framework conditional operation: no demonstrated ownership or API gap
  requires it for this serial host; existing APIs express the complete turn.
- Detect every intervening mutation: an opaque token combining revision
  high-water and active revision, or a mutation counter, needs a stronger public
  contract, context propagation and boundary rules. No current need justifies it.
- Bind expectation at ingress: requires an explicit command protocol and a
  different policy. It is outside this dispatch-derived request consumer.

## Evidence and consequences

Existing table, owner, command and snapshot contracts are the design authority.
The source register records those exact inputs. Nine public-only and identical
independent-consumer tests exercise conflict, lineage, lifecycle and bounded
ownership. The [focused review](../verification/CONDITIONAL_CONFIGURATION_REVIEW.md)
records passing local checks and root/independent Codex source review. Exact
hosted acceptance follows publication. Existing consumers remain unchanged.

## Risks and revisit conditions

Revisions carry no table origin. This consumer keeps one owner/table and a
single serial mutation boundary. Copied expectations do not refresh; an old
result is a local observation rather than remote acknowledgement. Slot bounds
do not bound callback or validator duration. Revisit for multiple requesters,
concurrent mutation, ingress-bound expectations, all-change detection or a
shared policy that cannot remain coherent in consumer code.

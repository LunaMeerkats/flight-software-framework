# ADR-0050: Dispatch-time configuration in message callbacks

- Status: Accepted and implemented
- Date: 2026-11-30
- Scope: RFF-LIB-REQ-025 revision 1

## Context

Ordinary work receives an immutable view of the runtime-owned validated table.
The finite input consumer can activate configuration between callbacks, but a
command consumer cannot read it while handling an inbox message. Copying the
table into application fields during ordinary work requires an extra host turn
and can leave the command policy stale after replacement or rollback.

[ADR-0018](0018-configuration-aware-work-context.md) explicitly deferred
message access until a concrete need arose. A command whose allowed percent
depends on the current validated limit provides that need. This decision
revises that deferral; the historical ordinary-work experiment remains evidence
for its original scope.

## Decision

Add configuration() to ApplicationMessageContext, returning the existing
optional ApplicationConfigurationView. The owner lends the active revision
and used bytes for the synchronous callback. No table means None; a table
with empty accepted bytes means Some. The message contains no implicit
configuration revision: the handler uses the snapshot active at dispatch.

Use disjoint application/configuration field borrows in the private runtime
invocation path, shared by ordinary work and message dispatch. Retain the
existing running-record validation and Failed commitment. The context can
publish while a copied immutable view remains live because its mutable bus
borrow is separate from the configuration borrow. Add no allocations,
dependencies, public generic parameters or callback signature changes.

Replacement and rollback still require exclusive runtime access between
callbacks. Lifecycle callbacks remain context-free. The view grants no
activation, rollback, dequeue, nested dispatch or general service access.

## Alternatives

- Application-owned cache refreshed during work: feasible mission policy when
  intentionally sampled, but does not supply current dispatch-time semantics.
- A common extensible service context: possible later, but changes both
  callback surfaces and chooses unrelated service boundaries without evidence.
- Bind a revision at admission: useful for some protocols, but requires an
  explicit mission format and old-snapshot retention policy. It is not the
  selected current-policy command consumer.

## Evidence and consequences

The existing runtime, configuration and dispatch contracts are the primary
design sources in SRC-RFF-MESSAGE-CONFIGURATION. The public consumer checks
limit decisions, revision lineage, same-context publication, absence, restart
and failure behavior. Independent-package checks establish this consumer's
public-API use; they do not establish general adoption or API stability.
Exact results and Codex review belong in the focused verification record.
The [completed review](../verification/MESSAGE_CONFIGURATION_REVIEW.md)
records local/independent checks and exact implementation hosted acceptance.

## Risks and revisit conditions

A queued command can see newer policy than its sender expected. A mission
requiring admission-time policy must define that explicitly. Table revisions
and application identities remain owner-scoped and do not validate origin.
Application copies remain stale until explicitly refreshed. Borrowing prevents
owner replacement through this API during callbacks, but does not prevent
application-defined shared effects. Callback errors preserve accepted peer
effects and add no transaction, recovery or diagnostic delivery guarantee.

Revisit when a concrete consumer requires another callback service, multiple
tables, admission-bound revisions or concurrency. Those needs are not inferred
from the existence of this accessor.

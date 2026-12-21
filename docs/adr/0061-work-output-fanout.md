# ADR-0061: Bounded ordinary-work output fan-out consumer

- Status: Accepted
- Date: 2026-12-13
- Scope: Fixed two-subscriber public-API consumer; no library behavior change

## Amendment for terminal failures — 2026-12-22

RFF-LIB-REQ-034 revision 2 adds an explicit way to end an incomplete
fan-out. Under the [lifecycle rules](../../src/lifecycle.rs), a Failed
subscriber cannot restart. Retrying forever blocks new work. Treating
Unavailable as permanent would also abandon a stopped subscriber. Ending
on the first failure would skip a healthy peer that has yet to accept.

Keep the transfer turn below intact. In a separate turn, inspect only
unaccepted subscribers and move the pending record and flags to the caller
if all of those subscribers have failed. Preserve the slot on lookup error
or deferral. This also handles two failures without inventing an acceptance.
The caller must handle each incomplete result within its own resource
limits. Revisit if Failed becomes recoverable or target identities change.

## Context

The ordinary-work output example fixes one subscriber and warns that replaying
partially accepted broadcasts can duplicate accepted copies. The separate
selective-publication consumer already records two inbox acceptance flags.
A downstream producer needs to join application-owned output transfer, production
backpressure and selected retries without copying private host-sample internals.
RFF-LIB-REQ-034 defines that bounded integration need before implementation.

## Decision

Add a separate public-only integration consumer using existing application
inspection, work configuration and MessagingRuntime::publish_to. One non-Copy
record captures revision/value during work. A separate turn takes it into one
host slot with two fixed acceptance flags. Defer new work while either slot is
occupied. Each selected transfer turn offers to at most one unaccepted target,
retaining state on full/unavailable/typed error and clearing only after both
inboxes accept. Gate subscriber dispatch while its output slot is occupied.

Keep the original single-subscriber example and selective-publication consumer
unchanged. This is one serial mission policy, not a new generic library service.
No clock, recurring runner, acknowledgement queue or background retry is needed.

## Alternatives considered

- Replay broadcast until complete: rejected because an earlier accepted peer
  can receive a duplicate while another target remains full or unavailable.
- Add a generic framework fan-out service: deferred; this concrete fixed topology
  is already expressible with targeted publication and application-owned state.
- Extend the existing one-subscriber example: viable but would obscure its simple
  retry invariant. Select a separate focused public consumer and short guide.
- Actual file-driven configuration commands: useful independent candidate; it
  closes a different input gap and is outside this increment.

## Evidence and consequences

Existing ownership, configuration and selected-publication contracts are the
primary evidence, recorded in the source register. No external source code,
uncertain language behavior, dependency, API, lint or workflow change is needed.
Verify saturation, lifecycle deferral/clearing, frozen record lineage, typed
publication errors, gates and subsequent production through an identical-source
independent Cargo package. Record actual results in the focused review.

## Risks and revisit conditions

Acceptance records inbox enqueue only. Stop/failure may clear accepted copies;
flags stay accepted and no reoffer occurs. Thus the policy can lose a copy and
supplies no atomicity, processing acknowledgement, durability or recovery.
Callbacks must return; fixed logical counts do not prove total memory/deadlines.
Revisit for a demonstrated dynamic topology, required processing acknowledgement,
multiple pending outputs or a different replay/loss policy. Such needs require
new bounds and contracts rather than silently generalizing these two flags.

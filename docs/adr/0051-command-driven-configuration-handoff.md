# ADR-0051: Command-driven configuration handoff

- Status: Accepted; implemented, verified and reviewed by Codex
- Date: 2026-12-01
- Scope: RFF-LIB-REQ-026 revision 1

## Context

ADR-0050 lends immutable configuration during a message callback and keeps
replacement exclusive between callbacks. ADR-0049 activates finite host input;
neither demonstrates a command requesting a later configuration change.
ADR-0044 already demonstrates an application-owned non-Copy value moved through
a shared take method. Composing these boundaries closes the integration gap
without another framework service.

## Decision

Add one public-only runnable consumer with an application-owned
`Cell<Option<Request>>` and one host-owned typed activation result. The message
callback checks a three-byte command frame and stages its correlation byte and
two candidate bytes. The retained configuration validator checks semantics on
the explicit later host activation turn. Semantic rejection is a normal host
result, not a returned callback failure.

The serial host gates controller dispatch while either local slot is occupied.
It takes a request only with an empty result slot and Running requester. The
shared application borrow ends before exclusive runtime replacement. A result
retains the original ID and exact typed Result; the host takes it explicitly
before selecting another controller command. Healthy peer turns stay selectable.
An idle activation does not call replacement or allocate a revision.

The consumer retains pending application effects through stop and failure.
Stopped requests defer until explicit restart; Failed requests remain retained
and cannot be activated by this policy. The host can explicitly take and dispose
of a request if abandoning it. The recipe adds no automatic cancellation or
recovery policy and no mutable runtime/application accessor.

## Alternatives

- Mutable message-context activation: would couple callback and table ownership
  and expand the service boundary without a need unmet by explicit host turns.
- Host-only file or literal replacement: remains valid, but does not demonstrate
  the command-to-host ownership and backpressure gap selected here.
- Publish a configuration command to another application: still needs a host
  activation boundary and adds another inbox/dispatch stage for this one request.
- A general framework request queue: defer until multiple consumers show a
  common policy that existing owned state and inspection cannot express.

## Evidence and consequences

Existing public contracts are the design authority; the source register records
the adopted composition. The [focused review](../verification/CONFIGURATION_COMMANDS_REVIEW.md)
records passing local/independent-binary checks and complete root/independent
Codex source/document/diff review. Exact hosted acceptance is separate.
Historical consumers and library APIs remain regression evidence. No dependency
is added.

## Risks and revisit conditions

Correlation bytes can repeat and provide no authentication, duplicate suppression
or external acknowledgement. Results record local activation only. Slot bounds
do not impose a deadline; validators and callbacks must return. Terminal failure
can retain a staged request and other effects. Revisit for concurrent hosts,
multiple requesters, remote transport, ambiguous delivery, admission-bound
versions or a shared activation policy that needs a library abstraction.

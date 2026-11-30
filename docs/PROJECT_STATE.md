# Project state

## Current milestone

Stage 5 practical-library integration. RFF-LIB-REQ-026 revision 1 / ADR-0051
select a public-only command-driven configuration handoff using existing APIs.
The reviewed v0.1 host milestone remains the regression baseline.

## Verified baseline

Clean input main 5bbb2c40271582d256f1101cf7ccd0d1f75efd9f matches refreshed
tracking and live origin/main. Locked local format/check/Clippy, 355 workspace
tests, warnings-denied rustdoc and whitespace pass. Local Rust/Cargo 1.98.0,
rustfmt 1.9.0-stable and Clippy 0.1.98 remain unchanged. Final format/check/
Clippy, 365 workspace tests, warnings-denied rustdoc and whitespace pass.
Ten identical independent binary tests, metadata, exact bytes/SHA256 and
16-line stdout equality pass. The [focused review](verification/CONFIGURATION_COMMANDS_REVIEW.md)
records actual commands and evidence. Publication and exact hosted checks follow
complete source/document review.

## Current architecture

One unpublished package owns synchronous lifecycle/work, bounded messaging,
manual/host time, schedules, events and optional validated configuration.
The new consumer composes immutable callback views, shared application take
and exclusive host replacement. It owns one pending request and one typed
host result. Controller dispatch gates on occupied slots; activation also
requires a Running requester. Historical consumer and library contracts remain.

## Work in progress

No implementation remains. Local and independent checks plus complete root/
independent source/document/diff review pass. Publication and exact hosted
inspection remain; PLANS.md records the stopping point.

## Highest risks and uncertainties

- Stopped/Failed requesters retain staged effects. Stopped can restart;
  Failed needs explicit host disposal if abandoning its request.
- Correlation bytes can repeat; local result taking supplies no remote
  acknowledgement, authentication, duplicate suppression or durable activation.
- Callbacks and validators must return. Finite slots do not impose deadlines.

## Important unresolved decisions

MSRV and external interchange/persistence remain undecided. Release, platform,
security, major API freeze and other consequential decisions retain gates.

## Most likely next task

Assess a concrete conditional-activation need when configuration changes between
request staging and host activation, before adding admission-bound versions.

## Latest run

2026-12-01. One public-only command-to-configuration consumer passes 365 local
workspace and ten independent tests. Complete source/document/diff review
passes with no remaining findings. Publication and exact hosted verification
remain to be completed.

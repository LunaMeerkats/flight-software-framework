# Rust Flight Framework documentation

[Get started](GETTING_STARTED.md) by running the quickstart and using the library from your own Cargo project. Run `cargo doc --locked --no-deps --open` from the framework checkout to browse the API reference.

## Build an application

- [Plan resources and setup recovery](RESOURCE_BOUNDS.md) across queues, reports, configuration, schedules and host-owned slots.
- [Choose command outcomes and error policy](COMMAND_OUTCOMES.md) before treating a negative response as terminal callback failure.
- [Compose independent applications](COMPOSING_APPLICATIONS.md), [handle a burst](COMPOSING_APPLICATIONS.md#run-a-burst-without-losing-queued-commands) and [try your own commands](COMPOSING_APPLICATIONS.md#try-your-own-commands) as the inboxes fill.
- [Handle partial startup](STARTUP_CLEANUP.md) and retain every reverse cleanup result.
- [Load bounded configuration input](CONFIGURATION_INPUT.md), validate before activation and observe later work.
- [Apply configuration during message handling](MESSAGE_CONFIGURATION.md) using the policy active at dispatch.
- [Request configuration from a command](CONFIGURATION_COMMANDS.md), read one binary file and activate it on an explicit host turn.
- [Retain configuration-result output](CONFIGURATION_RESULT_OUTPUT.md) across short writes and explicit retries.
- [Check a request's expected snapshot](CONDITIONAL_CONFIGURATION.md) before host activation and retain explicit conflicts.
- [Run a command session](COMMAND_SESSION.md) from a binary input file or the fixed scenario, with reply routing, host output and returned-callback diagnostics.
- [Retry selected subscribers](SELECTIVE_PUBLICATION.md), [send replies from a callback](CALLBACK_PUBLICATION.md), or [correlate retries and cancellations](CORRELATED_COMMANDS.md).

## Schedule and observe work

- [Inspect application-owned state](APPLICATION_INSPECTION.md) between callbacks, including retained failure diagnostics.
- [Inspect the oldest message](INBOX_INSPECTION.md), [check for a full inbox](INBOX_INSPECTION.md#check-for-a-full-inbox) or [defer a relay](INBOX_INSPECTION.md#keep-relay-input-queued-under-backpressure) before dispatch.
- [Inspect active configuration](HOST_CONFIGURATION.md) from the host without invoking a callback.
- [Take ownership of application output](OWNED_OUTPUT.md) through a shared application method and retain rejected sink offers.
- [Inspect finite scheduled work](FINITE_SCHEDULE.md) before choosing a wait or deferring occupied output.
- [Release finite work](FINITE_WORK_RELEASE.md) and select existing work diagnostics on an explicit host turn.
- [Discard a pending finite item](FINITE_WORK_DISPOSAL.md) for a disabled application while retaining later peer entries.
- [Release recurring work](PERIODIC_WORK.md) using an injected clock.
- [Poll against host elapsed time](HOST_CLOCK.md) with a finite caller-owned loop.
- [Continue periodic peer work](PERIODIC_PEER.md), retry two queue-rejected failures and optionally prioritize their admission.
- [Send work output to two subscribers](WORK_OUTPUT_FANOUT.md) with retained per-target acceptance and selected retry.
- [Transfer ordinary-work output](ORDINARY_WORK_OUTPUT.md) through a bounded slot and account for backpressure.
- [Attribute diagnostics to an application](APPLICATION_WORK_IDENTITY.md) and [check for overdue samples](HOST_PROGRESS.md).
- [Filter optional events](EVENT_FILTERING.md) or [write queued events to a host stream](EVENT_OUTPUT.md).
- [Report returned start errors](START_FAILURE_EVENTS.md) and retain primary diagnostics during separate cleanup.
- [Report returned stop errors](STOP_FAILURE_EVENTS.md) after owner cleanup, with exact errors and explicit event saturation.
- [Report returned message-callback errors](MESSAGE_FAILURE_EVENTS.md) with preserved cleanup and explicit event saturation.
- [Run the combined host sample](verification/HOST_SAMPLE.md) for lifecycle, configuration, scheduling, and a returned work failure.

## Explore the project

- [Review complexity and hotspots](CODE_QUALITY.md) with pinned local Rust tools and source review.
- [Project state](PROJECT_STATE.md) and [roadmap](ROADMAP.md) show the current milestone and planned work.
- [Architecture](ARCHITECTURE.md) and [design decisions](adr/) explain how the framework is organised.
- [Requirements](REQUIREMENTS.md) and [verification traceability](verification/TRACEABILITY.md) connect behaviour to its checks.
- [Contributing](../CONTRIBUTING.md) covers local checks, issue reports and pull requests.

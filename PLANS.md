# Clarify command outcomes and callback error policy

## Objective and context

Make existing command rejection and error handling discoverable from the entry
guides and public dispatch documentation. The quickstart deliberately turns an
invalid percentage into terminal failure; other supported consumers return a
negative command decision while the callback succeeds. A developer needs to
choose that policy before propagating validation errors from a callback.

This is existing RFF-LIB-REQ-001 error-handling guidance under ADR-0025. Compare a
new recoverable-error API, another command consumer and a source-linked decision
guide. Select the guide: current public APIs and tested consumers already support
both policies. No behavioral requirement, architecture or executable change is
needed. Preserve existing consumer sources and transcripts.

## Acceptance and components

- Distinguish enqueue, successful callback, mission command result and writer
  acceptance using a short table and links to maintained compiling consumers.
- Explain expected negative decisions, terminal returned errors, selected cleanup,
  retained peer effects, bounded feedback gates and explicit retry ownership.
- Link the guide from getting-started, composition and the documentation index.
  Clarify the same policy in MessagingApplication and MessageDispatchOutcome
  rustdoc; change no signature, callback or execution policy.
- Record repository and official Rust error-propagation provenance, existing test
  mapping, actual checks, limitations and independent Codex review.
- Pass locked Cargo, warnings-denied rustdoc, Python tool tests and pinned quality
  checks. Verify the changed setup guides using their identical independent
  binaries. Inspect source widths, links, rendered documents and the complete diff.
- Commit on main, ordinary-push to origin/main and inspect exact-revision CI.

## Risks and safe stopping point

Callback success does not imply domain acceptance or delivery. A negative reply
may itself be rejected by an inbox; retained feedback needs a host-chosen bound.
Returning Err after publication does not undo peer effects. Retry choices depend
on the specific ownership boundary and cannot be generalized into retry-all.
No new protocol, error classification, automatic retry or recovery is added.
Stop after this one reviewed documentation increment.

## Local result

Input main cf7ee373b67484319238ec1908da1c9623d04e4a is clean and matches refreshed
origin/main. Exact input CI 47771882625/job 146470016265 passes all twenty steps.
Locked local baseline passes 407 Rust/eighteen Python tests, static checks,
warnings-denied rustdoc and pinned quality. Root and two independent source
assessments found the policy-discoverability gap; no command-consumer correctness
defect or missing error API was established. Post-edit locked checks pass 407
workspace tests, nine separate doctests, seven message-configuration and 24
command-session tests, eighteen tool tests and unchanged quality measurements.
Both entry-guide recipes pass four focused and four identical independent tests,
check/Clippy/run/metadata, exact bytes/SHA256 and stdout equality. Twelve changed
documents, source widths, relative paths/fragments/test references and root
complete-diff review pass. Independent final acceptance and exact hosted results
are recorded with publication in the [focused review](docs/verification/COMMAND_OUTCOMES_REVIEW.md).

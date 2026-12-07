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

## Result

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
complete-diff review pass. Root and independent Codex accept staged tree
8d487118e34691a967b49b835a3a59422ba3031b with no outstanding findings. Accepted
and committed binary patches match exactly. Ordinary fast-forward push publishes
170388cb810781b473d8127e80734234723fbff2 to origin/main. Exact
CI 47829981743/job 146666025363 passes all twenty steps, 407 workspace tests,
separate fourteen adapter/five sample tests and 222 sample lines equal input.
Raw and connector inspections agree; hosted tools/runner/image match input.
The [focused review](docs/verification/COMMAND_OUTCOMES_REVIEW.md) records actual
commands, public source/test mapping and limitations. This four-document evidence
completion receives separate document/diff and exact hosted inspection; final
results remain in automation memory. Stop after this one guidance increment.

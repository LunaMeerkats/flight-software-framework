# Dispatch-time configuration for command consumers

## Objective and selection

Implement RFF-LIB-REQ-025 revision 1 and ADR-0050: a command handler reads
the active validated configuration through its existing message context.
Input main f6fca8c949c411817e67ac81dbd1e98149a3b15a is clean and matches
refreshed/live origin. Ordinary work can already borrow configuration, but
message consumers otherwise need a separately refreshed application cache.
This closes a concrete integration gap without adding another callback family.

## Acceptance and components

- Reuse ApplicationConfigurationView in ApplicationMessageContext with one
  optional immutable view. None means unconfigured; an empty table is Some.
- Sample the active snapshot for each synchronous dispatch, rather than at
  message admission. Replacement/rollback remain exclusive owner operations.
- Keep one private configuration-borrow path for work and message callbacks,
  preserving existing lifecycle validation and terminal commitment.
- Add a public-only command consumer and guide. Check limit decisions and
  revision observations across replacement, rejection, rollback and restart.
  Retain a view across mutable publication and verify selected failure cleanup,
  accepted peer effects and the opt-in event path.
- Preserve existing consumers, callback signatures, dependencies and lint policy.
  Do not edit the historical ADR-0018 experiment or broaden lifecycle contexts.

## Verification and stopping point

Run locked input/final format, check, Clippy, workspace tests and warnings-denied
rustdoc, focused public consumer tests, and whitespace checks. Check/lint/test
identical source in an independent Cargo package; inspect metadata and exact
bytes/SHA256. Review whole-tree source widths, relative links, changed rendered
documents and complete diff, including independent Codex review. Commit on main,
fast-forward push and inspect exact hosted CI. Stop at this one increment.

## Risks and rollback

Dispatch-time policy intentionally allows a queued command to encounter a newer
configuration. Admission-time binding would need mission-owned versioning.
Configuration does not authenticate commands or provide origin validation.
Applications can copy observations; borrowed views cannot outlive the callback.
Returned errors retain effects and accepted peer publications; configuration
access adds no rollback or recovery. Callbacks must return. If checks fail,
preserve useful findings and revert only this run's implementation edits.

## Local result

Final locked format/check/Clippy, seven focused tests, doc tests, 355 workspace
tests, warnings-denied rustdoc and whitespace pass. Seven identical independent
consumer tests pass; metadata, exact bytes and SHA256 match. The intended
borrow escape fails its explicit rustc probe, while callback-scoped borrowing
and owned-revision copies compile. Source-form review finds no width findings
or new waivers. The focused record is
[MESSAGE_CONFIGURATION_REVIEW.md](docs/verification/MESSAGE_CONFIGURATION_REVIEW.md).
Root and independent Codex accept the complete 17-file staged increment at
tree 68ee454b869f3cbd623627a8888737d4a4320dad. All 12 changed documents
pass rendered content/structure review; 922 relative paths, 102 fragments and
314 exact test references resolve. Implementation
fd89f3d6c4fbe15da5c25b612236f35712503c5e matches that tree and is published
by ordinary fast-forward. Exact run 46377541536/job 141708502324 passes all
20 steps, 355 workspace tests and separate host checks; all 222 sample lines
match input. Hosted tools/runner/image match input. This evidence-only
completion receives separate review and exact hosted inspection, with final
results in automation memory. No implementation remains. Stop here.

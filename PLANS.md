# Explain consumer resource and setup ownership

## Objective and context

Provide one source-linked resource reference for a host that combines runtime,
messaging, configuration, schedules and diagnostics. The quickstart explains its
own small bounds, but cross-service retention and allocation rules are scattered.
This completes existing RFF-LIB-REQ-001 resource guidance under ADR-0025 without
changing behavior, requirements, APIs or the recorded regression evidence.

Compare expanding the introductory quickstart, a separate resource reference and
new allocation-control APIs. Select the separate reference: it supports larger
compositions without burdening the first example. No demonstrated consumer needs
a new buffer API, allocator abstraction or architectural decision.

## Acceptance and components

- Explain configured logical limits, setup reservation and operating storage for
  each owner. Separate inline storage, retained allocation and caller-owned data.
- Explain setup error ownership, broadcast report reservation before enqueue,
  targeted publication, in-flight dispatch and host retry/output bounds.
- Use existing source and tests; distinguish reviewed code from measured memory,
  actual allocator failure and callback resource behavior. Recheck official Rust
  reservation documentation and record its version and local treatment.
- Link the guide from the documentation index and quickstart. Update source
  provenance, traceability, roadmap, project state and a focused review.
- Complete the locked Cargo baseline, warnings-denied rustdoc, Python tool tests
  and pinned quality review. Check links, rendered documents and complete diff.
  Obtain independent Codex review, commit and ordinary-push main, then inspect
  exact published-revision hosted CI.

## Risks and safe stopping point

Logical counts are not byte, stack, whole-process or duration budgets. User code
includes callbacks, topic equality, validators, error values and writers. No
allocation instrumentation or new executable example is justified by this edit.
Keep prior tests and runnable recipes unchanged. If a claim cannot be established,
remove or narrow it. Stop after this one reviewed documentation increment.

## Result

Input main fc3465c1f72e0c8edea5ebe461ca20f350d0784e is clean and matches
refreshed origin/main. Exact input hosted run 47583861740/job 145874244488
passes all twenty steps. Locked local baseline passes 407 Cargo/eighteen tool
tests and pinned quality, with warnings-denied Clippy/rustdoc. Unchanged executable
and tool fingerprints retain this baseline without repeating the same suites.
Quickstart and composition each pass four focused and identical independent tests,
check/Clippy/run/metadata and source/stdout equality. The implementation's eleven
changed documents, 1,146 relative paths, 114 fragments and source-width/diff review
pass. Root and independent Codex accept tree
4b1d20039d96409a9d92c17b06c68a7717ffd208 without findings.
It is committed as 5f1088924c303e1cfeadb33355843b1542b26a64 and pushed by
ordinary fast-forward to origin/main; accepted/committed patches match exactly.
Exact CI 47771247800/job 146467992385 passes all twenty steps, 407 workspace tests,
separate fourteen adapter/five sample tests and 222 sample lines equal input.
Connector and raw checks agree; hosted tools/runner/image match input. This source-preserving
completion receives separate document/diff and exact hosted review, with final
results retained in automation memory. Stop after this documentation increment.
The [focused review](docs/verification/RESOURCE_BOUNDS_REVIEW.md) records actual
commands, external package paths, source/test mapping and limitations.
